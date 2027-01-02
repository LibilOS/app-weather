import QtQuick
import Libilos
Ventana { id: v; title: "Clima"
    property var lugares: []; property string unidad: "c"; property var dib: ({}); property bool carga: true; property var hallados: []; property string fallo: ""; property int cual: 0; property string qh: ""
    function g(x) { const r = Math.round(unidad === "f" ? x * 1.8 + 32 : x); return (r === 0 ? 0 : r) + "°" }
    function hora(h) { return Tema.h12 ? (h % 12 || 12) + (h < 12 ? " a" : " p") : h + ":00" }
    Connections { target: nucleo; function onEvento(m) {
        if (m.t === "dibujo") { const o = Object.assign({}, v.dib); o[m.k] = m.d; v.dib = o } else if (m.t === "lugares") { v.unidad = m.unidad; v.lugares = m.v } else if (m.t === "listo") { v.carga = false; v.fallo = m.error || ""; if (m.error) v.avisar(m.error) }
        else if (m.t === "hallados") { v.hallados = m.v; v.qh = m.q; if (m.error) v.avisar(m.error) } else if (m.t === "aqui") { v.cual = 0; v.atras() } } }
    Timer { interval: 900000; repeat: true; running: v.active; onTriggered: nucleo.orden({ o: "refrescar" }) }
    Component { id: cLug; Lugares { app: v } }
    inicial: Component { Pagina { id: p; libre: true; readonly property var l: v.lugares[Math.min(v.cual, v.lugares.length - 1)]; titulo: l ? l.nombre : "Clima"; acciones: v.lugares.length ? [{ i: Iconos.recargar, n: "Actualizar", f: () => { v.carga = true; nucleo.orden({ o: "refrescar", fuerza: true }) } }, { i: Iconos.lista, n: "Lugares", f: () => v.abrir(cLug) }] : []
        cuerpo: [Vacio { visible: !v.lugares.length; anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: p.apaisada ? 24 : 90 } icono: v.dib.nubesol || ""; texto: "¿De qué ciudad quieres saber el clima?" },
            Boton { visible: !v.lugares.length; anchors { bottom: parent.bottom; bottomMargin: 24; horizontalCenter: parent.horizontalCenter } width: Math.min(parent.width - 32, 420); texto: "Elegir una ciudad"; onToque: v.abrir(cLug) },
            ListView { id: tira; visible: v.lugares.length > 0; anchors { fill: parent; bottomMargin: v.lugares.length > 1 ? 28 : 0 } orientation: ListView.Horizontal; snapMode: ListView.SnapOneItem; highlightRangeMode: ListView.StrictlyEnforceRange; highlightMoveDuration: Tema.medio; boundsBehavior: Flickable.StopAtBounds; model: v.lugares; function pon() { if (currentIndex !== v.cual || contentX !== v.cual * width) { currentIndex = v.cual; positionViewAtIndex(v.cual, ListView.SnapPosition) } } onModelChanged: Qt.callLater(pon); onCurrentIndexChanged: if (currentIndex >= 0 && moving) v.cual = currentIndex; Connections { target: v; function onCualChanged() { if (!tira.moving) Qt.callLater(tira.pon) } } delegate: Pronostico { required property var modelData; width: tira.width; height: tira.height; app: v; d: modelData.v } },
            Row { visible: v.lugares.length > 1; anchors { bottom: parent.bottom; bottomMargin: 10; horizontalCenter: parent.horizontalCenter } spacing: 6; Repeater { model: v.lugares.length; Rectangle { required property int index; width: index === v.cual ? 18 : 8; height: 8; radius: 4; color: index === v.cual ? Tema.encendido : Tema.borde } } }] } }
}
