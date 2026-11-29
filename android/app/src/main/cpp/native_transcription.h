#pragma once

#include <functional>
#include <string>
#include <vector>

bool transcribe_pcm(const std::string &model, const std::vector<float> &pcm,
                    const std::string &language, int threads,
                    const std::function<bool()> &cancel, std::string &text, std::string &error);
