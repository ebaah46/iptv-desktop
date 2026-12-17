pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../theme"

/// Full programme guide for a single channel.
Item {
    id: root

    property var guide: null
    property string channelId: ""
    property string channelName: ""

    signal backRequested

    function loadGuide() {
        if (root.guide && root.channelId !== "")
            root.guide.ensureLoaded(root.channelId);
    }

    function scrollToCurrent() {
        if (!root.guide)
            return;
        const current = root.guide.currentIndex;
        const next = root.guide.nextIndex;
        if (current >= 0 && current < list.count)
            list.positionViewAtIndex(current, ListView.Beginning);
        else if (next >= 0 && next < list.count)
            list.positionViewAtIndex(next, ListView.Beginning);
    }

    onChannelIdChanged: loadGuide()

    Component.onCompleted: {
        root.loadGuide();
        Qt.callLater(root.scrollToCurrent);
    }

    Connections {
        target: root.guide
        function onCurrentIndexChanged() {
            Qt.callLater(root.scrollToCurrent);
        }
        function onProgramCountChanged() {
            Qt.callLater(root.scrollToCurrent);
        }
    }

    Timer {
        interval: 30000
        repeat: true
        running: root.guide !== null && root.guide.hasGuide
        onTriggered: root.guide.tick()
    }

    Rectangle {
        anchors.fill: parent
        color: Theme.background

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Theme.spacingXl
            spacing: Theme.spacingMd

            // ── Header: back, channel name, refresh ──────────────────
            RowLayout {
                Layout.fillWidth: true
                spacing: Theme.spacingMd

                Rectangle {
                    id: backButton
                    Layout.preferredWidth: backLabel.implicitWidth + 2 * Theme.spacingLg
                    Layout.preferredHeight: backLabel.implicitHeight + 2 * Theme.spacingSm
                    radius: Theme.radiusSm
                    color: backMouse.containsMouse ? Theme.surfaceHover : Theme.surface
                    border.width: 1
                    border.color: Theme.borderColor

                    Text {
                        id: backLabel
                        anchors.centerIn: parent
                        text: qsTr("← Back")
                        color: Theme.textPrimary
                        font.pixelSize: Theme.fontSizeMd
                    }

                    MouseArea {
                        id: backMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: root.backRequested()
                    }
                }

                Text {
                    Layout.fillWidth: true
                    text: root.channelName
                    color: Theme.textPrimary
                    font.pixelSize: Theme.fontSizeXl
                    font.weight: Font.Bold
                    elide: Text.ElideRight
                }

                Rectangle {
                    id: refreshButton
                    Layout.preferredWidth: refreshLabel.implicitWidth + 2 * Theme.spacingLg
                    Layout.preferredHeight: refreshLabel.implicitHeight + 2 * Theme.spacingSm
                    radius: Theme.radiusSm
                    color: refreshMouse.containsMouse ? Theme.surfaceHover : Theme.surface
                    border.width: 1
                    border.color: Theme.borderColor

                    Text {
                        id: refreshLabel
                        anchors.centerIn: parent
                        text: qsTr("Refresh")
                        color: Theme.textPrimary
                        font.pixelSize: Theme.fontSizeMd
                    }

                    MouseArea {
                        id: refreshMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            if (root.guide)
                                root.guide.refresh();
                        }
                    }
                }
            }

            // ── Status messages ──────────────────────────────────────
            Text {
                Layout.fillWidth: true
                visible: root.guide !== null && root.guide.hasGuide && root.guide.programCount > 0
                text: qsTr("%1 programmes").arg(root.guide ? root.guide.programCount : 0)
                color: Theme.textSecondary
                font.pixelSize: Theme.fontSizeMd
            }

            Text {
                Layout.fillWidth: true
                visible: root.guide !== null && root.guide.loading
                text: qsTr("Loading guide…")
                color: Theme.textSecondary
                font.pixelSize: Theme.fontSizeMd
            }

            Text {
                Layout.fillWidth: true
                visible: root.guide !== null && !root.guide.loading && root.guide.error !== ""
                text: root.guide ? root.guide.error : ""
                color: Theme.accent
                font.pixelSize: Theme.fontSizeMd
                wrapMode: Text.WordWrap
            }

            Text {
                Layout.fillWidth: true
                visible: root.guide !== null && !root.guide.loading && root.guide.error === "" && !root.guide.hasGuide
                text: qsTr("No guide available for this channel.")
                color: Theme.textSecondary
                font.pixelSize: Theme.fontSizeMd
            }

            Text {
                Layout.fillWidth: true
                visible: root.guide !== null && !root.guide.loading && root.guide.error === "" && root.guide.hasGuide && root.guide.programCount === 0
                text: qsTr("No programmes listed for this channel.")
                color: Theme.textSecondary
                font.pixelSize: Theme.fontSizeMd
            }

            // ── Schedule list ────────────────────────────────────────
            ListView {
                id: list
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                spacing: Theme.spacingSm
                model: root.guide
                boundsBehavior: Flickable.StopAtBounds

                ScrollBar.vertical: ScrollBar {}

                section.property: "dateLabel"
                section.criteria: ViewSection.FullString
                section.delegate: Rectangle {
                    id: sectionHeader
                    required property string section
                    width: ListView.view ? ListView.view.width : 0
                    height: sectionLabel.implicitHeight + Theme.spacingSm
                    color: Theme.background

                    Text {
                        id: sectionLabel
                        anchors.left: parent.left
                        anchors.bottom: parent.bottom
                        text: sectionHeader.section
                        color: Theme.textSecondary
                        font.pixelSize: Theme.fontSizeMd
                        font.weight: Font.DemiBold
                    }
                }

                delegate: Rectangle {
                    id: row
                    required property string title
                    required property string description
                    required property string startLabel
                    required property string stopLabel
                    required property bool isCurrent
                    required property bool isNext
                    required property real progress

                    width: ListView.view ? ListView.view.width : 0
                    height: rowLayout.implicitHeight + 2 * Theme.spacingMd
                    radius: Theme.radiusMd
                    color: row.isCurrent ? Theme.surfaceHover : Theme.cardBg
                    border.width: row.isCurrent ? 1.5 : 1
                    border.color: row.isCurrent ? Theme.accent : Theme.borderColor

                    RowLayout {
                        id: rowLayout
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.leftMargin: Theme.spacingLg
                        anchors.rightMargin: Theme.spacingLg
                        spacing: Theme.spacingMd

                        ColumnLayout {
                            Layout.preferredWidth: 92
                            Layout.alignment: Qt.AlignTop
                            spacing: 2

                            Text {
                                text: row.startLabel
                                color: row.isCurrent ? Theme.textPrimary : Theme.textSecondary
                                font.pixelSize: Theme.fontSizeLg
                                font.weight: row.isCurrent ? Font.Bold : Font.DemiBold
                            }

                            Text {
                                text: row.stopLabel
                                color: Theme.textSecondary
                                font.pixelSize: Theme.fontSizeSm
                            }
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 4

                            RowLayout {
                                Layout.fillWidth: true
                                spacing: Theme.spacingSm

                                Text {
                                    Layout.fillWidth: true
                                    text: row.title
                                    color: Theme.textPrimary
                                    font.pixelSize: Theme.fontSizeLg
                                    font.weight: row.isCurrent ? Font.Bold : Font.DemiBold
                                    elide: Text.ElideRight
                                }

                                Rectangle {
                                    visible: row.isCurrent
                                    implicitWidth: nowLabel.implicitWidth + 12
                                    implicitHeight: nowLabel.implicitHeight + 4
                                    radius: Theme.radiusSm
                                    color: Theme.accent

                                    Text {
                                        id: nowLabel
                                        anchors.centerIn: parent
                                        text: qsTr("Now")
                                        color: Theme.textPrimary
                                        font.pixelSize: Theme.fontSizeSm
                                        font.weight: Font.DemiBold
                                    }
                                }

                                Rectangle {
                                    visible: row.isNext
                                    implicitWidth: nextLabel.implicitWidth + 12
                                    implicitHeight: nextLabel.implicitHeight + 4
                                    radius: Theme.radiusSm
                                    color: Theme.surface

                                    Text {
                                        id: nextLabel
                                        anchors.centerIn: parent
                                        text: qsTr("Next")
                                        color: Theme.textSecondary
                                        font.pixelSize: Theme.fontSizeSm
                                    }
                                }
                            }

                            Text {
                                Layout.fillWidth: true
                                visible: row.description !== ""
                                text: row.description
                                color: Theme.textSecondary
                                font.pixelSize: Theme.fontSizeMd
                                wrapMode: Text.WordWrap
                                maximumLineCount: 2
                                elide: Text.ElideRight
                            }

                            Rectangle {
                                Layout.fillWidth: true
                                Layout.preferredHeight: 4
                                radius: 2
                                color: Theme.progressBg
                                visible: row.isCurrent

                                Rectangle {
                                    width: parent.width * Math.max(0, Math.min(1, row.progress))
                                    height: parent.height
                                    radius: 2
                                    color: Theme.progressFill
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
