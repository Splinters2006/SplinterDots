import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Hyprland
import Quickshell.Services.Pipewire
import Quickshell.Services.UPower

ShellRoot {
    Settings { id: settings }
    SystemClock { id: clock; precision: SystemClock.Minutes }
    PwObjectTracker { objects: settings.showVolume && Pipewire.defaultAudioSink ? [Pipewire.defaultAudioSink] : [] }

    Variants {
        model: Quickshell.screens

        PanelWindow {
            id: bar
            required property var modelData
            screen: modelData
            implicitHeight: settings.height
            color: settings.background
            anchors {
                top: settings.top
                bottom: !settings.top
                left: true
                right: true
            }

            readonly property var monitor: Hyprland.monitorFor(bar.screen)
            readonly property var sink: settings.showVolume ? Pipewire.defaultAudioSink : null
            readonly property var battery: settings.showBattery ? UPower.displayDevice : null

            component BarText: Text {
                color: settings.foreground
                font.family: settings.font
                font.pixelSize: settings.fontSize
            }

            Row {
                anchors.left: parent.left
                anchors.leftMargin: 8
                anchors.verticalCenter: parent.verticalCenter
                spacing: 4

                Repeater {
                    model: settings.workspaceCount

                    Rectangle {
                        required property int index
                        readonly property int workspace: index + 1
                        readonly property bool active: bar.monitor?.activeWorkspace?.id === workspace
                        width: 25
                        height: settings.height - 8
                        radius: 4
                        color: active ? settings.accent : mouse.containsMouse ? settings.surface : "transparent"

                        BarText {
                            anchors.centerIn: parent
                            text: parent.workspace
                            color: parent.active ? settings.background : settings.muted
                        }

                        MouseArea {
                            id: mouse
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: Hyprland.dispatch("workspace " + parent.workspace)
                        }
                    }
                }
            }

            BarText {
                anchors.centerIn: parent
                text: Qt.formatDateTime(clock.date, settings.clockFormat)
            }

            RowLayout {
                anchors.right: parent.right
                anchors.rightMargin: 12
                anchors.verticalCenter: parent.verticalCenter
                spacing: 16

                BarText {
                    visible: !!bar.sink?.audio
                    text: bar.sink?.audio?.muted ? "Muted" : "Vol " + Math.round((bar.sink?.audio?.volume ?? 0) * 100) + "%"
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            if (bar.sink?.audio)
                                bar.sink.audio.muted = !bar.sink.audio.muted
                        }
                    }
                }

                BarText {
                    visible: !!bar.battery?.isPresent && !!bar.battery?.isLaptopBattery
                    text: "Bat " + Math.round((bar.battery?.percentage ?? 0) * 100) + "%"
                }
            }

            Rectangle {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: settings.top ? parent.bottom : undefined
                anchors.top: settings.top ? undefined : parent.top
                height: 1
                color: settings.border
            }
        }
    }
}
