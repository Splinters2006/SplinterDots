"""Add the SplinterDots drag opacity request to the River 0.5.2 protocol."""
from pathlib import Path
import re
import sys

path = Path(sys.argv[1])
source = path.read_text()
headers = re.findall(r'<interface name="[^"]+" version="(\d+)">', source)
if not headers or set(headers) != {"6"}:
    raise SystemExit("Expected the River window management protocol at version 6.")
source = re.sub(r'(<interface name="[^"]+" version=")6(">)', r'\g<1>7\2', source)
marker = '  </interface>\n\n  <interface name="river_decoration_v1"'
request = '''
    <request name="splinter_drag_opacity" since="7">
      <description summary="set drag opacity">
        Apply 50% opacity while dragging and restore normal opacity when disabled.
        This request modifies rendering state.
      </description>
      <arg name="enabled" type="uint" summary="1 while dragging, 0 otherwise"/>
    </request>
'''
if source.count(marker) != 1:
    raise SystemExit("Could not locate the river_window_v1 interface boundary.")
path.write_text(source.replace(marker, request + marker, 1))
