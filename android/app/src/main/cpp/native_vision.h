#pragma once
#include <cstddef>
#include <cstdint>
#include <functional>
#include <string>
#include <vector>

// The same actual local vision path is used by Android JNI and the host
// qualification executable. No filename-derived answer or simulated model.
struct VisionResult {
    std::string text;
    int prompt_tokens=0, generated_tokens=0;
    bool end_of_generation=false;
};
struct VisionFrame {
    int width, height;
    const uint8_t *rgb;
    std::size_t size;
};
using VisionCancel=std::function<bool()>;
using VisionStart=std::function<bool(int)>;
using VisionPiece=std::function<bool(const char*,int)>;
bool run_native_vision(const std::string &model_path,const std::string &projector_path,
                       const std::vector<VisionFrame>& frames,
                       const std::string &question,int context_tokens,int output_tokens,int threads,
                       const VisionCancel &cancel,const VisionStart &start,const VisionPiece &piece,
                       VisionResult &out,std::string &error);
bool run_native_audio(const std::string &model_path,const std::string &projector_path,
                      const std::vector<float>& samples,const std::string &question,bool transcribe,
                      int context_tokens,int output_tokens,int threads,
                      const VisionCancel &cancel,const VisionStart &start,const VisionPiece &piece,
                      VisionResult &out,std::string &error);
