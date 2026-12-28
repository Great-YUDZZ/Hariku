// Ekstensi GNOME Shell Hariku untuk GNOME 48 (sesi Wayland/X11).
// Hanya membaca sinyal shell dan menulis JSON lines ke soket daemon.

import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const EXT_VERSION = '0.1.0';
const IDLE_TIMEOUT_MS = 5 * 60 * 1000;
const RECONNECT_SECONDS = 5;

export default class HarikuTrackerExtension extends Extension {
    enable() {
        this._socketPath = GLib.build_filenamev([
            GLib.get_user_runtime_dir(), 'hariku', 'events.sock',
        ]);
        this._connection = null;
        this._output = null;
        this._writeQueue = [];
        this._writing = false;
        this._connecting = false;
        this._reconnectId = 0;
        this._titleHandlerId = 0;
        this._titleWindow = null;
        this._idleWatchId = 0;
        this._activeWatchId = 0;

        this._display = global.display;
        this._focusHandlerId = this._display.connect(
            'notify::focus-window', () => this._reportFocus());
        this._sessionMode = Main.sessionMode;
        this._lockHandlerId = this._sessionMode.connect(
            'locked-changed', () => this._reportLock());

        this._setupIdleMonitor();
        this._connectSocket();
        this._reportFocus();
        this._reportLock();
    }

    disable() {
        if (this._reconnectId) {
            GLib.source_remove(this._reconnectId);
            this._reconnectId = 0;
        }
        this._disconnectTitleWatch();
        this._display.disconnect(this._focusHandlerId);
        this._sessionMode.disconnect(this._lockHandlerId);
        this._removeIdleWatches();
        this._closeSocket();
        this._display = null;
        this._sessionMode = null;
    }

    _socketAddress() {
        return new Gio.UnixSocketAddress({
            path: this._socketPath,
            abstract: false,
        });
    }

    _connectSocket() {
        if (this._connection || this._connecting) {
            return;
        }
        this._connecting = true;
        const client = new Gio.SocketClient({family: Gio.SocketFamily.UNIX});
        client.connect_async(this._socketAddress(), null, (source, result) => {
            this._connecting = false;
            try {
                this._connection = source.connect_finish(result);
                this._output = this._connection.get_output_stream();
                this._sendObject({type: 'hello', version: EXT_VERSION});
                this._reportFocus();
                this._reportLock();
            } catch (e) {
                console.log(`Hariku gagal tersambung: ${e}`);
                this._connection = null;
                this._output = null;
                this._scheduleReconnect();
            }
        });
    }

    _scheduleReconnect() {
        if (this._reconnectId) {
            return;
        }
        this._reconnectId = GLib.timeout_add_seconds(
            GLib.PRIORITY_DEFAULT, RECONNECT_SECONDS, () => {
                this._reconnectId = 0;
                this._connectSocket();
                return GLib.SOURCE_REMOVE;
            });
    }

    _closeSocket() {
        this._writeQueue = [];
        this._writing = false;
        try {
            this._output?.close(null);
        } catch (e) {
            // Soket mungkin sudah ditutup daemon, abaikan.
        }
        try {
            this._connection?.close(null);
        } catch (e) {
            // Sama seperti di atas.
        }
        this._output = null;
        this._connection = null;
    }

    _sendObject(obj) {
        if (!this._output) {
            this._connectSocket();
            return;
        }
        this._writeQueue.push(new GLib.Bytes(`${JSON.stringify(obj)}\n`));
        this._pumpWrites();
    }

    _pumpWrites() {
        if (this._writing || !this._output) {
            return;
        }
        const bytes = this._writeQueue.shift();
        if (!bytes) {
            return;
        }
        this._writing = true;
        this._output.write_bytes_async(bytes, GLib.PRIORITY_DEFAULT, null,
            (source, result) => {
                this._writing = false;
                try {
                    source.write_bytes_finish(result);
                    this._pumpWrites();
                } catch (e) {
                    console.log(`Hariku gagal menulis ke soket: ${e}`);
                    this._closeSocket();
                    this._scheduleReconnect();
                }
            });
    }

    _appIdForWindow(window) {
        const wmClass = window.get_wm_class?.() || '';
        if (wmClass) {
            return wmClass;
        }
        const tracker = Shell.WindowTracker.get_default();
        const app = tracker.get_application_for_pid(window.get_pid?.() || 0);
        return app?.get_id() || 'unknown';
    }

    _reportFocus() {
        const window = this._display?.focus_window;
        this._disconnectTitleWatch();
        if (!window) {
            return;
        }
        const appId = this._appIdForWindow(window);
        this._sendObject({
            type: 'focus',
            app_id: appId,
            title: window.get_title?.() || '',
        });
        this._titleWindow = window;
        this._titleHandlerId = window.connect('notify::title', () => {
            this._sendObject({
                type: 'title',
                app_id: appId,
                title: window.get_title?.() || '',
            });
        });
    }

    _disconnectTitleWatch() {
        if (this._titleWindow && this._titleHandlerId) {
            this._titleWindow.disconnect(this._titleHandlerId);
        }
        this._titleWindow = null;
        this._titleHandlerId = 0;
    }

    _reportLock() {
        this._sendObject({
            type: 'lock',
            locked: Boolean(this._sessionMode?.isLocked),
        });
    }

    _setupIdleMonitor() {
        try {
            const monitor = Meta.IdleMonitor.get_core();
            this._idleMonitor = monitor;
            this._idleWatchId = monitor.add_idle_watch(IDLE_TIMEOUT_MS, () => {
                this._sendObject({type: 'idle', idle: true});
            });
            this._activeWatchId = monitor.add_user_active_watch(() => {
                this._sendObject({type: 'idle', idle: false});
            });
        } catch (e) {
            this._idleMonitor = null;
            this._idleWatchId = 0;
            this._activeWatchId = 0;
        }
    }

    _removeIdleWatches() {
        if (!this._idleMonitor) {
            return;
        }
        if (this._idleWatchId) {
            this._idleMonitor.remove_watch(this._idleWatchId);
        }
        if (this._activeWatchId) {
            this._idleMonitor.remove_watch(this._activeWatchId);
        }
        this._idleMonitor = null;
        this._idleWatchId = 0;
        this._activeWatchId = 0;
    }
}
