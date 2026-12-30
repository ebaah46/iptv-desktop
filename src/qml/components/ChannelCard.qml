pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import "../theme"

Rectangle {
    id: root

    property string channelId: ""
    property string channelName: ""
    property string logoSource: ""
    property bool favorite: false
    property bool guideAvailable: false

    signal clicked(string channelId, string channelName)
    signal favoriteToggled(string channelId)

    // A channel without a logo exposes `undefined` for its logo role. Assigning
    // that to `Image.source` makes QML resolve a bogus "<dir>/undefined" URL,
    // so normalise anything that is not a real string to an empty source.
    readonly property string resolvedLogoSource: (typeof logoSource === "string" && logoSource !== "undefined") ? logoSource : ""

    implicitWidth: Theme.channelCardWidth
    implicitHeight: Theme.channelCardHeight
    radius: Theme.radiusLg
    color: mouse.pressed ? Theme.accent : mouse.containsMouse ? Theme.surfaceHover : Theme.cardBg
    border.width: 1.5
    border.color: Theme.borderColor
    clip: true

    // Declared before the content so the heart button inside the name row can
    // sit above it and take over its own clicks.
    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: root.clicked(root.channelId, root.channelName)
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Theme.spacingMd
        spacing: Theme.spacingSm

        Item {
            id: logoArea
            Layout.fillWidth: true
            Layout.fillHeight: true

            readonly property real logoSize: Math.min(width, height)

            Image {
                id: logoImage
                anchors.centerIn: parent
                width: logoArea.logoSize
                height: logoArea.logoSize
                source: root.resolvedLogoSource
                asynchronous: true
                sourceSize.width: logoArea.logoSize
                sourceSize.height: logoArea.logoSize
                fillMode: Image.PreserveAspectFit
                visible: status === Image.Ready
            }

            // Fallback for a missing, still-loading, or broken logo: a neutral
            // tile showing the channel's initial (or a TV glyph when unnamed).
            Rectangle {
                anchors.centerIn: parent
                width: logoArea.logoSize
                height: logoArea.logoSize
                radius: Theme.radiusMd
                color: Theme.surfaceHover
                border.width: 1
                border.color: Theme.borderColor
                visible: logoImage.status !== Image.Ready

                Text {
                    anchors.centerIn: parent
                    text: root.channelName.length > 0 ? root.channelName.charAt(0).toUpperCase() : "📺"
                    color: Theme.accent
                    font.pixelSize: Math.round(logoArea.logoSize * 0.4)
                    font.weight: Font.Bold
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Theme.spacingSm

            Text {
                Layout.fillWidth: true
                text: root.channelName
                color: Theme.textPrimary
                font.pixelSize: Theme.fontSizeLg
                font.weight: Font.DemiBold
                elide: Text.ElideRight
            }

            Rectangle {
                visible: root.guideAvailable
                Layout.preferredWidth: guideBadgeLabel.implicitWidth + 8
                Layout.preferredHeight: guideBadgeLabel.implicitHeight + 4
                Layout.alignment: Qt.AlignVCenter
                radius: Theme.radiusSm
                color: Theme.surface
                border.width: 1
                border.color: Theme.borderColor

                Text {
                    id: guideBadgeLabel
                    anchors.centerIn: parent
                    text: qsTr("Guide")
                    color: Theme.accent
                    font.pixelSize: Theme.fontSizeSm
                    font.weight: Font.DemiBold
                }
            }

            Item {
                id: favoriteButton
                Layout.preferredWidth: 24
                Layout.preferredHeight: 24
                Layout.alignment: Qt.AlignVCenter

                Icon {
                    anchors.centerIn: parent
                    width: 24
                    height: 24
                    path: root.favorite ? Icons.heart : Icons.heartOutline
                    color: root.favorite ? Theme.accent : Theme.textSecondary
                }

                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.favoriteToggled(root.channelId)
                }
            }
        }
    }
}
