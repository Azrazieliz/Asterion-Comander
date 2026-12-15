"""Check that native Control cannot submit or import into its retired runtime."""
from pathlib import Path
import unittest

SOURCES = Path(__file__).resolve().parents[1] / 'android/app/src/main/java/com/asterion/control'


class NativeOnlyRuntimeTest(unittest.TestCase):
    def test_retired_llama_library_is_never_loaded(self):
        source = (SOURCES / 'OnDeviceLlm.java').read_text(encoding='utf-8')
        self.assertNotIn('System.loadLibrary("asterion_llm")', source)
        self.assertIn('private static final boolean LIBRARY_LOADED=false;', source)

    def test_legacy_job_refuses_before_prompt_or_storage(self):
        source = (SOURCES / 'OnDeviceAiJobs.java').read_text(encoding='utf-8')
        body = source.split('static JSONObject submit(Context ctx,JSONObject request)throws Exception{', 1)[1]
        self.assertEqual(body.strip().splitlines()[0].strip(), 'OnDeviceLlm.requireLegacyRuntime();')

    def test_legacy_import_and_generation_refuse_before_fetching_inputs(self):
        source = (SOURCES / 'OnDeviceLlm.java').read_text(encoding='utf-8')
        for signature in ('int tierIndex,InferenceGate.Request request,java.util.function.LongConsumer progress)throws Exception{',
                          'AssistantResearchSelection research,String responseLocale) throws Exception {'):
            with self.subTest(signature=signature):
                body = source.split(signature, 1)[1]
                self.assertEqual(body.strip().splitlines()[0].strip(), 'requireLegacyRuntime();')
        self.assertIn('throw new IllegalStateException("legacy_external_model_disabled")', source)
