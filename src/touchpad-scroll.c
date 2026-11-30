#include <stdbool.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wayland-client.h>

#include "river-libinput-config.h"

struct settings {
    struct river_libinput_config_v1 *config;
    int scroll_state;
    int mouse_scroll;
    double mouse_speed;
    double touchpad_speed;
    uint32_t mouse_profile;
    unsigned applied;
    unsigned failed;
};

struct device {
    struct device *next;
    struct settings *settings;
    uint32_t accel_profiles;
    bool natural_scroll;
    bool touchpad;
    bool configured;
};

static struct device *devices;

static int result_event(const void *implementation, void *target, uint32_t opcode,
                        const struct wl_message *message, union wl_argument *args)
{
    (void)implementation;
    (void)opcode;
    (void)args;
    struct wl_proxy *proxy = target;
    struct settings *settings = wl_proxy_get_user_data(proxy);
    if (strcmp(message->name, "success") == 0)
        settings->applied++;
    else
        settings->failed++;
    wl_proxy_destroy(proxy);
    return 0;
}

static int track_result(struct river_libinput_result_v1 *result, struct settings *settings)
{
    if (result == NULL)
        return -1;
    return wl_proxy_add_dispatcher((struct wl_proxy *)result, result_event, NULL, settings);
}

static int device_event(const void *implementation, void *target, uint32_t opcode,
                        const struct wl_message *message, union wl_argument *args)
{
    (void)implementation;
    (void)opcode;
    struct wl_proxy *proxy = target;
    struct device *device = wl_proxy_get_user_data(proxy);
    if (strcmp(message->name, "natural_scroll_support") == 0) {
        device->natural_scroll = args[0].i != 0;
    } else if (strcmp(message->name, "accel_profiles_support") == 0) {
        device->accel_profiles = args[0].u;
    } else if (strcmp(message->name, "tap_support") == 0) {
        device->touchpad |= args[0].i > 0;
    } else if (strcmp(message->name, "scroll_method_support") == 0) {
        const uint32_t touchpad_methods = RIVER_LIBINPUT_DEVICE_V1_SCROLL_METHODS_TWO_FINGER |
                                         RIVER_LIBINPUT_DEVICE_V1_SCROLL_METHODS_EDGE;
        device->touchpad |= (args[0].u & touchpad_methods) != 0;
    } else if (strcmp(message->name, "done") == 0 && !device->configured) {
        struct settings *settings = device->settings;
        struct river_libinput_device_v1 *input = (struct river_libinput_device_v1 *)proxy;
        device->configured = true;
        if (!device->touchpad && (device->accel_profiles & settings->mouse_profile) != 0) {
            if (track_result(river_libinput_device_v1_set_accel_profile(input, settings->mouse_profile), settings) < 0)
                return -1;
        }

        int scroll = device->touchpad ? settings->scroll_state : settings->mouse_scroll;
        if (device->natural_scroll && scroll >= 0) {
            if (track_result(river_libinput_device_v1_set_natural_scroll(input, (uint32_t)scroll), settings) < 0)
                return -1;
        }

        double speed = device->touchpad ? settings->touchpad_speed : settings->mouse_speed;
        if (device->accel_profiles != 0 && !isnan(speed)) {
            struct wl_array amount = {.size = sizeof(speed), .alloc = sizeof(speed), .data = &speed};
            return track_result(river_libinput_device_v1_set_accel_speed(input, &amount), settings);
        }

    }
    return 0;
}

static void libinput_device(void *data, struct river_libinput_config_v1 *config,
                            struct river_libinput_device_v1 *input)
{
    (void)config;
    struct device *device = calloc(1, sizeof(*device));
    if (device == NULL) {
        fputs("Could not track River input device.\n", stderr);
        exit(EXIT_FAILURE);
    }
    device->settings = data;
    device->next = devices;
    devices = device;
    wl_proxy_add_dispatcher((struct wl_proxy *)input, device_event, NULL, device);
}

static void finished(void *data, struct river_libinput_config_v1 *config)
{
    (void)data;
    river_libinput_config_v1_destroy(config);
}

static const struct river_libinput_config_v1_listener config_listener = {
    .finished = finished,
    .libinput_device = libinput_device,
};

static void global(void *data, struct wl_registry *registry, uint32_t name,
                   const char *interface, uint32_t version)
{
    struct settings *settings = data;
    if (strcmp(interface, river_libinput_config_v1_interface.name) != 0 || version < 2)
        return;
    settings->config = wl_registry_bind(registry, name, &river_libinput_config_v1_interface, 2);
    river_libinput_config_v1_add_listener(settings->config, &config_listener, settings);
}

static void removed(void *data, struct wl_registry *registry, uint32_t name)
{
    (void)data;
    (void)registry;
    (void)name;
}

static const struct wl_registry_listener registry_listener = {
    .global = global,
    .global_remove = removed,
};

static bool parse_speed(const char *value, double *speed)
{
    char *end;
    double number = strtod(value, &end);
    if (end == value || *end != '\0' || !isfinite(number) || number < -1 || number > 1)
        return false;
    *speed = number;
    return true;
}

int main(int argc, char **argv)
{
    struct settings settings = {
        .scroll_state = -1, .mouse_scroll = -1, .mouse_speed = NAN, .touchpad_speed = NAN,
    };
    for (int i = 1; i < argc; i++) {
        if (strcmp(argv[i], "enabled") == 0) {
            settings.scroll_state = RIVER_LIBINPUT_DEVICE_V1_NATURAL_SCROLL_STATE_ENABLED;
        } else if (strcmp(argv[i], "disabled") == 0) {
            settings.scroll_state = RIVER_LIBINPUT_DEVICE_V1_NATURAL_SCROLL_STATE_DISABLED;
        } else if (strcmp(argv[i], "mouse-flat") == 0) {
            settings.mouse_profile = RIVER_LIBINPUT_DEVICE_V1_ACCEL_PROFILE_FLAT;
        } else if (strcmp(argv[i], "mouse-adaptive") == 0) {
            settings.mouse_profile = RIVER_LIBINPUT_DEVICE_V1_ACCEL_PROFILE_ADAPTIVE;
        } else if (strcmp(argv[i], "mouse-scroll=enabled") == 0) {
            settings.mouse_scroll = RIVER_LIBINPUT_DEVICE_V1_NATURAL_SCROLL_STATE_ENABLED;
        } else if (strcmp(argv[i], "mouse-scroll=disabled") == 0) {
            settings.mouse_scroll = RIVER_LIBINPUT_DEVICE_V1_NATURAL_SCROLL_STATE_DISABLED;
        } else if (strncmp(argv[i], "mouse-speed=", 12) == 0 && parse_speed(argv[i] + 12, &settings.mouse_speed)) {
            continue;
        } else if (strncmp(argv[i], "touchpad-speed=", 15) == 0 && parse_speed(argv[i] + 15, &settings.touchpad_speed)) {
            continue;
        } else {
            fputs("Usage: touchpad-scroll [enabled|disabled] [mouse-flat|mouse-adaptive] "
                  "[mouse-scroll=enabled|disabled] [mouse-speed=-1..1] [touchpad-speed=-1..1]\n", stderr);
            return EXIT_FAILURE;
        }
    }
    if (argc == 1)
        settings.scroll_state = RIVER_LIBINPUT_DEVICE_V1_NATURAL_SCROLL_STATE_ENABLED;
    struct wl_display *display = wl_display_connect(NULL);
    if (display == NULL) {
        fputs("Run touchpad-scroll from the River session.\n", stderr);
        return EXIT_FAILURE;
    }
    struct wl_registry *registry = wl_display_get_registry(display);
    wl_registry_add_listener(registry, &registry_listener, &settings);
    int status = EXIT_FAILURE;
    if (wl_display_roundtrip(display) < 0 || settings.config == NULL) {
        fputs("River libinput configuration protocol v2 is unavailable.\n", stderr);
    } else if (wl_display_roundtrip(display) < 0 || wl_display_roundtrip(display) < 0) {
        fputs("Could not apply the River input settings.\n", stderr);
    } else if (settings.failed != 0 || settings.applied == 0) {
        fputs("River did not confirm the requested input settings on a device.\n", stderr);
    } else {
        printf("Applied River input settings to %u device(s).\n", settings.applied);
        status = EXIT_SUCCESS;
    }
    wl_display_disconnect(display);
    while (devices != NULL) {
        struct device *device = devices;
        devices = device->next;
        free(device);
    }
    return status;
}
