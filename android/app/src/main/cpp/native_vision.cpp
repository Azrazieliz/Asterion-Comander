#include "native_vision.h"
#include "llama.h"
#include "ggml-backend.h"
#include "mtmd.h"
#include "mtmd-helper.h"
#include <algorithm>
#include <cmath>
#include <memory>

namespace {
template<class T,void(*Free)(T*)> using owned=std::unique_ptr<T,decltype(Free)>;
bool cancelled(void *data){return (*static_cast<const VisionCancel*>(data))();}
}
static bool run_native_media(const std::string &model_path,const std::string &projector_path,
                       const std::vector<VisionFrame>& frames,const std::vector<float>* audio,
                       const std::string &question,bool transcribe,int context_tokens,int output_tokens,int threads,
                       const VisionCancel &cancel,const VisionStart &start,const VisionPiece &piece,
                       VisionResult &out,std::string &error) {
    auto fail=[&](const char *why){error=why;return false;};
    out=VisionResult{};
    if((audio?(!frames.empty()||audio->size()<1600||audio->size()>60*16000):frames.empty()||frames.size()>4)||
        (!transcribe&&question.empty())||question.size()>8192||
        context_tokens<512||context_tokens>4096||output_tokens<1||output_tokens>1024||
        output_tokens+128>context_tokens||threads<1||threads>8)
        return fail("vision_input_invalid");
    for(const auto &frame:frames){
        if(!frame.rgb||frame.width<1||frame.height<1||frame.width>1024||frame.height>1024||
            frame.size!=static_cast<size_t>(frame.width)*frame.height*3)
            return fail("vision_input_invalid");
    }
    if(audio&&std::any_of(audio->begin(),audio->end(),[](float x){return !std::isfinite(x)||x<-1.f||x>1.f;}))
        return fail("audio_pcm_invalid");
    if(cancel())return fail("vision_cancelled");
    // All allocations are local to this invocation; no simultaneous 7B text model.
    auto mp=llama_model_default_params();
    ggml_backend_dev_t cpu_only[]={nullptr};
    mp.devices=cpu_only;mp.n_gpu_layers=0;mp.load_mode=LLAMA_LOAD_MODE_MMAP;mp.use_extra_bufts=false;
    mp.progress_callback=[](float,void *data){return !cancelled(data);};
    mp.progress_callback_user_data=const_cast<VisionCancel*>(&cancel);
    owned<llama_model,llama_model_free> model(llama_model_load_from_file(model_path.c_str(),mp),llama_model_free);
    if(!model||cancel())return fail("vision_model_load_failed");
    auto vp=mtmd_context_params_default();
    vp.use_gpu=false;vp.device=nullptr;vp.print_timings=false;vp.warmup=false;vp.n_threads=threads;
    vp.progress_callback=[](float,void *data){return !cancelled(data);};
    vp.progress_callback_user_data=const_cast<VisionCancel*>(&cancel);
    owned<mtmd_context,mtmd_free> visual(mtmd_init_from_file(projector_path.c_str(),model.get(),vp),mtmd_free);
    if(!visual||cancel())return fail("media_projector_load_failed");
    if(audio&&(!mtmd_support_audio(visual.get())||mtmd_get_audio_sample_rate(visual.get())!=16000))
        return fail("audio_model_pcm_format_mismatch");
    if(!audio&&!mtmd_support_vision(visual.get()))return fail("vision_projector_load_failed");
    const char *marker=mtmd_get_marker(visual.get());
    const char *tmpl=llama_model_chat_template(model.get(),nullptr);
    if(!marker||!*marker||!tmpl||question.find(marker)!=std::string::npos)
        return fail("vision_template_invalid");
    const llama_vocab *vocab=llama_model_get_vocab(model.get());
    std::vector<owned<mtmd_bitmap,mtmd_bitmap_free>> owners;
    std::vector<const mtmd_bitmap*> bitmaps;
    std::string user;
    if(audio){
        owners.emplace_back(mtmd_bitmap_init_from_audio(audio->size(),audio->data()),mtmd_bitmap_free);
        if(!owners.back())return fail("audio_bitmap_failed");
        bitmaps.push_back(owners.back().get());
        user=std::string(marker)+"\n";
    }
    for(const auto &frame:frames){
        if(cancel())return fail("vision_cancelled");
        owners.emplace_back(mtmd_bitmap_init(frame.width,frame.height,frame.rgb),mtmd_bitmap_free);
        if(!owners.back())return fail("vision_bitmap_failed");
        bitmaps.push_back(owners.back().get());
        if(frames.size()>1)user+="Input "+std::to_string(bitmaps.size())+"\n";
        user+=std::string(marker)+"\n";
    }
    user+=question;
    const char *system=audio?"Use the supplied audio to answer. Mark uncertain or unclear speech and do not invent words or events.":
        "Answer using the actual supplied images in order. Distinguish what is visible from uncertainty. Do not invent actions or claim independent verification.";
    std::string prompt;
    if(transcribe){
        // Voxtral Instruct expects an audio-only turn followed by its transcription token.
        // mtmd expands the marker into BEGIN_AUDIO and the acoustic embeddings.
        llama_token control;
        if(!audio||llama_tokenize(vocab,"[TRANSCRIBE]",12,&control,1,false,true)!=1||
            !llama_vocab_is_control(vocab,control))
            return fail("audio_transcription_protocol_unavailable");
        if(!question.empty()&&(question.size()<2||question.size()>3||
            !std::all_of(question.begin(),question.end(),[](char ch){return ch>='a'&&ch<='z';})))
            return fail("audio_transcription_language_invalid");
        prompt=std::string("[INST]")+marker+"[/INST]";
        if(!question.empty())prompt+="lang:"+question;
        prompt+="[TRANSCRIBE]";
    }else{
        llama_chat_message messages[]={{"system",system},{"user",user.c_str()}};
        std::vector<char> rendered(user.size()*3+4096);
        int size=llama_chat_apply_template(tmpl,messages,2,true,rendered.data(),rendered.size());
        if(size<1||static_cast<size_t>(size)>=rendered.size())return fail("vision_template_render_failed");
        prompt.assign(rendered.data(),size);
    }
    mtmd_input_text input{prompt.c_str(),prompt.size(),true,true};
    owned<mtmd_input_chunks,mtmd_input_chunks_free> chunks(mtmd_input_chunks_init(),mtmd_input_chunks_free);
    if(!chunks||mtmd_tokenize(visual.get(),chunks.get(),&input,bitmaps.data(),bitmaps.size())!=0)
        return fail("vision_tokenization_failed");
    size_t tokens=mtmd_helper_get_n_tokens(chunks.get());
    llama_pos positions=mtmd_helper_get_n_pos(chunks.get());
    if(tokens==0||positions<=0||tokens+output_tokens+32>static_cast<size_t>(context_tokens)||
        static_cast<int64_t>(positions)+output_tokens+32>context_tokens)
        return fail("vision_context_budget_exceeded");
    out.prompt_tokens=static_cast<int>(tokens);
    if(cancel()||!start(out.prompt_tokens))return fail("vision_cancelled");
    auto cp=llama_context_default_params();
    cp.n_ctx=context_tokens;cp.n_batch=128;cp.n_ubatch=64;cp.n_threads=threads;cp.n_threads_batch=threads;
    cp.offload_kqv=false;cp.op_offload=false;
    cp.abort_callback=cancelled;cp.abort_callback_data=const_cast<VisionCancel*>(&cancel);
    owned<llama_context,llama_free> ctx(llama_init_from_model(model.get(),cp),llama_free);
    if(!ctx)return fail("vision_context_failed");
    llama_pos pos=0;
    // Evaluates actual image embeddings through the model; no OCR or text surrogate.
    if(mtmd_helper_eval_chunks(visual.get(),ctx.get(),chunks.get(),0,0,64,true,&pos)!=0||cancel())
        return fail("vision_prefill_failed");
    owned<llama_sampler,llama_sampler_free> sampler(llama_sampler_chain_init(llama_sampler_chain_default_params()),llama_sampler_free);
    if(!sampler)return fail("vision_sampler_failed");
    llama_sampler_chain_add(sampler.get(),llama_sampler_init_greedy());
    owned<llama_batch_ext,llama_batch_ext_free> batch(llama_batch_ext_init(ctx.get()),llama_batch_ext_free);
    if(!batch)return fail("vision_batch_failed");
    for(int i=0;i<output_tokens;i++){
        if(cancel())return fail("vision_cancelled");
        llama_token token=llama_sampler_sample(sampler.get(),ctx.get(),-1);
        if(llama_vocab_is_eog(vocab,token)){out.end_of_generation=true;break;}
        std::vector<char> bytes(1024);
        int n=llama_token_to_piece(vocab,token,bytes.data(),bytes.size(),0,true);
        if(n<0){if(n< -65536)return fail("vision_piece_too_large");bytes.resize(-n);n=llama_token_to_piece(vocab,token,bytes.data(),bytes.size(),0,true);}
        if(n<0||n>65536||out.text.size()+n>262144)return fail("vision_output_budget");
        out.text.append(bytes.data(),n);out.generated_tokens++;
        if(!piece(bytes.data(),n))return fail("vision_stream_failed");
        if(i+1==output_tokens)break;
        llama_batch_ext_clear(batch.get());
        int at=llama_batch_ext_add_token(batch.get(),0,token);
        llama_batch_ext_set_pos(batch.get(),at,&pos);++pos;
        llama_batch_ext_set_output_logits(batch.get(),0,true);
        if(llama_process(ctx.get(),LLAMA_PROCESS_TYPE_DECODE,batch.get())!=0)return fail("vision_decode_failed");
    }
    return !out.text.empty()||fail("vision_empty_output");
}
bool run_native_vision(const std::string &model_path,const std::string &projector_path,
                       const std::vector<VisionFrame>& frames,const std::string &question,
                       int context_tokens,int output_tokens,int threads,const VisionCancel &cancel,
                       const VisionStart &start,const VisionPiece &piece,VisionResult &out,std::string &error){
    return run_native_media(model_path,projector_path,frames,nullptr,question,false,context_tokens,output_tokens,
                            threads,cancel,start,piece,out,error);
}
bool run_native_audio(const std::string &model_path,const std::string &projector_path,
                      const std::vector<float>& samples,const std::string &question,bool transcribe,
                      int context_tokens,int output_tokens,int threads,const VisionCancel &cancel,
                      const VisionStart &start,const VisionPiece &piece,VisionResult &out,std::string &error){
    return run_native_media(model_path,projector_path,{},&samples,question,transcribe,context_tokens,output_tokens,
                            threads,cancel,start,piece,out,error);
}
