"""Registry-ordered matched TLS backend switch. Smoke only; no winner inference."""
import argparse
import json
from pathlib import Path
from postgres_smoke import Host, block, lifecycle_smoke
from postgres_schema import validate_block, validate_lifecycle
from sanitize import exact
from registry import scenario, digest, load


def paired_smoke(binary, output, cell_id, repeat=0, state=None):
    cell=scenario(cell_id)
    if repeat not in range(cell['repeats']):
        raise ValueError('invalid repeat')
    if cell['family']=='stop-restart' and state not in cell['states']:
        raise ValueError('restart state required')
    if cell['family']!='stop-restart' and state is not None:
        raise ValueError('unexpected state')
    order=cell['backend_order'][repeat]
    results=[]
    for code in order:
        backend={'A':'reference','B':'postgres'}[code]
        folder=Path(output)/backend
        folder.mkdir(parents=True,exist_ok=True)
        with Host(binary,folder,backend) as host:
            lifecycle=[]
            if cell['family'] in ('background','reconnect','stop-restart'):
                result,lifecycle=lifecycle_smoke(host,cell_id,state,repeat)
            else:
                result=block(host,cell_id)
        validate_block(result,cell_id)
        if not host.closed:
            raise ValueError('backend listener closure missing')
        results.append(dict(adapter=backend,block=result,lifecycle=lifecycle,listener_closed=host.closed))
        # Host exit has joined all transports and stopped the engine before switch.
    report=dict(schema=1,mode='smoke',registry_sha384=digest(),scenario=cell_id,
                repeat=repeat,state=state,order=order,results=results,qualification=False)
    validate_pair(report)
    (Path(output)/'paired.json').write_text(json.dumps(report,allow_nan=False,indent=2)+'\n')
    if not all(r['block']['delivery_complete'] and r['block']['clock_valid'] and r['block']['admitted']==r['block']['scheduled'] for r in results):
        raise ValueError('paired smoke incomplete')
    return report


def validate_pair(report):
    exact(report,{'schema','mode','registry_sha384','scenario','repeat','state','order','results','qualification'})
    cell=scenario(report['scenario'])
    if (report['schema']!=1 or report['mode']!='smoke' or report['registry_sha384']!=digest() or
            type(report['repeat']) is not int or report['repeat'] not in range(cell['repeats']) or
            report['order']!=cell['backend_order'][report['repeat']] or report['qualification'] is not False):
        raise ValueError('pair vocabulary')
    if (cell['family']=='stop-restart' and report['state'] not in cell['states']) or (cell['family']!='stop-restart' and report['state'] is not None):
        raise ValueError('pair state')
    if len(report['results'])!=2:
        raise ValueError('pair count')
    for code,row in zip(report['order'],report['results']):
        exact(row,{'adapter','block','lifecycle','listener_closed'})
        if row['adapter']!={'A':'reference','B':'postgres'}[code] or row['listener_closed'] is not True:
            raise ValueError('pair backend')
        validate_block(row['block'],cell['id'])
        lifecycle=row['lifecycle']
        expected=2*len(cell['receivers']) if cell['family']=='background' else len(cell['receivers']) if cell['family'] in ('reconnect','stop-restart') else 0
        if not isinstance(lifecycle,list) or len(lifecycle)!=expected:
            raise ValueError('pair lifecycle count')
        if cell['family']=='background':
            expected_ids={(r,load()['background_states'][r][report['repeat']],phase)
                          for r in cell['receivers'] for phase in cell['phases']}
        elif cell['family'] in ('reconnect','stop-restart'):
            expected_ids={(r,report['state'] or 'outage','post-resume') for r in cell['receivers']}
        else:
            expected_ids=set()
        for record in lifecycle:
            validate_lifecycle(record)
            if record['scenario']!=cell['id'] or record['repeat']!=report['repeat']:
                raise ValueError('pair lifecycle identity')
        if {(r['receiver'],r['state'],r['phase']) for r in lifecycle}!=expected_ids:
            raise ValueError('pair lifecycle phases')
    return report


if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--binary',type=Path,required=True)
    p.add_argument('--output',type=Path,required=True)
    p.add_argument('--scenario',required=True)
    p.add_argument('--repeat',type=int,default=0)
    p.add_argument('--state')
    a=p.parse_args()
    paired_smoke(a.binary.resolve(),a.output.resolve(),a.scenario,a.repeat,a.state)
