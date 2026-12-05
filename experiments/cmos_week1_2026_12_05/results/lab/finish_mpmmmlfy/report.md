# 模拟电路项目成果汇总

## 1. 开源项目实操

Bridge已真实读取工艺与器件；VCO已生成Class-B NMOS演示电路文件；oa-git已导出真实原理图快照并比较PMOS宽度修改。修改后用户确认恢复到280n。

## 2. Harness

DRC入口已复跑；统一DRC/LVS入口已用于真实LVS。已串联PEX、Spectre仿真、波形导出及指标计算。当前由用户转交LLM命令与结果，尚未接入LLM API自动控制循环。

## 3. 算法研究与原型

已形成ALIGN、MAGICAL和SymDetect调研及对照实验方向。双层A*原型已验证直连、绕障、换层和无路可走四类案例。这是抽象网格预实验，真实LLM A/B与SMIC工艺布线实验尚未执行。

## 4. 反相器电路流程

修复单元：ZYN_BRIDGE_DAY1 / inv_fix_KMHIBp / layout。
LVS报告：CORRECT；已完成Calibre PEX及Spectre前后仿。
修复版DRC仍有52条结果，尚未清零。

### 前后仿指标

| 指标 | 前仿 | 后仿 | 变化量 |
|---|---:|---:|---:|
| VOH（V） | 1.19075 | 1.19049 | -0.000260342 |
| VOL（V） | 1.02687e-07 | 1.15781e-07 | 1.3094e-08 |
| tpHL（ns） | 4.69006 | 4.71336 | 0.0233016 |
| tpLH（ns） | 10.9492 | 10.9868 | 0.0376259 |
| rise（ns） | 23.7927 | 23.8896 | 0.0969345 |
| fall（ns） | 8.95715 | 9.02623 | 0.0690744 |

延迟采用对应输入、输出50%VDD边沿；上升/下降时间采用10%与90%VDD。排除最初一对输入边沿，各有效窗口取中位数；详细窗口保存在metrics.json。
相同输入、供电、温度、模型设置和外部负载，后仿替换为PEX子电路。

前后仿完整摆幅检查：True
全部指标均测得：True
模型尺寸或scale关键警告：True

未测得的指标保留为空，不以估算值替代。当前结果用于流程验证；DRC与模型适用范围问题仍须处理。

## 展示文件

- report.md：四项进度与结果
- comparison.csv / comparison.json：前后仿比较
- pre/waves.csv、post/waves.csv：真实波形数据
- pre/metrics.json、post/metrics.json：测量窗口和指标
- evidence/：LVS、DRC、oa-git修改比较及脚本
- routing_results/：抽象布线实验结果