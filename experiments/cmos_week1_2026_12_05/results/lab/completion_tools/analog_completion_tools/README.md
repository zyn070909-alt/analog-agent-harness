# 模拟电路项目继续执行包

## 当前已有证据（2026-12-05）

- Bridge 已真实读取工艺/器件；VCO 已生成 Class-B NMOS 演示电路；oa-git 已抓取真实 OA 原理图并比较 PMOS 尺寸变更。用户报告已恢复 PMOS 宽度280n。
- 实验室 DRC 脚本已复跑：execution_ok=true，result_count=85，flat_result_count=95，M1_1=0。
- 自己电路的 LVS 已执行，结论 NOT COMPARED。提取网表顶层没有外部端口（EP=0）；NMOS 的 D/S 为同一提取网络，PMOS/NMOS 栅极为不同提取网络。这些需要修正和复查。
- 尚无自己的 PEX、后仿成功证据。已有 cmos_inv / yl_inv 文件只作配置参考，不是本电路结果。
- 当前 LLM 由用户人工转交命令和结果，尚无模型API自动决策循环。

## 文件

### eda_runner.py

统一的 DRC/LVS 批处理入口，读取经过验证的原有规则入口，在新目录保存 GDS/CDL、包装规则、日志、哈希和 result.json。不会修改原始 PDK、网表或版图。

这是新增脚本：已在当前工作环境做语法及报告分类检查，尚需在实验室进行真实 Calibre 运行验收。此前 run_drc.py 的成功不能替代这个新增脚本的现场验收。

实验室 DRC 示例：

```bash
python3 eda_runner.py drc --gds /home/project/SMIC110MMRF/ZYN/drc_local_t1bnqyve/inv_yn_day2.gds --deck /home/project/SMIC110MMRF/ZYN/drc_local_t1bnqyve/run.drc --output /home/project/SMIC110MMRF/ZYN/week1_harness/unified_runs
```

实验室 LVS 示例：

```bash
python3 eda_runner.py lvs --gds /home/project/SMIC110MMRF/ZYN/drc_local_t1bnqyve/inv_yn_day2.gds --deck /home/project/SMIC110MMRF/ZYN/lvs_inv_b8tdl2s8/run.lvs --source /home/project/SMIC110MMRF/ZYN/inv_yn_day2.cdl --output /home/project/SMIC110MMRF/ZYN/week1_harness/unified_runs
```

LVS 的 verification 分为 pass、mismatch、not_compared、unknown。运行成功与电路匹配分开记录。

### audit.il

读取自己的版图端口、标签图层、实例位置和实际PCell引脚外框，输出 /tmp/inv_audit.txt。不会修改OA。经真实环境加载后才可确认该PDK引脚是否都以pin图形公开；空项需要进一步检查，不自动猜测。

复制到实验室 /tmp/audit.il 后，在CIW手输：

```lisp
load("/tmp/audit.il")
```

SSH终端查看：`cat /tmp/inv_audit.txt`。基于这些坐标再生成标签/连接修复脚本；不得按截图估计坐标直接更改。

### router_demo.py

执行 `python3 router_demo.py`，生成 routing_results/ 下的JSON、CSV及SVG。无需第三方依赖。

这是抽象网格上固定直线参考与双层A*的算法预实验。四个案例分别验证直连、绕障、通过两个通孔换层、正确返回无路可走。路径校验器检查端点、障碍、邻接和换层条件。

固定直线参考不是LLM输出；这里没有调用LLM、真实PCell、SMIC规则或Calibre，不能报告为真实LLM A/B实验、工艺DRC或完整自动布线系统。耗时是当前机器实测，不代表实验室工具耗时。

## 真实 A/B 实验计划

先固定器件位置和几何，只比较路径决策，避免同时改变布局和布线。A组由同一模型在固定提示、预算和规则下输出路线；B组由该模型生成高层约束并调用A*。每组执行5次，固定输入、几何、端口、允许层、时间和重试次数，保存模型版本、提示、返回、算法版本、随机种子和人工干预。

接口需包含 schema_version、单位um、工艺网格、真实层/通孔映射、障碍、带层和形状的引脚、源漏栅及体端网络、约束、器件朝向；输出放置、走线、通孔、未完成网络及运行状态。网格只是规划抽象，线宽/间距要通过膨胀障碍、通孔包围等规则处理，最后以Calibre为准。

评价连接完成率、DRC结果、LVS匹配、金属长度、通孔、耗时、人工干预。正确性优先，验证通过的样本再比较PEX后仿的t_pHL、t_pLH、10%-90%上升/下降时间。同样的模型、温度、供电、输入、外部负载和周期选择用于前后仿。

ALIGN为后续候选，接入需要工艺规则、器件抽象、引脚访问、层/通孔映射和回写适配验证，不能假定仅填一个layers.json即可使用。MAGICAL是模块化备选。SymDetect用于器件对称约束预测，可在扩展差分对/电流镜时评估；训练数据可用性、旧依赖移植和运行时间均需实测。

来源：
- https://github.com/ALIGN-analoglayout/ALIGN-public
- https://github.com/magical-eda/MAGICAL
- https://github.com/PKU-IDEA/SymDetect
- https://yibolin.com/publications/papers/ANALOG_ASPDAC2021_Gao.pdf

## 下一步的依赖顺序

1. 读取真实版图引脚和标签，恢复端口识别，定位并修正提取连接。
2. 重新导出GDS、运行自己的LVS，检查器件和参数匹配。
3. 在独立目录复用经过核对的PEX配置，核对端口顺序和寄生网表。
4. 用相同测试平台运行前后仿并测量指标。
5. 接入真实LLM调用并运行A/B实验；抽象算法预实验单独展示。
