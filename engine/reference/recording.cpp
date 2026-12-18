// Decodes the reference recording built into the engine by embed.cmake.
#include "../loudness.h"
#include <cstddef>
#include <cstring>
#include <stdexcept>

namespace namplivi {
extern const unsigned char referenceRecordingBytes[];
extern const std::size_t referenceRecordingSize;

namespace {
// The WAV file's samples, read as the mono 24-bit PCM at ReferenceRate that the recording is.
std::vector<double> decode(const unsigned char* bytes,std::size_t size) {
    const auto u16=[&](std::size_t i) {return uint32_t(bytes[i])|uint32_t(bytes[i+1])<<8;};
    const auto u32=[&](std::size_t i) {return u16(i)|u16(i+2)<<16;};
    const auto is=[&](std::size_t i,const char* id) {return std::memcmp(bytes+i,id,4)==0;};
    bool format=false;std::vector<double> samples;
    if(size>=12 && is(0,"RIFF") && is(8,"WAVE"))for(std::size_t at=12;at+8<=size;) {
        const std::size_t length=u32(at+4),body=at+8;
        if(length>size-body)break;
        if(is(at,"fmt ") && length>=16)
            format=u16(body)==1 && u16(body+2)==1 && u32(body+4)==uint32_t(ReferenceRate) && u16(body+14)==24;
        if(is(at,"data") && format) {
            samples.reserve(length/3);
            for(std::size_t i=body;i+3<=body+length;i+=3)
                samples.push_back(double(int32_t(uint32_t(bytes[i])<<8|uint32_t(bytes[i+1])<<16|uint32_t(bytes[i+2])<<24)>>8)/8388608);
        }
        at=body+length+(length&1);
    }
    if(samples.empty())throw std::logic_error("The reference recording built into the engine is not the expected WAV file.");
    return samples;
}
}

std::span<const double> referenceRecording() {
    static const std::vector<double> samples=decode(referenceRecordingBytes,referenceRecordingSize);
    return samples;
}
}
