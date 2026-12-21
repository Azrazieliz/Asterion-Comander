"""Owner-identity diagnostics; no owner credentials, Android or runtime SDK access."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'scripts'))
import preflight_control_owner_release as preflight

REVISION = '8'*40


def verbose_cert(digest, *, kind='PrivateKeyEntry', other=None):
    def fingerprint(value):
        return ':'.join(value[i:i+2].upper() for i in range(0,len(value),2))
    output = f'Entry type: {kind}\nCertificate chain length: 1\nCertificate[1]:\n\tSHA256: {fingerprint(digest)}\n'
    return output if other is None else output + f'Certificate[2]:\n\tSHA256: {fingerprint(other)}\n'


class ControlOwnerPreflightTest(unittest.TestCase):
    def test_require_the_current_pinned_leaf_and_private_key_entry(self):
        original = preflight._OWNER_CERT
        self.assertTrue(preflight.original_key_entry(verbose_cert(original)))
        self.assertFalse(preflight.original_key_entry(verbose_cert(original,kind='trustedCertEntry')))
        self.assertFalse(preflight.original_key_entry(verbose_cert('e'*64,other=original)))
        self.assertFalse(preflight.original_key_entry(verbose_cert(original).replace('Certificate[1]','Certificate[2]')))
        self.assertFalse(preflight.original_key_entry(verbose_cert(original).replace('SHA256','SHA1')))

    def test_real_keytool_refuses_any_original_signer_claim_from_other_key(self):
        keytool = shutil.which('keytool')
        if not keytool:
            self.skipTest('JDK keytool unavailable')
        with tempfile.TemporaryDirectory() as temp:
            key=Path(temp)/'unrelated-test-key.p12'
            subprocess.run([keytool,'-genkeypair','-alias','androiddebugkey','-keyalg','EC','-groupname','secp256r1',
                            '-dname','CN=Inert Test Fixture','-validity','1','-storepass','android','-keystore',str(key)],
                           check=True,capture_output=True,timeout=15)
            result = preflight.run_local([keytool,'-J-Duser.language=en','-J-Duser.country=US',
                                          '-list','-v','-keystore',key,'-alias','androiddebugkey','-storepass','android'])
            self.assertIn('Entry type: PrivateKeyEntry',result)
            self.assertIn('Certificate[1]:',result)
            self.assertFalse(preflight.original_key_entry(result))

    def run_with_fake_toolchain(self, base, *, sdk_package=preflight.SDK_PACKAGE,
                                javac='javac 25.0.5.1', acknowledged='1', gradle_version=preflight.MINIMUM_GRADLE,
                                missing_gradle_file=None, version_env=None):
        env = {name:str(base/dir_name) for name,dir_name in {
            'JAVA_HOME':'jdk','GRADLE_HOME':'gradle','ANDROID_HOME':'sdk','ANDROID_NDK_HOME':'ndk',
            'QNN_SDK_ROOT':'qairt','ASTERION_CONTROL_PRIVATE_CELLULAR_ASSET':'private-endpoint',
            'ASTERION_OWNER_KEYSTORE_PATH':'private-keystore',}.items()}
        env.update(SECRET_NEVER_EMIT='fixture-only secret', JAVA_TOOL_OPTIONS='-javaagent:must-not-forward',
                   ASTERION_QAIRT_LOCAL_LICENSE_ACK=acknowledged,PATH='')
        env.update(version_env or {})
        def write(p, data='fixture'):
            path=base/p; path.parent.mkdir(parents=True,exist_ok=True);path.write_text(data)
        for p in ('bin/javac.exe','bin/java.exe','bin/jar.exe','bin/keytool.exe'):write('jdk/'+p)
        for name in ('bin/gradle.bat', f'lib/gradle-launcher-{gradle_version}.jar',
                     f'lib/gradle-gradle-cli-main-{gradle_version}.jar',
                     f'lib/agents/gradle-instrumentation-agent-{gradle_version}.jar'):
            if name != missing_gradle_file:
                write('gradle/'+name)
        platform='sdk/platforms/android-37.2';write(platform+'/android.jar');write(platform+'/source.properties')
        write(platform+'/package.xml', f'<repository><localPackage path="{sdk_package}"/></repository>')
        tools=f'sdk/build-tools/{preflight.BUILD_TOOLS}'
        write(tools+'/package.xml',f'<repository><localPackage path="build-tools;{preflight.BUILD_TOOLS}"/></repository>')
        for p in ('aapt.exe','aapt2.exe','zipalign.exe','apksigner.bat'):write(tools+'/'+p)
        ndk='ndk/toolchains/llvm/prebuilt/windows-x86_64'
        for p in ('aarch64-linux-android29-clang.cmd','aarch64-linux-android29-clang++.cmd',
                  'llvm-ar.exe','llvm-strip.exe','llvm-readelf.exe'):write(ndk+'/bin/'+p)
        write(ndk+'/sysroot/usr/include/vulkan/vulkan_core.h','#define VK_KHR_cooperative_matrix 1\n')
        write('ndk/shader-tools/windows-x86_64/glslc.exe')
        for p in ('include/QNN/QnnInterface.h','lib/aarch64-android/libQnnHtp.so','lib/aarch64-android/libQnnHtpPrepare.so',
                  'lib/aarch64-android/libQnnSystem.so','lib/aarch64-android/libQnnHtpV81Stub.so',
                  'lib/aarch64-android/libQnnHtpV81CalculatorStub.so','lib/hexagon-v81/unsigned/libQnnHtpV81Skel.so',
                  'lib/hexagon-v81/unsigned/libQnnHtpV81.so','lib/hexagon-v81/unsigned/libQnnSystem.so'):write('qairt/'+p)
        write('rustlib/libstd-123.rlib');write('private-keystore');write('private-endpoint')
        def fake_run(cmd, command_env=None):
            tool=str(cmd[0]);tail=cmd[-1]
            if tool=='git':return REVISION+'\n' if tail=='HEAD' else ''
            if tool.endswith('javac.exe'):return javac+'\n'
            if tool=='rustc':
                self.assertEqual(command_env['RUSTUP_AUTO_INSTALL'],'0')
                self.assertEqual(command_env['CARGO_NET_OFFLINE'],'true')
                return str(base/'rustlib')+'\n'
            self.fail(f'unexpected executable {tool}')
        def key_probe(cmd, command_env):
            self.assertIn('-list',cmd);self.assertNotIn('-exportcert',cmd)
            self.assertNotIn('SECRET_NEVER_EMIT',command_env);self.assertNotIn('JAVA_TOOL_OPTIONS',command_env)
            self.assertNotIn('android',cmd);self.assertIn('-storepass:env',cmd)
            return verbose_cert(preflight._OWNER_CERT)
        with patch.object(preflight.shutil,'which',side_effect=lambda name,path:name), \
             patch.object(preflight,'read_cellular_asset',return_value=b'fixture endpoint, never emitted'):
            return preflight.inspect(ROOT,REVISION,env,run=fake_run,key_probe=key_probe,windows=True)

    def test_installed_shapes_pass_without_licensing_or_release_claim(self):
        with tempfile.TemporaryDirectory() as temp:
            report=self.run_with_fake_toolchain(Path(temp))
            self.assertEqual(report['missingOrInvalid'],[])
            self.assertIn('originalOwnerSignerKeyEntryMatches',report['checks'])
            self.assertNotIn(temp,json.dumps(report));self.assertNotIn('secret',json.dumps(report))
            for k in ('sdkLicenseAcceptancePerformed','sdkLicenseEligibilityVerified','releaseAuthorizedByThisCheck',
                      'gradleBuildRan','apkAssembled','signed','installed'):
                self.assertFalse(report[k])

    def test_name_of_unlicensed_stub_directory_does_not_make_an_installed_sdk(self):
        with tempfile.TemporaryDirectory() as temp:
            r=self.run_with_fake_toolchain(Path(temp),sdk_package='platforms;android-37.0',
                javac='javac 17.0.19',acknowledged='true',gradle_version='9.3.1')
        self.assertEqual(set(r['missingOrInvalid']),{'installedSdkPlatform37_2','jdk25CompilerAndTools',
                         'licensedQairtOwnerAcknowledgementPresent','installedGradle9_6_0Layout'})

    def test_partial_gradle_extraction_does_not_pass_layout(self):
        for name in ('lib/gradle-gradle-cli-main-9.6.0.jar',
                     'lib/agents/gradle-instrumentation-agent-9.6.0.jar'):
            with self.subTest(name=name), tempfile.TemporaryDirectory() as temp:
                report = self.run_with_fake_toolchain(Path(temp), missing_gradle_file=name)
                self.assertEqual(report['missingOrInvalid'], ['installedGradle9_6_0Layout'])

    def test_requested_upgrade_must_exceed_the_observed_installation(self):
        for candidate,installed,passed in (('945','944',True), ('944','944',False),
                                            ('943','944',False), ('945',None,False),
                                            ('945','944\n',False), (None,'944',False)):
            with self.subTest(candidate=candidate,installed=installed), tempfile.TemporaryDirectory() as temp:
                versions = {'ASTERION_CONTROL_RELEASE_VERSION_CODE':candidate,
                            'ASTERION_CONTROL_INCUMBENT_VERSION_CODE':installed}
                report = self.run_with_fake_toolchain(Path(temp), version_env={
                    k:v for k,v in versions.items() if v is not None})
                name='candidateVersionNewerThanPairedInstall'
                self.assertEqual(report['checks'][name],passed)
                self.assertEqual(report['missingOrInvalid'], [] if passed else [name])
                self.assertFalse(report['releaseAuthorizedByThisCheck'])

    def test_absence_returns_all_named_blockers_and_never_opens_signer(self):
        def no_key(*args): self.fail('No key configured, should not invoke keytool')
        r=preflight.inspect(ROOT,REVISION,{},run=lambda *args: 'wrong revision',key_probe=no_key)
        self.assertNotIn('androidSourceContract37_2Agp9_4',r['missingOrInvalid'])
        self.assertFalse(r['checks']['originalOwnerSignerKeyEntryMatches'])
        self.assertFalse(r['checks']['expectedCleanSource'])


if __name__ == '__main__':
    unittest.main()
