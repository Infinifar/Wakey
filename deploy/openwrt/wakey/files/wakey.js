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

        var origin = bridge.option(form.Value, 'public_url', _('Advertised HTTPS URL'),
            _('Leave empty to disable LAN discovery. Device IDs are visible to this network.'));
        origin.placeholder = 'https://wake.example.com';
        var nic = bridge.option(form.Value, 'discovery_interface', _('Trusted LAN interface'));
        nic.default = 'br-lan';
        nic.depends({ public_url: /.+/ });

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
        var control = devices.option(form.Value, 'control', _('Desktop control endpoint'),
            _('Optional private IPv4:port of the paired Wakey agent. Leave empty to disable power controls.'));
        control.placeholder = '192.168.1.20:8788';
        control.datatype = 'ipaddrport';
        return map.render();
    }
});
