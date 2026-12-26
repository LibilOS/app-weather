import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Lugares"
    Campo { id: q; width: parent.width; pista: "Buscar una ciudad"; icono: Iconos.buscar; onValorChanged: es.restart(); Component.onCompleted: if (!p.app.lugares.length) enfocar() }
    Timer { id: es; interval: 350; onTriggered: if (q.valor.trim().length > 1) nucleo.orden({ o: "buscar", q: q.valor.trim() }) }
    readonly property bool busca: q.valor.trim().length > 1
    Texto { visible: p.busca && !p.app.hallados.length && p.app.qh === q.valor.trim(); width: parent.width; text: "No hay ciudades con ese nombre."; color: Tema.suave }
    Grupo { visible: p.busca && p.app.hallados.length > 0; Repeater { model: p.busca ? p.app.hallados : []; Fila { required property var modelData; titulo: modelData.nombre; detalle: modelData.region; icono: Iconos.lugar; onToque: { nucleo.orden(Object.assign({ o: "agregar" }, modelData)); p.app.carga = true; p.app.cual = p.app.lugares.length; p.app.atras() } } } }
    Grupo { visible: !p.busca; Fila { titulo: "Usar mi ubicación"; detalle: "Se envía con un kilómetro de margen"; icono: Iconos.lugar; onToque: p.app.conPermiso("ubicacion", "Solo se usa para saber el clima de tu zona.", () => { p.app.avisar("Buscando tu ubicación…"); nucleo.orden({ o: "aqui" }) }) } }
    Grupo { visible: !p.busca && p.app.lugares.length > 0; Repeater { model: p.app.lugares; Fila { required property var modelData; required property int index; titulo: modelData.nombre; detalle: modelData.region || ""; fin: modelData.v ? p.app.g(modelData.v.t) : ""; onToque: { p.app.cual = index; p.app.atras() } onLarga: p.app.preguntar({ titulo: modelData.nombre, opciones: (index ? [{ n: "Poner en el widget", d: "Será el primero de la lista", f: () => nucleo.orden({ o: "primero", id: modelData.id }) }] : []).concat([{ n: "Quitar", i: Iconos.borrar, f: () => { p.app.cual = 0; nucleo.orden({ o: "quitar", id: modelData.id }) } }]) }) } } }
    Elector { visible: !p.busca; width: parent.width; valor: p.app.unidad; opciones: [["c", "Celsius"], ["f", "Fahrenheit"]]; onElegido: x => nucleo.orden({ o: "unidad", v: x }) }
}
