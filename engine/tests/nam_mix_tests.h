// A NAM block's mix of its input and its model's sound: at no mix the block gives its input back
// exactly, whatever its other settings; at full mix, and when a plan does not carry the setting, the
// model plays alone.
namespace nammixtest {
Json mixed(Json block,double mix) {block["parameters"]["nam.mix.percent"]=mix;return block;}
void theLevels(const Json& manifest) {
    std::cout<<"TEST the NAM block's mix: the input alone at 0 %, the model alone at 100 %, both whole at 50 %\n";
    Handle e;ok(namplivi_offline(e.h,48000,128));uint64_t revision=0;
    const auto amp=node(asset(manifest,"half-scale"));
    // Long enough for the output's DC blocker to forget the chain played before.
    const auto at=[&](const Json& block) {
        load(e.h,Json::array({block}),++revision);ok(namplivi_mute(e.h,0));
        return levelOf(render(e.h,alternating(32768,.2f)));
    };
    near(at(mixed(amp,0)),.2f,"0 %: the input");
    near(at(mixed(amp,25)),.25f,"25 %: the input whole, half the model");
    near(at(mixed(amp,50)),.3f,"50 %: both whole");
    near(at(mixed(amp,75)),.2f,"75 %: half the input, the model whole");
    near(at(mixed(amp,100)),.1f,"100 %: the model");
    near(at(amp),.1f,"a plan without the setting: the model");
    for(double bad:{-.1,100.1}) {
        ok(namplivi_cancel(e.h,++revision));
        check(submit(e.h,Json::array({mixed(amp,bad)}),revision)==NAMPLIVI_ERROR,"a mix out of range is refused");
    }
}
void itsInputUnchanged(const std::filesystem::path& folder) {
    std::cout<<"TEST at no mix a NAM block gives its input back to the bit, its gains, tone and stereo IR set\n";
    using namespace convolutiontest;
    auto taps=room();for(auto& tap:taps)tap*=.5f;
    auto amp=roomleveltest::amplifier("wavenet.nam");amp["impulseResponse"]=response(folder,"wide.wav",{room(),taps});
    amp["parameters"]={{"gain.db",12},{"nam.output.gain.db",6},{"nam.output.mode",1},{"nam.tone.bass",9},{"nam.ir.enabled",1}};
    const auto input=guitar(24000);const auto dry=through(Json::array(),input),unmixed=through(Json::array({mixed(amp,0)}),input);
    check(unmixed.left==dry.left && unmixed.right==dry.right,"mix 0 renders the input to the bit, on both sides");
    const auto whole=through(Json::array({mixed(amp,100)}),input),absent=through(Json::array({amp}),input);
    check(whole.left!=dry.left && whole.left!=whole.right,"mix 100 plays the model and its IR");
    check(absent.left==whole.left && absent.right==whole.right,"a plan without the setting plays as at 100 %");
}
void itMovesWithoutAReload(const Json& manifest) {
    std::cout<<"TEST the mix moves over 5 ms without a reload, and an update without it plays the model alone\n";
    Handle e;ok(namplivi_offline(e.h,48000,128));
    load(e.h,Json::array({node(asset(manifest,"half-scale"))}),1);ok(namplivi_mute(e.h,0));render(e.h,alternating(32768,.2f));
    const auto before=parameterPoll(e.h);
    const auto set=[&](Json values) {
        ok(parameters(e.h,Json::array({Json{{"id","one"},{"parameters",std::move(values)}}}),1));
        return levels(render(e.h,alternating(4096,.2f)));
    };
    // The adapter gives the first 128 frames back late; 30 frames into a ramp of 240, an eighth of it is done.
    constexpr size_t Eighth=128+30;
    const auto down=set({{"nam.mix.percent",0}});
    check(std::abs(down[Eighth]-.15f)<.003f && std::abs(down.back()-.2f)<1e-3f,"from the model alone to the input alone, the input comes first");
    const auto up=set(Json::object());check(std::abs(up[Eighth]-.225f)<.003f,"and back, the model comes first");
    near(levelOf(render(e.h,alternating(32768,.2f))),.1f,"the model alone once the setting is gone");
    const auto after=parameterPoll(e.h);
    check(after.modelLoads==before.modelLoads && after.planBuilds==before.planBuilds,"no model and no plan again");
    check(poll(e.h).rtAllocations==0 && poll(e.h).faults==0,"no allocation, no fault");
}
void itsInputHoldsWhileTheIrChanges(const std::filesystem::path& folder) {
    std::cout<<"TEST at no mix the input goes on unchanged while the block's IR comes and goes\n";
    using namespace convolutiontest;
    const auto plain=mixed(roomleveltest::amplifier("wavenet.nam"),0);
    auto cabinet=plain;cabinet["impulseResponse"]=response(folder,"cabinet.wav",{room()});cabinet["parameters"]["nam.ir.enabled"]=1;
    transitiontest::Bench amp(Json::array({plain})),none(Json::array());
    const auto part=guitar(12000);
    for(const auto& chain:{cabinet,plain,cabinet}) {
        check(largestGap(amp.play(part)[0],none.play(part)[0])<1e-6,"neither a hole nor a bump");
        amp.change(Json::array({chain}));
    }
    check(largestGap(amp.play(part)[0],none.play(part)[0])<1e-6,"nor after the last change");
    amp.sound();
}
void itsTailAndMeasure(const Json& manifest) {
    std::cout<<"TEST at no mix a NAM block announces no tail, and its measured output is its input\n";
    const auto amp=roomleveltest::amplifier("wavenet.nam");
    const double none=tailtest::Host(Json::array()).announced();
    check(tailtest::Host(Json::array({mixed(amp,0)})).announced()==none && tailtest::Host(Json::array({amp})).announced()>none,"the model's tail only when it is heard");
    Handle e;ok(namplivi_offline(e.h,48000,128));
    load(e.h,Json::array({mixed(node(asset(manifest,"half-scale")),0)}),1);render(e.h,std::vector<float>(128,.2f));
    nammetertest::start(e.h);render(e.h,alternating(240128,.2f));
    const auto measured=nammetertest::poll(e.h);
    check(std::abs(measured["taps"][2]["channels"][0]["rms"].get<double>()-double(.2f))<1e-10,"the output's measure takes the mix in");
}
}
void namMixTests(const Json& manifest) {
    const auto folder=std::filesystem::temp_directory_path()/"namplivi-nam-mix";std::filesystem::create_directories(folder);
    nammixtest::theLevels(manifest);nammixtest::itsInputUnchanged(folder);nammixtest::itMovesWithoutAReload(manifest);
    nammixtest::itsInputHoldsWhileTheIrChanges(folder);nammixtest::itsTailAndMeasure(manifest);
    std::filesystem::remove_all(folder);
}
