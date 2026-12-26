"""Run original-goal-derived candidate self-checks on disposable local data.
Each command is a separate actual application process. These checks originate
from the same inferred requirements, not independently authored acceptance.
"""
import json
from pathlib import Path
import subprocess
import sys
import tempfile


def subset(actual, expected):
    return isinstance(actual, dict) and all(key in actual and actual[key] == value for key, value in expected.items())


def run():
    plan = json.loads(Path(__file__).with_name('derived_scenarios.json').read_text(encoding='utf-8'))
    reports = []
    for case in plan['cases']:
        steps = []
        with tempfile.TemporaryDirectory(prefix='control-derived-assessment-') as directory:
            database = str(Path(directory) / 'candidate.sqlite3')
            for step in case['steps']:
                args = [sys.executable, '-m', 'control_app', '--database', database, step['command'], '--data', json.dumps(step['input'], ensure_ascii=False)]
                try:
                    observed = subprocess.run(args, capture_output=True, text=True, timeout=15, check=False)
                    response = json.loads(observed.stdout)
                    expected = step['expected']; actual = response.get('result')
                    matched = response.get('ok') is expected['ok'] and (observed.returncode != 0 if expected.get('nonzeroExit') else observed.returncode == 0)
                    if 'resultSubset' in expected:
                        matched = matched and subset(actual, expected['resultSubset'])
                    if 'resultCount' in expected:
                        matched = matched and isinstance(actual, list) and len(actual) == expected['resultCount']
                    if 'firstResultSubset' in expected:
                        matched = matched and bool(actual) and subset(actual[0], expected['firstResultSubset'])
                    steps.append({'actualExitCode': observed.returncode, 'actualResponse': response, 'matchedDerivedExpectation': bool(matched)})
                except (subprocess.TimeoutExpired, ValueError, OSError) as exc:
                    steps.append({'matchedDerivedExpectation': False, 'actualExecutionFailure': type(exc).__name__})
        reports.append({'caseId': case['caseId'], 'actualStepObservations': steps, 'matchedSourceDerivedExpectation': bool(steps) and all(s['matchedDerivedExpectation'] for s in steps)})
    passed = bool(reports) and all(case['matchedSourceDerivedExpectation'] for case in reports)
    print(json.dumps({'schema': 'asterion.control.actual-candidate-derived-scenario-run/1', 'originalObjectiveSha256': plan['originalObjectiveSha256'], 'actualCases': reports, 'allDerivedCandidateCasesPassed': passed, 'independentOriginalAcceptanceEstablished': False, 'actualUserGoalFulfillmentEstablished': False, 'productionActivationAuthorized': False}, ensure_ascii=False))
    return 0 if passed else 1


if __name__ == '__main__':
    raise SystemExit(run())
