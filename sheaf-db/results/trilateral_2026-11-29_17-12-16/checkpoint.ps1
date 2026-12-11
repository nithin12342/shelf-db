$f = 'C:\Users\thela\OneDrive\Desktop\folder\shelf-db\sheaf-db\results\trilateral_2026-11-29_17-12-16\progress_15min.txt'
$t = Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz'
$h = git -C 'C:\Users\thela\OneDrive\Desktop\folder\shelf-db' rev-parse --short HEAD
Add-Content -Path $f -Value "$t checkpoint head=$h"
