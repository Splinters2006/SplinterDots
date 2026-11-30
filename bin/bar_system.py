"""Linux status readers for the panel."""
import os
from pathlib import Path
import shutil
import subprocess


def system_status(widget, cpu_previous):
    if widget == "cpu":
        with Path("/proc/stat").open() as stream:
            fields = list(map(int, stream.readline().split()[1:9]))
        sample = (sum(fields), sum(fields[3:5]))
        if cpu_previous:
            elapsed = sample[0] - cpu_previous[0]
            idle = sample[1] - cpu_previous[1]
            percent = round(100 * (1 - idle / elapsed)) if elapsed > 0 else 0
            label = f"CPU {min(100, max(0, percent))}%"
        else:
            label = ""
        cpu_previous[:] = sample
        return label
    if widget == "memory":
        values = {}
        for line in Path("/proc/meminfo").read_text().splitlines():
            name, _, value = line.partition(":")
            if name in ("MemTotal", "MemAvailable"):
                values[name] = int(value.split()[0])
        return f'RAM {100 - round(values["MemAvailable"] * 100 / values["MemTotal"])}%'
    if widget == "storage":
        drive = shutil.disk_usage(Path.home())
        return f"Free {drive.free / (1024 ** 3):.1f} GiB"
    if widget == "uptime":
        minutes = int(float(Path("/proc/uptime").read_text().split()[0])) // 60
        return f"Up {minutes // 60}h {minutes % 60:02d}m"
    if widget == "brightness":
        for entry in sorted(Path("/sys/class/backlight").glob("*")):
            current = int((entry / "brightness").read_text())
            maximum = int((entry / "max_brightness").read_text())
            if maximum > 0:
                return f"Light {round(current * 100 / maximum)}%"
        return ""
    if widget == "load":
        return f"Load {os.getloadavg()[0]:.2f}"
    raise ValueError(f"Unknown status widget: {widget}")


def run_status(command):
    return subprocess.check_output(command, text=True, timeout=2, stderr=subprocess.DEVNULL)


def network_fields(line):
    # nmcli -t escapes colons and backslashes inside field values.
    fields = [""]
    escaping = False
    for character in line:
        if escaping:
            fields[-1] += character
            escaping = False
        elif character == chr(92):
            escaping = True
        elif character == ":":
            fields.append("")
        else:
            fields[-1] += character
    return fields


def default_interface():
    with Path("/proc/net/route").open() as stream:
        next(stream, None)
        routes = []
        for line in stream:
            fields = line.split()
            if len(fields) >= 7 and fields[1] == "00000000" and int(fields[3], 16) & 1:
                routes.append((int(fields[6]), fields[0]))
    return min(routes)[1] if routes else ""


def network_status():
    wired = "network-wired-symbolic"
    wireless = "network-wireless-symbolic"
    try:
        route = default_interface()
    except (OSError, ValueError):
        route = ""
    if not shutil.which("nmcli"):
        return ("Connected" if route else "Offline"), wired
    try:
        output = run_status(["nmcli", "-t", "-e", "yes", "-f", "NAME,TYPE,DEVICE",
                             "connection", "show", "--active"])
        connections = [fields for line in output.splitlines()
                       if len(fields := network_fields(line)) == 3 and fields[2]]
        preferred = [conn for conn in connections
                     if conn[1] in ("wifi", "ethernet", "802-11-wireless", "802-3-ethernet")]
        candidates = preferred or connections
        connection = next((conn for conn in candidates if conn[2] == route),
                          next(iter(candidates), None))
        if not connection:
            return "Offline", wired
        name, kind, device = connection
        if kind in ("wifi", "802-11-wireless"):
            try:
                access_points = run_status(["nmcli", "-t", "-e", "yes", "-f", "IN-USE,SSID",
                                            "device", "wifi", "list", "ifname", device, "--rescan", "no"])
                for line in access_points.splitlines():
                    fields = network_fields(line)
                    if len(fields) == 2 and fields[0] == "*" and fields[1]:
                        return fields[1], wireless
            except (OSError, subprocess.SubprocessError):
                pass
            return name, wireless
        return name, wired
    except (OSError, subprocess.SubprocessError):
        return ("Connected" if route else "Network unavailable"), wired


def temperature(paths):
    readings = []
    for sensor in paths:
        try:
            degrees = int(sensor.read_text()) / 1000
            if -20 <= degrees <= 150:
                readings.append(degrees)
        except (OSError, ValueError):
            continue
    return round(max(readings)) if readings else None


def hwmon_inputs(names):
    for monitor in Path("/sys/class/hwmon").glob("hwmon*"):
        try:
            if (monitor / "name").read_text().strip() in names:
                yield from monitor.glob("temp*_input")
        except OSError:
            continue


def cpu_temperature():
    reading = temperature(hwmon_inputs({"coretemp", "k10temp", "zenpower", "cpu_thermal", "cpu-thermal"}))
    if reading is not None:
        return reading
    sensors = []
    for zone in Path("/sys/class/thermal").glob("thermal_zone*"):
        try:
            kind = (zone / "type").read_text().strip().lower()
            if kind.startswith(("cpu", "x86_pkg", "soc_thermal")):
                sensors.append(zone / "temp")
        except OSError:
            continue
    return temperature(sensors)


def gpu_numbers(metrics):
    load = None
    for device in sorted(Path("/sys/class/drm").glob("card[0-9]*/device")):
        try:
            load = int((device / "gpu_busy_percent").read_text())
            break
        except (OSError, ValueError):
            continue
    temp = temperature(hwmon_inputs({"amdgpu", "nouveau", "i915", "xe"}))
    needs_load = "gpu" in metrics and load is None
    needs_temp = "gpu_temperature" in metrics and temp is None
    if (needs_load or needs_temp) and shutil.which("nvidia-smi"):
        try:
            output = run_status(["nvidia-smi", "--query-gpu=utilization.gpu,temperature.gpu",
                                 "--format=csv,noheader,nounits"])
            first = output.splitlines()[0].split(",")
            if needs_load and first[0].strip().isdigit():
                load = int(first[0])
            if needs_temp and first[1].strip().isdigit():
                temp = int(first[1])
        except (OSError, subprocess.SubprocessError, IndexError):
            pass
    return load, temp


def performance_status(metrics, cpu_previous):
    readings = []
    gpu, gpu_temp = gpu_numbers(metrics) if {"gpu", "gpu_temperature"}.intersection(metrics) else (None, None)
    for metric in metrics:
        try:
            if metric == "temperature":
                number = cpu_temperature()
                label = f"CPU {number}°C" if number is not None else ""
            elif metric == "gpu":
                label = f"GPU {gpu}%" if gpu is not None else ""
            elif metric == "gpu_temperature":
                label = f"GPU {gpu_temp}°C" if gpu_temp is not None else ""
            else:
                label = system_status(metric, cpu_previous)
        except (OSError, ValueError, KeyError, IndexError, ZeroDivisionError):
            continue
        if label:
            readings.append(label)
    return "  ·  ".join(readings)
