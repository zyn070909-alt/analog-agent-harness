"""LLM -> action -> optimizer -> run_once -> state loop."""
import argparse
import shutil
import subprocess
import sys
from pathlib import Path
from harness_common import now, read_json, validate_action, validate_result, write_json

HERE = Path(__file__).resolve().parent

def initial_state(config, circuit_dir):
    parameters = read_json(circuit_dir / 'parameters.json')
    metrics = None
    mp, rp = circuit_dir / 'metrics.json', circuit_dir / 'run_manifest.json'
    if mp.exists() and rp.exists():
        try:
            metrics = validate_result(read_json(mp), read_json(rp), 0)['metrics']
        except Exception:
            pass
    return {'version':'0.1','status':'running','stop_reason':None,'completed_rounds':0,
            'consecutive_failures':0,'current_parameters':parameters,'current_metrics':metrics,
            'targets':config['targets'],'constraints':config['constraints'],'history':[]}

def input_from_state(state):
    summary = [{k:item.get(k) for k in ('round','action','status','metrics','error')}
               for item in state['history'][-5:]]
    return {'circuit':'TC2_stage','round':state['completed_rounds']+1,
            'current_parameters':state['current_parameters'],'current_metrics':state['current_metrics'],
            'targets':state['targets'],'constraints':state['constraints'],'history_summary':summary}

def execute_round(state, config, args):
    index = state['completed_rounds'] + 1
    round_dir = args.runs_dir / f'round_{index:04d}'
    if round_dir.exists():
        raise RuntimeError(f'已有历史目录，拒绝覆盖: {round_dir}')
    round_dir.mkdir(parents=True)
    snapshot = input_from_state(state)
    write_json(round_dir/'harness_input.json', snapshot)
    write_json(HERE/'harness_input.json', snapshot)
    record = {'round':index,'started_at':now(),'status':'running','action':None,'tools':[],
              'return_code':None,'parameters_before':state['current_parameters'],
              'metrics_before':state['current_metrics']}
    try:
        action_path = round_dir/'llm_action.json'
        if args.action_file:
            shutil.copyfile(args.action_file, action_path)
            record['tools'].append({'name':'manual_action','return_code':0})
        else:
            command = [sys.executable,str(HERE/'llm_adapter.py'),'--input',str(round_dir/'harness_input.json'),
                       '--output',str(action_path),'--config',str(args.llm_config),'--round-index',str(index)]
            process = subprocess.run(command,cwd=HERE,capture_output=True,text=True)
            (round_dir/'llm_adapter.log').write_text(process.stdout+process.stderr,encoding='utf-8')
            record['tools'].append({'name':'llm_adapter.py','command':command,'return_code':process.returncode})
            if process.returncode:
                raise RuntimeError(f'llm_adapter.py 失败，返回码 {process.returncode}')
        action = validate_action(read_json(action_path))
        write_json(HERE/'llm_action.json', action)
        record['action'] = action['action']
        if action['action'] == 'stop':
            record['status'] = 'stopped'
            state['status'],state['stop_reason'] = 'stopped','llm_stop'
        else:
            command = [sys.executable,str(HERE/'optimizer.py'),'--action',str(action_path),
                       '--config',str(args.config),'--round-dir',str(round_dir),
                       '--circuit-dir',str(args.circuit_dir)]
            process = subprocess.run(command,cwd=HERE,capture_output=True,text=True)
            (round_dir/'optimizer.log').write_text(process.stdout+process.stderr,encoding='utf-8')
            record['tools'].append({'name':'optimizer.py','command':command,'return_code':process.returncode})
            record['return_code'] = process.returncode
            if process.returncode:
                raise RuntimeError(f'optimizer.py 失败，返回码 {process.returncode}')
            result = read_json(round_dir/'optimizer_result.json')
            if result.get('status') != 'success':
                raise RuntimeError('optimizer_result.json 未标记 success')
            state['current_parameters'] = result['parameters']
            state['current_metrics'] = result['metrics']['metrics']
            state['consecutive_failures'] = 0
            record.update(status='success',parameters_after=state['current_parameters'],
                          metrics=state['current_metrics'],selected_trial=result['selected_trial'])
    except Exception as exc:
        record.update(status='failed',error=str(exc))
        state['consecutive_failures'] += 1
        if state['consecutive_failures'] >= config['max_consecutive_failures']:
            state['status'],state['stop_reason'] = 'stopped','consecutive_failures'
    finally:
        record['finished_at'] = now()
        write_json(round_dir/'round.json',record)
        state['history'].append({'round':index,'action':record['action'],'status':record['status'],
                                 'metrics':record.get('metrics'),'error':record.get('error'),
                                 'history_dir':str(round_dir)})
        state['completed_rounds'] = index
        write_json(args.state,state)
    return record

def main():
    p = argparse.ArgumentParser()
    p.add_argument('--config',type=Path,default=HERE/'harness_config.json')
    default_llm_config = HERE/'llm_config.json'
    if not default_llm_config.exists():
        default_llm_config = HERE/'llm_config.example.json'
    p.add_argument('--llm-config',type=Path,default=default_llm_config)
    p.add_argument('--state',type=Path,default=HERE/'harness_state.json')
    p.add_argument('--runs-dir',type=Path,default=HERE/'harness_runs')
    p.add_argument('--circuit-dir',type=Path,default=HERE.parent/'circuit-interface')
    p.add_argument('--action-file',type=Path,help='手写 action，只执行一轮')
    p.add_argument('--preflight',action='store_true')
    p.add_argument('--dry-run',action='store_true')
    args = p.parse_args()
    for name in ('config','llm_config','state','runs_dir','circuit_dir'):
        setattr(args,name,getattr(args,name).resolve())
    try:
        config = read_json(args.config)
        if isinstance(config.get('max_rounds'),bool) or not isinstance(config.get('max_rounds'),int) or config['max_rounds'] < 1:
            raise ValueError('max_rounds 必须是正整数')
        if isinstance(config.get('max_consecutive_failures'),bool) or not isinstance(config.get('max_consecutive_failures'),int) or config['max_consecutive_failures'] < 1:
            raise ValueError('max_consecutive_failures 必须是正整数')
        required = [args.circuit_dir/'run_once.py',args.circuit_dir/'parameters.json',HERE/'optimizer.py']
        if not args.action_file:
            required += [HERE/'llm_adapter.py',args.llm_config]
        missing = [str(path) for path in required if not path.is_file()]
        if missing:
            raise FileNotFoundError(f'运行环境缺少文件: {missing}')
        if args.preflight:
            if not (args.circuit_dir/'netlist'/'input.scs').is_file():
                raise FileNotFoundError('缺少电路网表 netlist/input.scs；真实 Spectre 运行不可用')
            print('Harness files ready; Spectre/netlist availability must be checked on the runner')
            return 0
        state = read_json(args.state) if args.state.exists() else initial_state(config,args.circuit_dir)
        if state['status'] == 'stopped':
            print(f"Harness already stopped: {state['stop_reason']}")
            return 0
        if args.dry_run:
            if not args.action_file:
                raise ValueError('--dry-run 需要 --action-file')
            action = validate_action(read_json(args.action_file))
            print(f"dry-run valid action: {action['action']}")
            return 0
        failed = False
        while state['status'] == 'running' and state['completed_rounds'] < config['max_rounds']:
            record = execute_round(state,config,args)
            print(f"round {record['round']}: {record['status']}")
            failed |= record['status'] == 'failed'
            if args.action_file:
                break
        if state['status'] == 'running' and state['completed_rounds'] >= config['max_rounds']:
            state['status'],state['stop_reason'] = 'stopped','max_rounds'
            write_json(args.state,state)
        print(f"Harness status={state['status']} reason={state['stop_reason']}")
        return 1 if failed else 0
    except Exception as exc:
        print(f'harness_controller error: {exc}',file=sys.stderr)
        return 1

if __name__ == '__main__':
    raise SystemExit(main())
