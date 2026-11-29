#include "native_transcription.h"
#include "whisper.h"
#include <algorithm>
#include <cmath>
#include <memory>

bool transcribe_pcm(const std::string &model, const std::vector<float> &pcm,
                    const std::string &language, int threads,
                    const std::function<bool()> &cancel, std::string &text, std::string &error){
    auto fail=[&](const char *reason){error=reason;return false;};
    if(pcm.size()<1600||pcm.size()>60*16000||threads<1||threads>8||
        std::any_of(pcm.begin(),pcm.end(),[](float sample){return !std::isfinite(sample)||std::abs(sample)>1.f;}))
        return fail("invalid_transcription_pcm");
    if(!language.empty()&&whisper_lang_id(language.c_str())<0)
        return fail("unsupported_transcription_language");
    if(cancel())return fail("transcription_cancelled");
    auto model_params=whisper_context_default_params();
    model_params.use_gpu=false;
    using Context=std::unique_ptr<whisper_context,decltype(&whisper_free)>;
    Context context(whisper_init_from_file_with_params(model.c_str(),model_params),whisper_free);
    if(!context||!whisper_is_multilingual(context.get()))return fail("multilingual_speech_model_required");
    if(cancel())return fail("transcription_cancelled");
    auto params=whisper_full_default_params(WHISPER_SAMPLING_GREEDY);
    params.n_threads=threads;
    params.language=language.empty()?"auto":language.c_str();
    params.translate=false;params.no_context=true;
    params.print_progress=false;params.print_realtime=false;
    params.print_timestamps=false;params.print_special=false;
    params.abort_callback=[](void *data){return (*static_cast<const std::function<bool()>*>(data))();};
    params.abort_callback_user_data=const_cast<std::function<bool()>*>(&cancel);
    if(whisper_full(context.get(),params,pcm.data(),static_cast<int>(pcm.size()))!=0||cancel())
        return fail("native_transcription_failed");
    text.clear();
    for(int i=0;i<whisper_full_n_segments(context.get());i++){
        const char *segment=whisper_full_get_segment_text(context.get(),i);
        if(segment)text+=segment;
        if(text.size()>262144)return fail("transcription_output_budget");
    }
    return !text.empty()||fail("empty_transcription");
}
