#!/usr/bin/env python3
"""Read-only prerequisites for the private Android release host; never unlock a release.

Checks installed inputs, no APKs, builds, SDK managers, package installers or network.
Private paths, endpoint/cert bytes, keytool output and credentials never enter the receipt.
This NDK-host diagnostic does not replace the original phone-native build route.
"""
import argparse
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import xml.etree.ElementTree as ET

from check_control_android_aar_sdk import MINIMUM_GRADLE, declaration
from control_ai_release_pack import _OWNER_CERT
from control_cellular_asset import read_cellular_asset

ROOT = Path(__file__).resolve().parents[1]
SDK_PACKAGE = 'platforms;android-37.2'
QAIRT = '2.50.40.260831'
BUILD_TOOLS = '36.0.0'  # AGP 9.4.0 default, not the package install/target API.
REMOTE = 'aarch64-linux-android'


def local_file(path):
    return path is not None and path.is_file() and path.stat().st_size > 0


def run_local(command, env=None):
    return subprocess.check_output([str(x) for x in command], stdin=subprocess.DEVNULL,
                                   stderr=subprocess.STDOUT, text=True, encoding='utf-8',
                                   errors='replace', timeout=15, env=env)


def package_is(path, package):
    marker = path / 'package.xml'
    if not local_file(marker) or marker.stat().st_size > 1024 * 1024:
        return False
    metadata = ET.parse(marker).getroot()
    local = [x for x in metadata if x.tag.rsplit('}',1)[-1] == 'localPackage']
    return len(local) == 1 and local[0].get('path') == package


def original_key_entry(output):
    # keytool -list -v for the named private-key alias. Only the leaf may
    # establish signer identity; a chain's unrelated trust anchor cannot.
    if not re.search(r'(?m)^\s*Entry type:\s*PrivateKeyEntry\s*$', output):
        return False
    chain = list(re.finditer(r'(?m)^[ \t]*Certificate\[(\d+)\]:[ \t]*$',output))
    if not chain or chain[0][1] != '1':
        return False
    leaf = output[chain[0].end():chain[1].start() if len(chain)>1 else len(output)]
    observed = re.findall(r'(?m)^\s*SHA256:\s*((?:[A-Fa-f0-9]{2}:){31}[A-Fa-f0-9]{2})\s*$', leaf)
    return len(observed) == 1 and observed[0].replace(':','').lower() == _OWNER_CERT


def safe_probe(action):
    try:
        return bool(action())
    except (OSError, ValueError, ET.ParseError, subprocess.SubprocessError):
        return False


def inspect(root, revision, env, *, builds_dir=None, key_probe=run_local,
            run=run_local, windows=None):
    if not re.fullmatch('[a-f0-9]{40}', revision):
        raise ValueError('Pass the full, approved source revision')
    windows = (os.name == 'nt') if windows is None else windows
    exe = '.exe' if windows else ''
    script = '.bat' if windows else ''
    default_host = 'windows-x86_64' if windows else ('darwin-x86_64' if platform.system() == 'Darwin' else 'linux-x86_64')
    def supplied(key):
        return Path(env[key]) if env.get(key) else None
    sdk_home, sdk_root = supplied('ANDROID_HOME'), supplied('ANDROID_SDK_ROOT')
    sdk = sdk_home or sdk_root
    ndk = supplied('ANDROID_NDK_HOME')
    jdk = supplied('JAVA_HOME')
    gradle = supplied('GRADLE_HOME')
    qairt = supplied('QNN_SDK_ROOT')
    endpoint = supplied('ASTERION_CONTROL_PRIVATE_CELLULAR_ASSET')
    key = supplied('ASTERION_OWNER_KEYSTORE_PATH')
    host = env.get('ANDROID_NDK_HOST', default_host)
    if host not in ('windows-x86_64','darwin-x86_64','linux-x86_64'):
        ndk = None
    ndk_tools = ndk / 'toolchains/llvm/prebuilt' / host if ndk else None
    default_shader = ndk / 'shader-tools' / host / ('glslc' + exe) if ndk else None
    vulkan = supplied('ASTERION_VULKAN_HEADERS') or (ndk_tools / 'sysroot/usr/include' if ndk_tools else None)
    prefix = sdk / 'platforms/android-37.2' if sdk else None
    tools = sdk / f'build-tools/{BUILD_TOOLS}' if sdk else None
    keytool = jdk / 'bin' / ('keytool' + exe) if jdk else None
    compiler = jdk / 'bin' / ('javac' + exe) if jdk else None
    checkout = lambda *a: run(['git','-C',root,*a]).strip()
    checks = {}
    def check(name, verify):
        checks[name] = safe_probe(verify)

    check('expectedCleanSource', lambda: checkout('rev-parse','HEAD') == revision and
          not checkout('--no-optional-locks','status','--porcelain=v1','--untracked-files=normal'))
    check('androidSourceContract37_2Agp9_4', lambda: declaration(root) == ((37,2),(9,4,0)))
    # General readiness can be inspected without choosing a release. Once a
    # candidate is supplied, require its explicit paired-device counterpart.
    candidate = env.get('ASTERION_CONTROL_RELEASE_VERSION_CODE')
    incumbent = env.get('ASTERION_CONTROL_INCUMBENT_VERSION_CODE')
    if candidate is not None or incumbent is not None:
        check('candidateVersionNewerThanPairedInstall', lambda: candidate is not None
              and incumbent is not None and re.fullmatch('[1-9][0-9]{0,8}', candidate)
              and re.fullmatch('[1-9][0-9]{0,8}', incumbent)
              and int(candidate) > max(941, int(incumbent)))
    check('androidSdkPathsConsistent', lambda: not (sdk_home and sdk_root) or sdk_home.resolve() == sdk_root.resolve())
    check('installedSdkPlatform37_2', lambda: prefix is not None and package_is(prefix,SDK_PACKAGE)
          and local_file(prefix / 'android.jar') and local_file(prefix / 'source.properties'))
    check('installedAgpBuildTools36_0_0', lambda: tools is not None and package_is(tools,'build-tools;'+BUILD_TOOLS)
          and all(local_file(tools / name) for name in ('aapt'+exe,'aapt2'+exe,'zipalign'+exe,'apksigner'+script)))
    # The required vendor AAR has Java 24 classfiles even though the app targets Java 17.
    check('jdk25CompilerAndTools', lambda: local_file(compiler) and local_file(keytool)
          and all(local_file(jdk / 'bin' / (name+exe)) for name in ('java','jar'))
          and re.fullmatch(r'javac 25(?:\.[0-9]+){0,3}(?:[-+][A-Za-z0-9._-]+)?',run([compiler,'-version']).strip()) is not None)
    # The official Unix and Windows scripts both load the CLI main and agent.
    # A launcher JAR alone cannot distinguish an interrupted extraction.
    check('installedGradle9_6_0Layout', lambda: gradle is not None and all(
          local_file(gradle / name) for name in (
              'bin/gradle'+script, f'lib/gradle-launcher-{MINIMUM_GRADLE}.jar',
              f'lib/gradle-gradle-cli-main-{MINIMUM_GRADLE}.jar',
              f'lib/agents/gradle-instrumentation-agent-{MINIMUM_GRADLE}.jar')))
    check('productionNdkProfileWithoutFixtures', lambda: env.get('ASTERION_ANDROID_HOST','') in ('','ndk')
          and env.get('ASTERION_PHONE_QUALIFICATION_FIXTURES','0') == '0')
    check('ndkArm64ToolchainInventory', lambda: ndk_tools is not None and all(
          local_file(ndk_tools / 'bin' / name) for name in (
              REMOTE+'29-clang'+('.cmd' if windows else ''),REMOTE+'29-clang++'+('.cmd' if windows else ''),
              'llvm-ar'+exe,'llvm-strip'+exe,'llvm-readelf'+exe)))
    rustc = shutil.which('rustc',path=env.get('PATH',''))
    cargo = shutil.which('cargo',path=env.get('PATH',''))
    # Disable rustup's implicit install and check that std actually exists, not just a nominal directory.
    rust_env = dict(env,RUSTUP_AUTO_INSTALL='0',CARGO_NET_OFFLINE='true')
    def installed_rust_target():
        if not (rustc and cargo):
            return False
        target = Path(run([rustc,'--target',REMOTE,'--print','target-libdir'],rust_env).strip())
        return target.is_absolute() and any(p.is_file() for p in target.glob('libstd-*.rlib'))
    check('rustArm64TargetInstalled', installed_rust_target)
    check('licensedQairtOwnerAcknowledgementPresent', lambda: env.get('ASTERION_QAIRT_LOCAL_LICENSE_ACK') == '1')
    # The original NDK builder consumes an installed tree. This confirms files,
    # not licensing, archive provenance, or native accelerator qualification.
    check('installedQairtV81FileInventory', lambda: qairt is not None and all(local_file(qairt / name) for name in (
          'include/QNN/QnnInterface.h','lib/aarch64-android/libQnnHtp.so','lib/aarch64-android/libQnnHtpPrepare.so',
          'lib/aarch64-android/libQnnSystem.so','lib/aarch64-android/libQnnHtpV81Stub.so',
          'lib/aarch64-android/libQnnHtpV81CalculatorStub.so','lib/hexagon-v81/unsigned/libQnnHtpV81Skel.so',
          'lib/hexagon-v81/unsigned/libQnnHtpV81.so','lib/hexagon-v81/unsigned/libQnnSystem.so')))
    check('cooperativeVulkanHeadersAndShaderTool', lambda: vulkan is not None
          and re.search(r'(?m)^#define VK_KHR_cooperative_matrix 1$',
                        (vulkan / 'vulkan/vulkan_core.h').read_text(encoding='ascii')) is not None
          and local_file(supplied('ASTERION_GLSLANG') or supplied('GLSLC') or default_shader)
          and env.get('ASTERION_COOPERATIVE_SHADERS','1') == '1')
    check('privateCellularAssetValid', lambda: endpoint is not None and read_cellular_asset(endpoint))
    # Only owner-local -list, never key export/signing or a certificate dump. Match
    # the original installed signing identity pinned by the existing verifier.
    def signer():
        if not local_file(key) or not local_file(keytool):
            return False
        # Do not forward unrelated credentials or Java agent/options into the
        # process handling a private keystore. Keep the known incumbent config.
        local_env = {'systemroot','windir','temp','tmp','path','home','userprofile'}
        key_env = {k:v for k,v in env.items() if k.lower() in local_env}
        key_env['CONTROL_KEYTOOL_LOCAL_PASSWORD'] = 'android'
        output = key_probe([keytool,'-J-Duser.language=en','-J-Duser.country=US','-list','-v',
                           '-keystore',key,'-alias','androiddebugkey','-storepass:env','CONTROL_KEYTOOL_LOCAL_PASSWORD'],key_env)
        return original_key_entry(output)
    check('originalOwnerSignerKeyEntryMatches', signer)
    if builds_dir is not None:
        check('buildDestinationHasAtLeast1GiBEmergencyReserve',
              lambda: builds_dir.is_dir() and shutil.disk_usage(builds_dir).free >= 1024**3)
    return {'schema':'asterion.control.owner-release-preflight/1','requestedCommit':revision,
            'checks':checks,'missingOrInvalid':[name for name, available in checks.items() if not available],
            'sdkLicenseAcceptancePerformed':False,'sdkLicenseEligibilityVerified':False,
            'qairtExpectedRelease':QAIRT,'cargoDependenciesResolved':False,'gradleBuildRan':False,
            'releaseAuthorizedByThisCheck':False,'apkAssembled':False,'signed':False,'installed':False}


def main():
    import json
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--revision',required=True,help='Exact approved Git commit (40 lowercase hex digits)')
    parser.add_argument('--builds-dir',type=Path,help='Existing private local destination; optional 1 GiB emergency reserve check')
    args = parser.parse_args()
    try:
        report = inspect(ROOT,args.revision,os.environ,builds_dir=args.builds_dir)
    except ValueError:
        parser.error('Pass a valid approved revision and private build directory')
    print(json.dumps(report,indent=2,sort_keys=True))
    return 2 if report['missingOrInvalid'] else 0


if __name__ == '__main__':
    raise SystemExit(main())
