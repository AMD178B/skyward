# Marble OTA4 · 0.6.1

设备维护 AMD178B。基于 [kirklin/skyward](https://github.com/kirklin/skyward) 与 [OTA3](https://github.com/AMD178B/skyward/commit/1928ead)，选择性移植 [LazyBonesLZY/skyward 9e59f23](https://github.com/LazyBonesLZY/skyward/tree/9e59f23) 的启动、USB、存储、解密、刷包、备份、UI、KernelSU 页面及健壮性修复。感谢 LazyBones 和原项目贡献者。保留原许可。

## 使用
- 支持 5.10 与 6.6，使用原有双配置和当前槽位的驱动。保留 WLAN、系统 OTA、ADB sideload、fastbootd、空更新记录保护与驱动签名检查。6.6 按依赖可用性尝试 QRTR、PDR、ADSP 相关模块。实际可用性取决于 ROM 提供的模块和固件。
- 触摸固件预加载、DRM 唤醒、双击唤醒、振动清理、安装日志滚动与底部操作区、动态分区备份和常用 OTG 多分区挂载。NTFS 优先使用内核，另附静态 ntfs-3g 2022.10.3。对应源包见 Release，构建方式见 scripts/build_ntfs3g_android.sh。
- 手动 KernelSU 页面保留。自动安装默认关闭。此包无内置 LKM 或 ksuinit，依赖该载荷的操作不可用。
- Skyward 自身更新从 AMD178B/skyward 的最新正式 Release 获取。小米系统更新接口不变。OTA3 及更早镜像仍使用旧地址，首次升级需手动安装。单镜像 ZIP 专供 OTA4 及后续版本的自更新器读取，不能作为普通卡刷包。维护者发布时同步更新 github.rs 的 MARBLE_REVISION 和标签 marble-v0.6.1-otaN。镜像资产另行提供。
- 使用前备份对应槽位的 recovery，核验镜像摘要。若启动异常，用该设备已验证的原 recovery 恢复。不要混刷内核或其他分区。

## 验证边界
本次仅离线验证。待实机覆盖两代内核的启动、触摸、FBE、OTG 热插拔、WLAN、亮息屏、fastbootd、安装与自更新。未接入强制 CPU/UFS performance 调度。它可能缩短升频等待，也可能增加发热及电耗，不能据静态分析推断刷包耗时下降。后续在相同内核、包、温度和电量下分别对 CPU、UFS 做单变量交叉试验，比较解压、哈希、写入、同步耗时及温升，结束恢复原 governor。
