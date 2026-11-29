#include <jni.h>
#include <algorithm>
#include <atomic>
#include <cstdint>
#include <mutex>
#include <string>
#include <vector>
#include <cstring>
#include <sstream>
#include <chrono>
#include <cmath>
#include <memory>
#include "ggml-alloc.h"
#include "llama.h"
#include "context_pack.h"
#include "ggml-backend.h"
#ifdef ASTERION_VISION
#include "native_vision.h"
#endif
#ifdef ASTERION_TRANSCRIPTION
#include "native_transcription.h"
#endif

static std::mutex guard;
static llama_model *model=nullptr;
static bool initialized=false;
static std::atomic<bool> model_loaded{false};
static std::atomic<bool> cancel_generation{false};
extern "C" JNIEXPORT void JNICALL Java_com_asterion_control_OnDeviceLlm_nativeCancel(JNIEnv *,jclass){cancel_generation.store(true);}
extern "C" JNIEXPORT void JNICALL Java_com_asterion_control_OnDeviceLlm_nativeResetCancel(JNIEnv *,jclass){cancel_generation.store(false);}
extern "C" JNIEXPORT jboolean JNICALL Java_com_asterion_control_OnDeviceLlm_nativeTranscriptionAvailable(JNIEnv *,jclass){
#ifdef ASTERION_TRANSCRIPTION
    return JNI_TRUE;
#else
    return JNI_FALSE;
#endif
}
static llama_adapter_lora *active_adapter=nullptr;
static int context_threads=4;
static int kv_bits=16;
static int prefill_batch=512,prefill_microbatch=256;
static std::string loaded_backend="unloaded";
static int requested_layers=0;
static void init_runtime(){
    if(!initialized){llama_backend_init();initialized=true;}
}
extern "C" JNIEXPORT jbyteArray JNICALL Java_com_asterion_control_OnDeviceLlm_nativeTranscribeSpeech(
    JNIEnv *env,jclass,jstring jmodel,jfloatArray jpcm,jstring jlanguage,jint threads){
#ifdef ASTERION_TRANSCRIPTION
    if(!jmodel||!jpcm||!jlanguage)return nullptr;
    jsize count=env->GetArrayLength(jpcm);
    if(count<1600||count>60*16000)return nullptr;
    try{
        std::lock_guard<std::mutex> lock(guard);
        if(model||cancel_generation.load())return nullptr;
        init_runtime();
        const char *file=env->GetStringUTFChars(jmodel,nullptr);
        if(!file)return nullptr;
        std::string path(file);env->ReleaseStringUTFChars(jmodel,file);
        const char *hint=env->GetStringUTFChars(jlanguage,nullptr);
        if(!hint)return nullptr;
        std::string language(hint);env->ReleaseStringUTFChars(jlanguage,hint);
        std::vector<float> pcm(count);
        env->GetFloatArrayRegion(jpcm,0,count,pcm.data());
        if(env->ExceptionCheck())return nullptr;
        std::string answer,error;
        if(!transcribe_pcm(path,pcm,language,threads,[](){return cancel_generation.load();},answer,error))
            return nullptr;
        jbyteArray out=env->NewByteArray(static_cast<jsize>(answer.size()));
        if(out)env->SetByteArrayRegion(out,0,static_cast<jsize>(answer.size()),reinterpret_cast<const jbyte*>(answer.data()));
        return out;
    }catch(...){return nullptr;}
#else
    return nullptr;
#endif
}
static bool is_gpu(ggml_backend_dev_t d){
    if(!d)return false;
    auto type=ggml_backend_dev_type(d);
    return type==GGML_BACKEND_DEVICE_TYPE_GPU||type==GGML_BACKEND_DEVICE_TYPE_IGPU;
}
static bool is_vulkan(ggml_backend_dev_t d){
    if(!is_gpu(d))return false;
    auto reg=ggml_backend_dev_backend_reg(d);
    return reg&&std::strcmp(ggml_backend_reg_name(reg),"Vulkan")==0;
}
static ggml_backend_dev_t find_offload_device(const char *requested){
    if(!requested||!*requested)return nullptr;
    if(std::strcmp(requested,"Vulkan")==0){
        for(size_t i=0;i<ggml_backend_dev_count();++i){
            auto d=ggml_backend_dev_get(i);
            if(is_vulkan(d))return d;
        }
        return nullptr;
    }
    auto d=ggml_backend_dev_by_name(requested);
    return is_gpu(d)?d:nullptr;
}
static std::string safe_field(const char *value){
    std::string out;
    if(value)for(unsigned char c:std::string(value)){
        if(c>=32&&c<=126&&c!='|'&&c!='\n')out+=static_cast<char>(c);
        if(out.size()>=160)break;
    }
    return out;
}
// Runtime registration and memory budget are observations, not proof that
// a particular inference graph actually ran on the GPU.
extern "C" JNIEXPORT jstring JNICALL Java_com_asterion_control_OnDeviceLlm_nativeBackendReport(JNIEnv *env,jclass){
    std::unique_lock<std::mutex> lock(guard,std::try_to_lock);
    if(!lock.owns_lock())return nullptr;
    init_runtime();
    std::ostringstream report;
    report<<"loaded|"<<loaded_backend<<"|"<<requested_layers<<"\n";
    for(size_t i=0;i<ggml_backend_dev_count()&&i<32;++i){
        auto d=ggml_backend_dev_get(i);
        if(!d)continue;
        auto reg=ggml_backend_dev_backend_reg(d);
        size_t free=0,total=0;
        ggml_backend_dev_memory(d,&free,&total);
        report<<"device|"<<safe_field(reg?ggml_backend_reg_name(reg):"")<<"|"
            <<safe_field(ggml_backend_dev_name(d))<<"|"<<safe_field(ggml_backend_dev_description(d))
            <<"|"<<static_cast<int>(ggml_backend_dev_type(d))<<"|"<<free<<"|"<<total<<"\n";
    }
    return env->NewStringUTF(report.str().c_str());
}

// The probe dispatches an actual matrix multiplication to the registered
// Vulkan backend and reads the result back. It does not certify LLM speed.
extern "C" JNIEXPORT jstring JNICALL Java_com_asterion_control_OnDeviceLlm_nativeVulkanProbe(JNIEnv *env,jclass){
    std::lock_guard<std::mutex> lock(guard);
    try{
        init_runtime();
        auto device=find_offload_device("Vulkan");
        if(!device)return env->NewStringUTF("unavailable|no_registered_vulkan_gpu");
        auto backend=std::unique_ptr<ggml_backend,decltype(&ggml_backend_free)>(
            ggml_backend_dev_init(device,nullptr),ggml_backend_free);
        if(!backend)return env->NewStringUTF("failed|vulkan_initialization");
        ggml_init_params params{};
        params.mem_size=ggml_tensor_overhead()*8+ggml_graph_overhead()+65536;
        params.no_alloc=true;
        auto context=std::unique_ptr<ggml_context,decltype(&ggml_free)>(ggml_init(params),ggml_free);
        if(!context)return env->NewStringUTF("failed|graph_allocation");
        constexpr int N=64;
        auto a=ggml_new_tensor_2d(context.get(),GGML_TYPE_F32,N,N);
        auto b=ggml_new_tensor_2d(context.get(),GGML_TYPE_F32,N,N);
        auto c=ggml_mul_mat(context.get(),a,b);
        if(!ggml_backend_dev_supports_op(device,c))
            return env->NewStringUTF("failed|vulkan_matmul_unsupported");
        auto graph=ggml_new_graph(context.get());
        ggml_build_forward_expand(graph,c);
        auto buffer=std::unique_ptr<ggml_backend_buffer,decltype(&ggml_backend_buffer_free)>(
            ggml_backend_alloc_ctx_tensors(context.get(),backend.get()),ggml_backend_buffer_free);
        if(!buffer)return env->NewStringUTF("failed|vulkan_buffer_allocation");
        std::vector<float> left(N*N,0),right(N*N),output(N*N);
        for(int i=0;i<N;++i)left[i*N+i]=2;
        for(int i=0;i<N*N;++i)right[i]=static_cast<float>(i%17-8);
        ggml_backend_tensor_set(a,left.data(),0,left.size()*sizeof(float));
        ggml_backend_tensor_set(b,right.data(),0,right.size()*sizeof(float));
        auto start=std::chrono::steady_clock::now();
        if(ggml_backend_graph_compute(backend.get(),graph)!=GGML_STATUS_SUCCESS)
            return env->NewStringUTF("failed|vulkan_graph_compute");
        ggml_backend_tensor_get(c,output.data(),0,output.size()*sizeof(float));
        auto elapsed=std::chrono::duration_cast<std::chrono::microseconds>(
            std::chrono::steady_clock::now()-start).count();
        float max_error=0;
        for(size_t i=0;i<output.size();++i){
            if(!std::isfinite(output[i]))return env->NewStringUTF("failed|nonfinite_vulkan_result");
            max_error=std::max(max_error,std::abs(output[i]-2*right[i]));
        }
        if(max_error>0.0001f)return env->NewStringUTF("failed|vulkan_result_mismatch");
        std::ostringstream result;
        result<<"passed|"<<safe_field(ggml_backend_dev_name(device))<<"|"
            <<safe_field(ggml_backend_dev_description(device))<<"|"<<elapsed<<"|"<<max_error;
        return env->NewStringUTF(result.str().c_str());
    }catch(...){return env->NewStringUTF("failed|vulkan_backend_exception");}
}
static bool load_profile(const char *path,const char *adapter,const char *backend,int layers,bool mapped_no_repack){
    std::lock_guard<std::mutex> lock(guard);
    init_runtime();
    llama_model_params params=llama_model_default_params();
    params.n_gpu_layers=layers;
    if(mapped_no_repack){
        params.load_mode=LLAMA_LOAD_MODE_MMAP;
        params.use_extra_bufts=false;
    }
    params.progress_callback=[](float,void *){return !cancel_generation.load();};
    ggml_backend_dev_t devices[2]={nullptr,nullptr};
    params.devices=devices; // Explicit empty list for CPU-only mode.
    if(layers>0){
        if(!backend||!*backend)return false;
        devices[0]=find_offload_device(backend);
        if(!devices[0])return false;
        params.devices=devices;
    }
    llama_model *loaded=llama_model_load_from_file(path,params);
    if(!loaded)return false;
    // The adapter belongs to this model and stays live for every context.
    llama_adapter_lora *loaded_adapter=nullptr;
    if(adapter&&*adapter){
        loaded_adapter=llama_adapter_lora_init(loaded,adapter);
        if(!loaded_adapter){llama_model_free(loaded);return false;}
    }
    if(active_adapter)llama_adapter_lora_free(active_adapter);
    if(model)llama_model_free(model);
    model=loaded;
    active_adapter=loaded_adapter;
    loaded_backend=layers>0?safe_field(ggml_backend_dev_name(devices[0])):"CPU";
    requested_layers=layers;
    model_loaded.store(true);
    return true;
}
extern "C" JNIEXPORT jboolean JNICALL Java_com_asterion_control_OnDeviceLlm_nativeLoad(JNIEnv *env,jclass,jstring path){
    if(!path)return JNI_FALSE;
    const char *value=env->GetStringUTFChars(path,nullptr);
    if(!value)return JNI_FALSE;
    bool ok=load_profile(value,nullptr,nullptr,0,false);
    env->ReleaseStringUTFChars(path,value);
    return ok?JNI_TRUE:JNI_FALSE;
}
extern "C" JNIEXPORT jboolean JNICALL Java_com_asterion_control_OnDeviceLlm_nativeLoadProfile(
    JNIEnv *env,jclass,jstring path,jstring adapter,jstring backend,jint layers,jboolean mapped_no_repack){
    if(!path||!adapter||!backend||layers<0||layers>256)return JNI_FALSE;
    const char *file=env->GetStringUTFChars(path,nullptr);
    const char *weights=file?env->GetStringUTFChars(adapter,nullptr):nullptr;
    const char *device=weights?env->GetStringUTFChars(backend,nullptr):nullptr;
    bool ok=device&&load_profile(file,weights,device,layers,mapped_no_repack==JNI_TRUE);
    if(device)env->ReleaseStringUTFChars(backend,device);
    if(weights)env->ReleaseStringUTFChars(adapter,weights);
    if(file)env->ReleaseStringUTFChars(path,file);
    return ok?JNI_TRUE:JNI_FALSE;
}
extern "C" JNIEXPORT void JNICALL Java_com_asterion_control_OnDeviceLlm_nativeConfigureContext(
    JNIEnv *,jclass,jint threads,jint bits,jint batch,jint microbatch){
    std::lock_guard<std::mutex> lock(guard);
    context_threads=std::clamp(static_cast<int>(threads),1,8);
    kv_bits=bits==8?8:16;
    prefill_batch=std::clamp(static_cast<int>(batch),32,512);
    prefill_microbatch=std::clamp(static_cast<int>(microbatch),32,prefill_batch);
}
extern "C" JNIEXPORT jboolean JNICALL Java_com_asterion_control_OnDeviceLlm_nativeReady(JNIEnv *,jclass){return model_loaded.load()?JNI_TRUE:JNI_FALSE;}
extern "C" JNIEXPORT void JNICALL Java_com_asterion_control_OnDeviceLlm_nativeUnload(JNIEnv *,jclass){
    std::lock_guard<std::mutex> lock(guard);
    model_loaded.store(false);
    loaded_backend="unloaded";requested_layers=0;
    if(active_adapter){llama_adapter_lora_free(active_adapter);active_adapter=nullptr;}
    if(model){llama_model_free(model);model=nullptr;}
}
static bool read_utf8(JNIEnv *env,jbyteArray data,std::string &out){
    if(!data)return false;
    jsize n=env->GetArrayLength(data);
    if(n<1||n>262144)return false;
    out.resize(n);env->GetByteArrayRegion(data,0,n,reinterpret_cast<jbyte *>(out.data()));
    return !env->ExceptionCheck();
}
static void batch_tokens(llama_batch_ext *batch,const llama_token *token,int n,llama_pos first){
    llama_batch_ext_clear(batch);
    for(int i=0;i<n;i++){int at=llama_batch_ext_add_token(batch,0,token[i]);llama_pos pos=first+i;llama_batch_ext_set_pos(batch,at,&pos);}
    llama_batch_ext_set_output_logits(batch,n-1,true);
}
extern "C" JNIEXPORT jbyteArray JNICALL Java_com_asterion_control_OnDeviceLlm_nativeGenerate(
    JNIEnv *env,jclass,jbyteArray jsystem,jobjectArray jroles,jobjectArray jcontent,
    jint limit,jint context_limit,jobject stream,jobjectArray jreferences){
    if(!jsystem||!jroles||!jcontent||!stream||!jreferences||limit<1||limit>2048||context_limit<512||context_limit>16384||limit+256>context_limit)return nullptr;
    std::lock_guard<std::mutex> lock(guard);
    if(!model||cancel_generation.load())return nullptr;
    int count=env->GetArrayLength(jroles);
    if(count<1||count>1000||count%2!=1||env->GetArrayLength(jcontent)!=count)return nullptr;
    std::string systemText;if(!read_utf8(env,jsystem,systemText))return nullptr;
    std::vector<std::string> texts(count);
    for(int i=0;i<count;i++){
        auto role=static_cast<jstring>(env->GetObjectArrayElement(jroles,i));
        if(!role)return nullptr;
        const char *raw=env->GetStringUTFChars(role,nullptr);
        if(!raw){env->DeleteLocalRef(role);return nullptr;}
        bool valid=std::string(raw)==(i%2==0?"user":"assistant");
        env->ReleaseStringUTFChars(role,raw);env->DeleteLocalRef(role);
        auto content=static_cast<jbyteArray>(env->GetObjectArrayElement(jcontent,i));
        bool readable=read_utf8(env,content,texts[i]);if(content)env->DeleteLocalRef(content);
        if(!valid||!readable)return nullptr;
    }
    const char *chatTemplate=llama_model_chat_template(model,nullptr);
    if(!chatTemplate)return nullptr;
    const llama_vocab *vocab=llama_model_get_vocab(model);
    std::string prompt;std::vector<llama_token> tokens;
    std::vector<std::string> references;
    int referenceCount=env->GetArrayLength(jreferences);
    // Java may provide four receipts plus six independently bounded source blocks.
    if(referenceCount>12)return nullptr;
    for(int i=0;i<referenceCount;i++){
        auto item=static_cast<jbyteArray>(env->GetObjectArrayElement(jreferences,i));
        std::string value;
        bool valid=item&&read_utf8(env,item,value)&&value.size()<=32768;
        if(item)env->DeleteLocalRef(item);
        if(!valid)return nullptr;
        references.push_back(std::move(value));
    }
    auto fits=[&](const std::string &system,int omitted){
        if(cancel_generation.load())return false;
        std::vector<llama_chat_message> messages={{"system",system.c_str()}};
        size_t bytes=system.size();
        for(int i=omitted;i<count;i++){
            bytes+=texts[i].size();
            messages.push_back({i%2==0?"user":"assistant",texts[i].c_str()});
        }
        if(bytes>262144)return false;
        std::vector<char> formatted(std::min<size_t>(524288,bytes*2+4096));
        int written=llama_chat_apply_template(chatTemplate,messages.data(),messages.size(),true,formatted.data(),formatted.size());
        if(written<=0||written>524287)return false;
        if(static_cast<size_t>(written)>=formatted.size()){
            formatted.resize(written+1);
            written=llama_chat_apply_template(chatTemplate,messages.data(),messages.size(),true,formatted.data(),formatted.size());
            if(written<=0||static_cast<size_t>(written)>=formatted.size())return false;
        }
        prompt.assign(formatted.data(),written);
        int n=llama_tokenize(vocab,prompt.data(),prompt.size(),nullptr,0,true,true);
        if(n>=0||n < -524288)return false;
        if(static_cast<size_t>(-n)+static_cast<size_t>(limit)+32u>static_cast<size_t>(context_limit))return false;
        tokens.resize(-n);
        return llama_tokenize(vocab,prompt.data(),prompt.size(),tokens.data(),tokens.size(),true,true)==-n;
    };
    ContextPack packed;
    // Keep current user and system intact. Admit whole reference blocks, then
    // newest complete exchanges; report every omitted block and exchange.
    if(!pack_context(systemText,references,count,fits,packed)||!fits(packed.system,packed.first_message))return nullptr;
    int omitted=packed.first_message;
    jclass cls=env->GetObjectClass(stream);
    jmethodID started=env->GetMethodID(cls,"onStart","(ZIII)V"),token=env->GetMethodID(cls,"onToken","([B)V");
    jmethodID finished=env->GetMethodID(cls,"onFinish","(ZI)V");
    jmethodID prefill=env->GetMethodID(cls,"onPrefill","(J)V");
    env->DeleteLocalRef(cls);
    if(!started||!token||!finished||!prefill||env->ExceptionCheck())return nullptr;
    size_t end=prompt.find_last_not_of(" \n\r\t");
    // Only a template-opened assistant suffix implies an initial reasoning
    // channel. A literal marker in a user's earlier message is not that suffix.
    bool thinking=end!=std::string::npos&&end>=6&&prompt.compare(end-6,7,"<think>")==0;
    env->CallVoidMethod(stream,started,static_cast<jboolean>(thinking),static_cast<jint>(tokens.size()),omitted,packed.omitted_blocks);
    if(env->ExceptionCheck())return nullptr;
    llama_context_params cp=llama_context_default_params();
    cp.n_ctx=context_limit;cp.n_batch=prefill_batch;cp.n_ubatch=prefill_microbatch;cp.n_threads=context_threads;cp.n_threads_batch=context_threads;
    if(kv_bits==8){
        cp.type_k=GGML_TYPE_Q8_0;
        cp.type_v=GGML_TYPE_Q8_0;
        cp.flash_attn_type=LLAMA_FLASH_ATTN_TYPE_ENABLED;
    }
    cp.offload_kqv=requested_layers>0;
    cp.op_offload=requested_layers>0;
    cp.abort_callback=[](void *){return cancel_generation.load();};
    llama_context *ctx=llama_init_from_model(model,cp);if(!ctx)return nullptr;
    if(active_adapter){
        float scale=1.0f;
        if(llama_set_adapters_lora(ctx,&active_adapter,1,&scale)!=0){
            llama_free(ctx);return nullptr;
        }
    }
    llama_sampler *sampler=llama_sampler_chain_init(llama_sampler_chain_default_params());
    if(!sampler){llama_free(ctx);return nullptr;}
    llama_sampler_chain_add(sampler,llama_sampler_init_greedy());
    llama_batch_ext *batch=llama_batch_ext_init(ctx);
    if(!batch){llama_sampler_free(sampler);llama_free(ctx);return nullptr;}
    bool ok=true;int pos=0;
    auto prefill_started=std::chrono::steady_clock::now();
    for(int start=0;start<static_cast<int>(tokens.size());start+=prefill_microbatch){
        if(cancel_generation.load()){ok=false;break;}
        int n=std::min(prefill_microbatch,static_cast<int>(tokens.size())-start);
        batch_tokens(batch,tokens.data()+start,n,start);
        if(llama_process(ctx,LLAMA_PROCESS_TYPE_DECODE,batch)!=0){ok=false;break;}pos+=n;
    }
    if(ok){
        llama_synchronize(ctx);
        auto micros=std::chrono::duration_cast<std::chrono::microseconds>(
            std::chrono::steady_clock::now()-prefill_started).count();
        env->CallVoidMethod(stream,prefill,static_cast<jlong>(micros));
        ok=!env->ExceptionCheck();
    }
    std::string answer;
    bool reached_eog=false;int generated=0;
    for(int i=0;ok&&i<limit;i++){
        if(cancel_generation.load()){ok=false;break;}
        llama_token next=llama_sampler_sample(sampler,ctx,-1);
        if(llama_vocab_is_eog(vocab,next)){reached_eog=true;break;}
        std::vector<char> piece(1024);
        int n=llama_token_to_piece(vocab,next,piece.data(),piece.size(),0,true);
        if(n<0){piece.resize(-n);n=llama_token_to_piece(vocab,next,piece.data(),piece.size(),0,true);}
        if(n<0||n>65536||answer.size()+n>262144){ok=false;break;}
        answer.append(piece.data(),n);generated++;
        jbyteArray bytes=env->NewByteArray(n);if(!bytes){ok=false;break;}
        env->SetByteArrayRegion(bytes,0,n,reinterpret_cast<jbyte *>(piece.data()));
        env->CallVoidMethod(stream,token,bytes);env->DeleteLocalRef(bytes);
        if(env->ExceptionCheck()){ok=false;break;}
        batch_tokens(batch,&next,1,pos++);
        if(llama_process(ctx,LLAMA_PROCESS_TYPE_DECODE,batch)!=0){ok=false;break;}
    }
    llama_batch_ext_free(batch);llama_sampler_free(sampler);llama_free(ctx);
    if(!ok)return nullptr;
    env->CallVoidMethod(stream,finished,static_cast<jboolean>(reached_eog),static_cast<jint>(generated));
    if(env->ExceptionCheck())return nullptr;
    jbyteArray bytes=env->NewByteArray(answer.size());
    if(bytes)env->SetByteArrayRegion(bytes,0,answer.size(),reinterpret_cast<const jbyte *>(answer.data()));
    return bytes;
}

extern "C" JNIEXPORT jboolean JNICALL Java_com_asterion_control_OnDeviceLlm_nativeVisionAvailable(JNIEnv *,jclass){
#ifdef ASTERION_VISION
    return JNI_TRUE;
#else
    return JNI_FALSE;
#endif
}
#ifdef ASTERION_VISION
static jbyteArray analyze_media(JNIEnv *env,jstring jmodel,jstring jprojector,
    jbyteArray jquestion,int context,int limit,int threads,jobject stream,
    const std::vector<VisionFrame>& frames,const std::vector<float>* audio,bool transcribe){
    if(!jmodel||!jprojector||!jquestion||!stream)return nullptr;
    std::lock_guard<std::mutex> lock(guard);
    if(model||cancel_generation.load())return nullptr;
    init_runtime();
    const char *m=env->GetStringUTFChars(jmodel,nullptr);
    if(!m)return nullptr;
    std::string path(m);env->ReleaseStringUTFChars(jmodel,m);
    const char *p=env->GetStringUTFChars(jprojector,nullptr);
    if(!p)return nullptr;
    std::string projection(p);env->ReleaseStringUTFChars(jprojector,p);
    std::string question;
    if(!(transcribe&&env->GetArrayLength(jquestion)==0)&&!read_utf8(env,jquestion,question))return nullptr;
    jclass cls=env->GetObjectClass(stream);
    jmethodID started=env->GetMethodID(cls,"onStart","(ZIII)V"),token=env->GetMethodID(cls,"onToken","([B)V"),
        finished=env->GetMethodID(cls,"onFinish","(ZI)V");
    env->DeleteLocalRef(cls);
    if(!started||!token||!finished||env->ExceptionCheck())return nullptr;
    VisionResult result;std::string error;
    auto stopped=[](){return cancel_generation.load();};
    auto start=[&](int tokens){
        env->CallVoidMethod(stream,started,JNI_FALSE,static_cast<jint>(tokens),0,0);
        return !env->ExceptionCheck();
    };
    auto piece=[&](const char *bytes,int n){
        jbyteArray data=env->NewByteArray(n);if(!data)return false;
        env->SetByteArrayRegion(data,0,n,reinterpret_cast<const jbyte*>(bytes));
        env->CallVoidMethod(stream,token,data);env->DeleteLocalRef(data);
        return !env->ExceptionCheck();
    };
    bool ok=audio?run_native_audio(path,projection,*audio,question,transcribe,context,limit,threads,stopped,start,piece,result,error):
        run_native_vision(path,projection,frames,question,context,limit,threads,stopped,start,piece,result,error);
    if(!ok||stopped())return nullptr;
    env->CallVoidMethod(stream,finished,static_cast<jboolean>(result.end_of_generation),static_cast<jint>(result.generated_tokens));
    if(env->ExceptionCheck())return nullptr;
    jbyteArray answer=env->NewByteArray(result.text.size());
    if(answer)env->SetByteArrayRegion(answer,0,result.text.size(),reinterpret_cast<const jbyte*>(result.text.data()));
    return answer;
}
#endif

extern "C" JNIEXPORT jbyteArray JNICALL Java_com_asterion_control_OnDeviceLlm_nativeAnalyzeImages(
    JNIEnv *env,jclass,jstring jmodel,jstring jprojector,jintArray jw,jintArray jh,jobjectArray jrgb,
    jbyteArray jquestion,jint context,jint limit,jint threads,jobject stream){
#ifdef ASTERION_VISION
    if(!jrgb||!jw||!jh)return nullptr;
    jsize count=env->GetArrayLength(jrgb);
    if(count<1||count>4||env->GetArrayLength(jw)!=count||env->GetArrayLength(jh)!=count)return nullptr;
    jint widths[4],heights[4];
    env->GetIntArrayRegion(jw,0,count,widths);
    env->GetIntArrayRegion(jh,0,count,heights);
    if(env->ExceptionCheck())return nullptr;
    try{
        std::vector<std::vector<uint8_t>> decoded(count);
        std::vector<VisionFrame> frames;
        for(jsize i=0;i<count;++i){
            int w=widths[i],h=heights[i];
            if(w<1||h<1||w>1024||h>1024||cancel_generation.load())return nullptr;
            auto array=static_cast<jbyteArray>(env->GetObjectArrayElement(jrgb,i));
            if(!array||env->ExceptionCheck())return nullptr;
            jsize size=env->GetArrayLength(array);
            if(size==w*h*3){
                decoded[i].resize(size);
                env->GetByteArrayRegion(array,0,size,reinterpret_cast<jbyte*>(decoded[i].data()));
            }
            env->DeleteLocalRef(array);
            if(size!=w*h*3||env->ExceptionCheck())return nullptr;
            frames.push_back({w,h,decoded[i].data(),decoded[i].size()});
        }
        return analyze_media(env,jmodel,jprojector,jquestion,context,limit,threads,stream,frames,nullptr,false);
    }catch(...){return nullptr;}
#else
    return nullptr;
#endif
}

extern "C" JNIEXPORT jbyteArray JNICALL Java_com_asterion_control_OnDeviceLlm_nativeAnalyzeAudio(
    JNIEnv *env,jclass,jstring jmodel,jstring jprojector,jfloatArray jpcm,
    jbyteArray jquestion,jboolean transcribe,jint context,jint limit,jint threads,jobject stream){
#ifdef ASTERION_VISION
    if(!jpcm)return nullptr;
    jsize count=env->GetArrayLength(jpcm);
    if(count<1600||count>60*16000)return nullptr;
    try{
        std::vector<float> samples(count);
        env->GetFloatArrayRegion(jpcm,0,count,samples.data());
        if(env->ExceptionCheck())return nullptr;
        return analyze_media(env,jmodel,jprojector,jquestion,context,limit,threads,stream,{},&samples,transcribe==JNI_TRUE);
    }catch(...){return nullptr;}
#else
    return nullptr;
#endif
}
