'use strict';
'require view';
'require form';

return view.extend({
    render: function () {
        var map = new form.Map('wakey', 'Wakey',
            _('Set up /etc/wakey.token and an HTTPS proxy to 127.0.0.1:8787 before enabling.'));
        var bridge = map.section(form.NamedSection, 'main', 'bridge', _('Bridge'));
        var enabled = bridge.option(form.Flag, 'enabled', _('Enable'));
        enabled.rmempty = false;

        var devices = map.section(form.GridSection, 'device', _('Devices'));
        devices.addremove = true;
        devices.anonymous = true;
        var id = devices.option(form.Value, 'id', _('Device ID'));
        id.rmempty = false;
        id.validate = function (_, value) {
            return /^[A-Za-z0-9_-]{1,48}$/.test(value) || 'Use 1-48 letters, digits, - or _.';
        };
        var mac = devices.option(form.Value, 'mac', _('MAC address'));
        mac.datatype = 'macaddr';
        mac.rmempty = false;
        var broadcast = devices.option(form.Value, 'broadcast', _('IPv4 broadcast address'));
        broadcast.datatype = 'ip4addr("nomask")';
        broadcast.rmempty = false;
        var port = devices.option(form.Value, 'port', _('UDP port'));
        port.datatype = 'port';
        port.default = '9';
        port.rmempty = false;
        return map.render();
    }
});
