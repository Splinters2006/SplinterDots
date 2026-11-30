import QtQuick

QtObject {
    property bool top: true
    property int height: 30
    property int workspaceCount: 9
    property bool showBattery: true
    property bool showVolume: true
    property string clockFormat: "ddd MMM d  HH:mm"
    property string font: "monospace"
    property int fontSize: 12

    property color background: "#151a21"
    property color surface: "#202932"
    property color foreground: "#e7edf3"
    property color muted: "#a0afbd"
    property color accent: "#80d4c4"
    property color border: "#333f4b"
}
