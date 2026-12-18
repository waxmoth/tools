import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import St from 'gi://St';

import { Extension } from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';

import { STATE_CLASSES, pickView } from './status.js';

const STATUS_KEY = 'sitbreak';
const STATUS_FILE = 'sitbreak-panel.json';
const SOCKET_FILE = 'sitbreak.sock';
const DETAIL_LINES = 3;
const SOCKET_TIMEOUT = 300;

function reportError(err) {
    if (typeof globalThis.logError === 'function')
        globalThis.logError(err);
    else
        console.error(`sitbreak: ${err}`);
}

const SitBreakIndicator = GObject.registerClass(
class SitBreakIndicator extends PanelMenu.Button {
    _init() {
        // Since GNOME 45 the button itself is the panel widget; there is no
        // separate .actor. Visibility is controlled with this.visible.
        super._init(0.0, 'sitbreak', false);

        const runtime = GLib.get_user_runtime_dir();
        this._statusPath = GLib.build_filenamev([runtime, STATUS_FILE]);
        this._socketPath = GLib.build_filenamev([runtime, SOCKET_FILE]);

        const box = new St.BoxLayout({ style_class: 'sitbreak-box' });
        this._icon = new St.Icon({
            icon_name: 'appointment-soon-symbolic',
            style_class: 'system-status-icon sitbreak-icon',
        });
        this._text = new St.Label({
            text: '',
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'sitbreak-label',
        });
        box.add_child(this._icon);
        box.add_child(this._text);
        this.add_child(box);

        this._header = new PopupMenu.PopupMenuItem('sitbreak');
        this._header.setSensitive(false);
        this.menu.addMenuItem(this._header);

        this._details = [];
        for (let i = 0; i < DETAIL_LINES; i++) {
            const item = new PopupMenu.PopupMenuItem('');
            item.setSensitive(false);
            this._details.push(item);
            this.menu.addMenuItem(item);
        }

        this.menu.addMenuItem(new PopupMenu.PopupSeparatorMenuItem());

        this._toggle = new PopupMenu.PopupMenuItem('');
        this._toggle.connect('activate', () => {
            if (this._state === 'break')
                return;
            this._command(this._paused ? 'resume' : 'pause');
        });
        this.menu.addMenuItem(this._toggle);

        this._reload = new PopupMenu.PopupMenuItem('');
        this._reload.connect('activate', () => this._command('reload'));
        this.menu.addMenuItem(this._reload);

        this._paused = false;
        this._state = 'off';
        this._labels = null;
        this._timerId = 0;
        this._shown = false;
        this.visible = false;

        this.connect('destroy', () => this._stopTimer());

        this.refresh();
        this._timerId = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 1, () => {
            this.refresh();
            return GLib.SOURCE_CONTINUE;
        });
    }

    refresh() {
        const view = pickView(this._readStatus());
        this._setShown(view !== null);
        if (!view)
            return;

        for (const name of STATE_CLASSES.concat('sitbreak-urgent'))
            this.remove_style_class_name(name);
        for (const name of view.classes)
            this.add_style_class_name(name);

        if (this._text.text !== view.text)
            this._text.text = view.text;
        this._icon.icon_name = view.icon;
        this._header.label.text = view.status;
        for (let i = 0; i < this._details.length; i++)
            this._details[i].label.text = view.details[i] ?? '';

        if (view.labels)
            this._labels = view.labels;
        this._state = view.state;
        this._paused = view.paused;
        this._toggle.label.text = this._labels
            ? (this._paused ? this._labels.resume : this._labels.pause)
            : (this._paused ? 'Resume timer' : 'Pause timer');
        // A break that already started cannot be paused.
        this._toggle.setSensitive(view.state !== 'break');
        this._reload.label.text = this._labels
            ? this._labels.reload
            : 'Reload config';
    }

    _setShown(shown) {
        if (this._shown === shown)
            return;
        this._shown = shown;
        this.visible = shown;
    }

    _stopTimer() {
        if (this._timerId) {
            GLib.source_remove(this._timerId);
            this._timerId = 0;
        }
    }

    /** Read the snapshot the daemon writes once per second. */
    _readStatus() {
        try {
            const file = Gio.File.new_for_path(this._statusPath);
            const [, bytes] = file.load_contents(null);
            return JSON.parse(new TextDecoder().decode(bytes));
        } catch (err) {
            return null;
        }
    }

    /** Send a control command to the daemon, then redraw right away. */
    _command(command) {
        try {
            const client = new Gio.SocketClient({ timeout: SOCKET_TIMEOUT });
            const address = new Gio.UnixSocketAddress({ path: this._socketPath });
            const connection = client.connect(address, null);

            const out = connection.get_output_stream();
            out.write_all(`${command}\n`, null);
            out.flush(null);

            const input = new Gio.DataInputStream({
                base_stream: connection.get_input_stream(),
            });
            input.read_line_utf8(null);
            connection.close(null);
        } catch (err) {
            reportError(new Error(`sitbreak: ${command} failed: ${err}`));
        }
        this.refresh();
    }
});

export default class SitBreakExtension extends Extension {
    enable() {
        // A leftover indicator would make addToStatusArea throw.
        Main.panel.statusArea[STATUS_KEY]?.destroy();
        this._indicator = new SitBreakIndicator();
        try {
            Main.panel.addToStatusArea(STATUS_KEY, this._indicator, 0, 'right');
        } catch (err) {
            // Do not leak the indicator and its refresh timer.
            this._indicator.destroy();
            this._indicator = null;
            throw err;
        }
    }

    disable() {
        this._indicator?.destroy();
        this._indicator = null;
    }
}
