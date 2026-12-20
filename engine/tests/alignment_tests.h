// The delay and the polarity of each model, measured by the engine: models whose response is known
// by construction, and the plan that carries a measurement made earlier.
#include "alignment.h"
namespace alignmenttest {
int measure(const Json& asset,NampliviModelAlignment& out) {
    const auto text=asset.dump();return namplivi_measure_alignment(text.data(),static_cast<uint32_t>(text.size()),&out,sizeof(out));
}
NampliviModelAlignment measured(const Json& asset) {NampliviModelAlignment out{};ok(measure(asset,out));return out;}

void modelsGiveTheirDelayAndPolarity(const Json& manifest) {
    std::cout<<"TEST the delay and the polarity of models that state them by construction\n";
    struct Known {const char* name;double delay;uint32_t inverted;double margin;};
    // NAM Core's example is a trained model: its own file says that its training left 16 to 17 frames in it.
    for(const auto& known:{Known{"half-scale",0,0,0},Known{"delayed",17,0,0},Known{"delayed-inverted",17,1,0},
        Known{"delayed-between-frames",20.5,0,0},Known{"wavenet",16.5,0,.75}}) {
        const auto out=measured(asset(manifest,known.name));
        std::cout<<"ALIGNMENT "<<known.name<<": "<<out.delayFrames<<" frames, inverted "<<out.inverted<<"\n";
        check(out.size==sizeof(out) && out.method==namplivi_alignment_method() && out.verdict==0,"measured by this engine's method");
        check(std::abs(out.delayFrames-known.delay)<=known.margin,"the model's delay");check(out.inverted==known.inverted,"the model's polarity");
    }
    for(const auto& [name,verdict]:{std::pair{"two-arrivals",1u},std::pair{"two-lobes",2u}}) {
        const auto out=measured(asset(manifest,name));
        check(out.verdict==verdict && out.delayFrames==0 && out.inverted==0,"a delay or a polarity that cannot be told is given as unknown");
    }
    check(measured(normalizationtest::modelFile(repository()/"fixtures/levels/nam-output/silent.nam")).verdict==1,"a silent model has no delay to measure");
    NampliviModelAlignment untouched{};std::memset(&untouched,0xa5,sizeof(untouched));const auto before=untouched;
    auto changed=asset(manifest,"delayed");changed["sha256"]=std::string(64,'0');
    check(measure(changed,untouched)==NAMPLIVI_ERROR && measure(asset(manifest,"44100"),untouched)==NAMPLIVI_ERROR
        && std::memcmp(&before,&untouched,sizeof(before))==0,"a changed file and a model at 44.1 kHz are refused, the result untouched");
}

// The plan carries a delay no measurement gives, which tells where the one kept comes from.
void aPlanCarriesAStoredAlignment(const Json& manifest) {
    std::cout<<"TEST an alignment stored in the plan is taken as it is, apart from the loudness, one of another method measured again\n";
    const auto model=asset(manifest,"delayed-inverted");
    auto kept=[&](const Json& stored) {
        auto carried=model;if(!stored.is_null())carried["measured"]={{"alignment",stored}};
        Handle e;ok(namplivi_offline(e.h,48000,128));load(e.h,Json::array({node(carried)}),1);
        const auto found=namoutputtest::info(e.h)["nodes"][0];
        check(found["normalization"]["stored"]==false,"without a stored loudness, the engine measures it");
        return found["alignment"];
    };
    const auto method=namplivi_alignment_method();
    auto value=[](uint32_t by,Json verdict,Json delay,Json inverted) {return Json{{"method",by},{"verdict",verdict},{"delayFrames",delay},{"inverted",inverted}};};
    const auto real=kept(Json());
    check(real==Json{{"measured",value(method,0,17.0,true)},{"stored",false}},"without a stored value the engine measures");
    for(const auto& stored:{value(method,0,3.25,false),value(method,1,0.0,false),value(method,2,0.0,false),real["measured"]})
        check(kept(stored)==Json{{"measured",stored},{"stored",true}},"a stored value is the one kept, an unknown delay included");
    for(const auto& other:{value(method+1,0,3.25,false),value(method,0,"late",false),value(method,0,-1,false),value(method,0,1e9,false),
        value(method,0,3.25,1),value(method,7,3.25,false),Json("late")})
        check(kept(other)==real,"another method, or a value that is none, is measured again");
    auto carried=model;carried["measured"]={{"reference",namplivi_loudness_reference()},{"failure",0},{"loudnessDb",-12.5}};
    Handle e;ok(namplivi_offline(e.h,48000,128));load(e.h,Json::array({node(carried)}),1);
    const auto found=namoutputtest::info(e.h)["nodes"][0];
    check(found["normalization"]["loudnessDb"]==-12.5 && found["alignment"]==real,"a loudness stored without an alignment stays, and the alignment is measured");
}
}
void alignmentTests(const Json& manifest) {
    alignmenttest::modelsGiveTheirDelayAndPolarity(manifest);
    alignmenttest::aPlanCarriesAStoredAlignment(manifest);
    std::cout<<"PASS the models' delay and polarity\n";
}
