Wakey  |  Windows 10/11

将整个 ZIP 解压到当前用户的私有目录，双击 Start-Wakey.bat。
Intel 和 AMD 电脑选 amd64。Windows 11 ARM 电脑选 arm64。
不需要管理员权限。首次使用请在受信任的局域网中操作。
只在家中用手机直接唤醒电脑时，不用启动任何 EXE。

1   被控电脑  wakey-agent.exe
    首次输入设备 ID 和本机局域网 IPv4（用 ipconfig 查看，建议固定地址）。
    本机生成 agent.json 和 control.key。初始只允许 lock，默认仅模拟。
    把形如 192.168.1.20:8788 的地址填到桥接设备的 control 字段。
    私下将 control.key 里的密钥交给手机。防火墙只允许桥接 IP 访问 TCP 8788。
    如要启用更多操作，手动编辑 agent.json 的 allow 数组。
    可选值为 "lock"、"sleep"、"restart"、"shutdown"。
    测试通过后停止模拟，重新启动菜单，选 3 再按 Y 才执行真实操作。

2   常开主机  wakey-bridge.exe
    已经在飞牛、Docker 或 OpenWrt 部署桥接的用户可跳过。
    按提示输入目标 ID、MAC、目标网段广播地址和 UDP 端口。
    启用远程控制时，请输入被控电脑的 IP 和端口，ID 与 agent.json 一致。
    本机生成 devices.json 和 bridge.token，两者与被控端的文件不同。
    接口默认只监听 127.0.0.1:8787。手机端填写 HTTPS 反向代理地址、
    设备 ID 和 bridge.token 里的令牌。禁止把明文端口直接暴露到公网。

两个 EXE 都是控制台程序。运行中请保留窗口，按 Ctrl+C 停止。
再次启动沿用已有文件，改配置后要重启。勿分享或上传包含密钥的目录。
如有启动问题，请在解压目录打开终端执行 .\Start-Wakey.bat 查看错误。
更多部署说明见 https://github.com/Infinifar/Wakey/blob/main/docs/deployment.md
配对指南见 https://github.com/Infinifar/Wakey/blob/main/docs/control.md
