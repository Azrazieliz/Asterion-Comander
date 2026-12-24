"""Exact arbitrary-precision symbolic calculus independently assessed by
SymPy rational algebra (external oracle, never provided to native engine).
Usage: verify.py KERNEL OUTDIR
"""
import hashlib,json,subprocess,sys
from pathlib import Path
import sympy as sp
kernel,out=map(lambda p:Path(p).resolve(),sys.argv[1:3]);out.mkdir(parents=True,exist_ok=True)
grant={'memoryBytes':768<<20,'steps':3000000}
def native(mode,expr,**kwargs):
    q={'operation':'cognition.science.exact_algebra','mode':mode,'expression':expr,'sourceRoot':'utterance:'+hashlib.sha256(expr.encode()).hexdigest(),'grant':grant,**kwargs}
    p=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
    return json.loads(p.stdout.splitlines()[0])
def good(r):assert r['ok'],r;return r['result']
def poly(terms):
    return sum((sp.Rational(t['coefficient'])*sp.prod(sp.Symbol(k)**n for k,n in t['powers'].items())for t in terms),sp.S.Zero)
def rat(x):return poly(x['numerator'])/poly(x['denominator'])
def exact(a,b):assert sp.cancel(a-b)==0,(a,b,sp.cancel(a-b))
x,y,z=sp.symbols('x y z');reports=[]
expr='((123456789012345678901234567890*x^7*y^3 - 3.125*x^2*y + 7)^2)/(x^2 + 2*y)^3'
r=good(native('gradient',expr,variables=['x','y','z']));source=sp.sympify(expr.replace('^','**'),rational=True)
for d in r['derivatives']:exact(rat(d['result']),sp.diff(source,sp.Symbol(d['variable'])));assert d['result']['originalNonzeroDomains']
reports.append({'mode':'arbitrary-precision multivariate rational gradient','original':expr,'actual':r})
expr='(x^5-y^5)/(x-y)';other='x^4+x^3*y+x^2*y^2+x*y^3+y^4'
r=good(native('identity',expr,otherExpression=other));assert r['identityHoldsOnCommonOriginalDomain'] and r['exactCrossPolynomialDifference']==[] and r['commonOriginalNonzeroDomains'];reports.append({'mode':'exact polynomial identity with retained singular domain','original':expr,'actual':r})
r=good(native('identity',expr,otherExpression=other+'+1'));assert not r['identityHoldsOnCommonOriginalDomain'] and poly(r['exactCrossPolynomialDifference'])!=0;reports.append({'mode':'false identity exact polynomial disproof','original':expr,'actual':r})
expr='((x+2*y)^6 - 3*x^4*z + 123456789012345678901234567890*y^3)/7'
r=good(native('integrate',expr,variable='x',lower='1/3',upper='5/2'));source=sp.sympify(expr.replace('^','**'),rational=True);assert r['antiderivative']['exactDerivativeIdentityVerified']
exact(sp.diff(rat(r['antiderivative']['rationalPart']),x),source);exact(rat(r['definiteIntegral']['rationalPart']),sp.integrate(source,(x,sp.Rational(1,3),sp.Rational(5,2))))
reports.append({'mode':'multivariate polynomial exact antiderivative and rational definite bounds','original':expr,'actual':r})
expr='(4*x^3 + 5*x*y - 7*y^2)/(x^2*y)'
r=good(native('integrate',expr,variable='x',lower='1',upper='3'));source=sp.sympify(expr.replace('^','**'),rational=True)
anti=rat(r['antiderivative']['rationalPart']);log_derivative=sum((rat(t['coefficient'])/sp.Symbol(t['logAbsoluteVariable'])for t in r['antiderivative']['logTerms']),sp.S.Zero);exact(sp.diff(anti,x)+log_derivative,source)
definite=rat(r['definiteIntegral']['rationalPart'])+sum((rat(t['coefficient'])*sp.log(sp.Rational(t['logExactPositiveRatio']))for t in r['definiteIntegral']['logTerms']),sp.S.Zero)
exact(definite,sp.integrate(source,(x,1,3)));reports.append({'mode':'Laurent antiderivative and symbolic log exact interval result','original':expr,'actual':r})
bad=native('integrate',expr,variable='x',lower='-1',upper='1');assert not bad['ok'] and 'DOMAIN' in bad['error'],bad
r=good(native('differentiate','x/x',variable='x'));assert rat(r['derivatives'][0]['result'])==0 and r['derivatives'][0]['result']['originalNonzeroDomains'];reports.append({'mode':'canceled source singularity preserved','actual':r})
bad=native('normalize','(x+y+z)^20',grant={'memoryBytes':768<<20,'steps':10});assert not bad['ok'] and 'RESOURCE' in bad['error'],bad
report={'actualIndependentExactSymbolicCases':len(reports),'actualArbitraryPrecisionMultivariateRationalGradient':True,'actualExactCrossPolynomialIdentityAndDisproof':True,'actualPolynomialAndLaurentAntiderivativeIdentityProved':True,'actualOriginalExcludedDomainPreservedAndCrossingRejected':True,'actualExactSymbolicLogarithmDefiniteIntegral':True,'actualResourceGrantEnforced':True,'independentOracle':'SymPy, external exact symbolic comparison only; never supplied to native algorithm','reports':reports,'externalEffectsAuthorized':False}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:v for k,v in report.items()if not isinstance(v,(list,dict))}),flush=True)
