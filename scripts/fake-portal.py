"""A stand-in for the desktop's file dialog, for start-proof.sh: it answers every request with
the path written in the file given as the argument, or cancels when that file is empty."""

import sys
from pathlib import Path

from gi.repository import Gio, GLib

XML = """<node><interface name="org.freedesktop.portal.FileChooser">
<method name="OpenFile"><arg type="s" direction="in"/><arg type="s" direction="in"/>
<arg type="a{sv}" direction="in"/><arg type="o" direction="out"/></method>
<method name="SaveFile"><arg type="s" direction="in"/><arg type="s" direction="in"/>
<arg type="a{sv}" direction="in"/><arg type="o" direction="out"/></method>
<property name="version" type="u" access="read"/></interface></node>"""


def answer(bus, sender, _path, _interface, _method, parameters, invocation):
    token = parameters.unpack()[2].get("handle_token", "t")
    handle = f"/org/freedesktop/portal/desktop/request/{sender[1:].replace('.', '_')}/{token}"
    invocation.return_value(GLib.Variant("(o)", (handle,)))
    chosen = Path(sys.argv[1]).read_text(encoding="utf-8").strip()
    results = {"uris": GLib.Variant("as", [Path(chosen).as_uri()])} if chosen else {}
    response = GLib.Variant("(ua{sv})", (0 if chosen else 1, results))

    def respond():
        bus.emit_signal(sender, handle, "org.freedesktop.portal.Request", "Response", response)
        return False

    GLib.timeout_add(100, respond)


def on_bus(bus, _name):
    interface = Gio.DBusNodeInfo.new_for_xml(XML).interfaces[0]
    bus.register_object(
        "/org/freedesktop/portal/desktop", interface, answer, lambda *_: GLib.Variant("u", 4), None
    )


Gio.bus_own_name(
    Gio.BusType.SESSION, "org.freedesktop.portal.Desktop", Gio.BusNameOwnerFlags.NONE, on_bus, None, None
)
GLib.MainLoop().run()
