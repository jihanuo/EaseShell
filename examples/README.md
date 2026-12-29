# A small round trip · 试一次文件往返

Use a new empty directory on a test host with Python 3. No production data or third-party packages are needed.

1. Open a terminal next to the remote file browser. Confirm both show the same directory.
2. Save [report.py](report.py) and [sample.csv](sample.csv) locally. Select both in Explorer, copy them, then press Ctrl+Shift+V in the terminal. Check the destination and confirm the upload. Dragging the pair into the remote folder also works.
3. Run `python3 report.py`. The script reads the example data and creates a new `report.txt`. If that file already exists it stops without replacing it.
4. Refresh the file pane and drag the report to a local folder. It should contain `3 rows · 42 requests`.

在配备 Python 3 的测试主机上进入一个新的空目录。把示例脚本与 CSV 保存到电脑，一起复制，在终端按 Ctrl+Shift+V，确认目录后上传。也可以直接拖进文件栏。运行 `python3 report.py`，刷新文件页，将新生成的 `report.txt` 下载或拖回本地。脚本只读取示例数据，遇到同名结果会停止。
