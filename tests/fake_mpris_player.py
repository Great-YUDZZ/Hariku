#!/usr/bin/env python3
"""Fake player MPRIS untuk pengujian daemon Hariku di luar repo juga boleh.

Skenario: lagu A playing 6 detik, skip ke lagu B, lalu pause."""
import sys

import gi

gi.require_version("Gio", "2.0")
gi.require_version("GLib", "2.0")
from gi.repository import Gio, GLib

PLAYER_XML = """
<node>
  <interface name="org.mpris.MediaPlayer2.Player">
    <method name="Play"/>
    <method name="Pause"/>
    <method name="Stop"/>
    <method name="Next"/>
    <method name="Previous"/>
    <property name="PlaybackStatus" type="s" access="read"/>
    <property name="LoopStatus" type="s" access="read"/>
    <property name="Shuffle" type="b" access="read"/>
    <property name="Metadata" type="a{sv}" access="read"/>
    <property name="Position" type="x" access="read"/>
    <property name="CanGoNext" type="b" access="read"/>
    <property name="CanGoPrevious" type="b" access="read"/>
    <property name="CanPlay" type="b" access="read"/>
    <property name="CanPause" type="b" access="read"/>
    <property name="CanSeek" type="b" access="read"/>
    <property name="CanControl" type="b" access="read"/>
  </interface>
  <interface name="org.mpris.MediaPlayer2">
    <method name="Raise"/>
    <method name="Quit"/>
    <property name="CanRaise" type="b" access="read"/>
    <property name="CanQuit" type="b" access="read"/>
    <property name="Identity" type="s" access="read"/>
    <property name="DesktopEntry" type="s" access="read"/>
    <property name="SupportedUriSchemes" type="as" access="read"/>
    <property name="SupportedMimeTypes" type="as" access="read"/>
  </interface>
</node>
"""

TRACKS = [
    ("Lagu Uji A", "Artis Uji", "Album Uji", "/org/test/track/1"),
    ("Lagu Uji B", "Artis Uji", "Album Uji", "/org/test/track/2"),
]

state = {
    "status": "Playing",
    "track": 0,
    "position_us": 0,
    "length_us": 200_000_000,
}


def metadata_variant():
    title, artist, album, track_id = TRACKS[state["track"]]
    return GLib.Variant(
        "a{sv}",
        {
            "mpris:trackid": GLib.Variant("o", track_id),
            "mpris:length": GLib.Variant("x", state["length_us"]),
            "xesam:title": GLib.Variant("s", title),
            "xesam:artist": GLib.Variant("as", [artist]),
            "xesam:album": GLib.Variant("s", album),
        },
    )


def get_property(_conn, _sender, _path, interface, prop):
    if interface.endswith("Player"):
        if prop == "PlaybackStatus":
            return GLib.Variant("s", state["status"])
        if prop == "Metadata":
            return metadata_variant()
        if prop == "Position":
            return GLib.Variant("x", state["position_us"])
        if prop == "LoopStatus":
            return GLib.Variant("s", "None")
        if prop == "Shuffle":
            return GLib.Variant("b", False)
        if prop.startswith("Can"):
            return GLib.Variant("b", True)
    else:
        if prop == "CanRaise" or prop == "CanQuit":
            return GLib.Variant("b", True)
        if prop == "Identity":
            return GLib.Variant("s", "FakeHarikuPlayer")
        if prop == "DesktopEntry":
            return GLib.Variant("s", "fakehariku")
        if prop in ("SupportedUriSchemes", "SupportedMimeTypes"):
            return GLib.Variant("as", [])
    return None


def method_call(_conn, _sender, _path, _interface, method, _params, invocation):
    if method == "Play":
        state["status"] = "Playing"
    elif method == "Pause":
        state["status"] = "Paused"
    elif method == "Stop":
        state["status"] = "Stopped"
    elif method == "Next":
        state["track"] = (state["track"] + 1) % len(TRACKS)
        state["position_us"] = 0
    invocation.return_value(None)


def on_tick():
    if state["status"] == "Playing":
        state["position_us"] += 1_000_000
    return True


def switch_track():
    state["track"] = 1
    state["position_us"] = 0
    return False


def pause_player():
    state["status"] = "Paused"
    return False


def main():
    node = Gio.DBusNodeInfo.new_for_xml(PLAYER_XML)
    conn = Gio.bus_get_sync(Gio.BusType.SESSION, None)
    for iface in node.interfaces:
        conn.register_object(
            "/org/mpris/MediaPlayer2", iface, method_call, get_property, None
        )
    Gio.bus_own_name_on_connection(
        conn,
        "org.mpris.MediaPlayer2.fakehariku",
        Gio.BusNameOwnerFlags.NONE,
        None,
        None,
    )
    GLib.timeout_add(1000, on_tick)
    GLib.timeout_add(6000, switch_track)
    GLib.timeout_add(11000, pause_player)
    print("fake player siap", flush=True)
    GLib.MainLoop().run()
    return 0


if __name__ == "__main__":
    sys.exit(main())
