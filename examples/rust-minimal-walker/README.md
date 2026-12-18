# rust-minimal-walker

零第三方依赖的最小可运行 Rust 示例，完整演示 `graph-harness` 的四件核心工具：

1. **死胡同检查（Tarjan `SCC == 1`）**：校验程序图里没有任何卡死或不可达的孤岛节点。
2. **覆盖引导图上随机行走（`CoverageWalker`）**：90% 按历史访问次数反向加权抽合法边与故障边 + 10% 故意发非法边试探越界。
3. **不变量与兄弟零串扰（`MultiTabCore`）**：在 2 个终端标签的异步发送核心里，操作任意一个标签时，校验另一个未触及标签的状态一比特都不变，且非法边与故障边绝不触发外部终端副作用。
4. **撞红自动最小缩减（`shrink_minimal` / `ddmin`）**：故意把不可变版本栅栏检查关掉（`skip_guard_check = true`），让随机行走器自动撞出“过期远端上传回调误发草稿”的竞态 Bug（从 129 步跨双标签随机序列，在几毫秒内自动砍成 **5 步 1-最小复现序列**，并剥离掉全部无关兄弟标签噪音）：
   `Register -> SendRemote -> Unregister -> Register -> RemoteUploadDone`（旧会话上传回调错误打进新注册的 Agent 会话；另一类 4 步路径则是 `ManualTerminalType` 打断后的 `input_version` 竞态）

## 运行方式

```sh
# 直接运行（默认 SEED=20260420，5,000 步）
cargo test --manifest-path examples/rust-minimal-walker/Cargo.toml

# 换不同随机种子或拉大步数压测
WALK_SEED=999 WALK_STEPS=50000 cargo test --manifest-path examples/rust-minimal-walker/Cargo.toml
```
