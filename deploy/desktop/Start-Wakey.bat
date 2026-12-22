@echo off
setlocal
chcp 65001 >nul
title Wakey
pushd "%~dp0" || goto fail
if not exist wakey-agent.exe goto missing
if not exist wakey-bridge.exe goto missing
echo.
echo   Wakey   ^|   请先完整解压到自己的私有目录
echo.
echo   1   被控电脑   模拟测试，不执行电源操作
echo   2   常开主机   运行唤醒桥接
echo   3   被控电脑   允许真实操作，限 agent.json 中的 allow 列表
echo   0   退出
echo.
choice /C 1230 /N /M "请选择 / Select [1,2,3,0] "
if errorlevel 4 goto done
if errorlevel 3 goto enable
if errorlevel 2 goto bridge
if errorlevel 1 goto test
goto fail

:test
".\wakey-agent.exe" --setup || goto fail
echo 模拟模式。按 Ctrl+C 停止。
".\wakey-agent.exe" --dry-run || goto fail
goto done

:enable
choice /C YN /N /M "确认允许已配对的设备执行真实操作？[Y/N] "
if errorlevel 2 goto done
if not errorlevel 1 goto done
".\wakey-agent.exe" --setup || goto fail
".\wakey-agent.exe" --enable || goto fail
goto done

:bridge
".\wakey-bridge.exe" --setup || goto fail
".\wakey-bridge.exe" || goto fail
goto done

:missing
echo 请把 ZIP 完整解压，让两个 EXE 和 Start-Wakey.bat 放在一起。
:fail
echo.
echo 启动失败。请检查上方报错、处理器架构、目录权限、IP 地址和端口。
echo Could not start Wakey. Check the error above and read README.txt.
pause
exit /b 1
:done
popd
exit /b 0
