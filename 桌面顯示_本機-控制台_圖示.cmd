@echo off
rem http://david740204.pixnet.net/blog/post/448491410-windows-server-2012-r2-桌面-顯示-本機-控制台-圖示

Rundll32.exe shell32.dll,Control_RunDLL desk.cpl,,0 
@echo off