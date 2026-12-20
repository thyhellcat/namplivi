// The test sound on the test device that stands for a driver: which output it comes out of, when, and
// what stops it.
struct Outputs { std::vector<float> left,right; };
Outputs deviceOutputs(uint64_t handle,size_t frames) {
    Outputs out;std::vector<float> in(128),l(128),r(128);
    while(out.left.size()<frames) {
        ok(namplivi_test_device_render(handle,in.data(),l.data(),r.data(),128,2));
        out.left.insert(out.left.end(),l.begin(),l.end());out.right.insert(out.right.end(),r.begin(),r.end());
    }
    return out;
}
// An empty chain that plays on silence: nothing but the test sound comes out.
void silentDevice(uint64_t handle,double rate) {
    ok(namplivi_test_device_open(handle,rate,128));
    ok(namplivi_suspend(handle,1));load(handle,Json::array(),1);
    for(int i=0;i<64 && poll(handle).appliedRevision!=1;++i)deviceOutputs(handle,128);
    ok(namplivi_mute(handle,0));
    check(silent(deviceOutputs(handle,4096).left),"silence before the test sound");
}
// The first and last frames that sound.
std::pair<size_t,size_t> sounding(const std::vector<float>& side) {
    auto heard=[](float f) {return std::abs(f)>1e-3f;};
    const auto first=std::find_if(side.begin(),side.end(),heard);
    const auto last=std::find_if(side.rbegin(),side.rend(),heard);
    return {static_cast<size_t>(first-side.begin()),static_cast<size_t>(side.rend()-last)};
}
void testSoundTests() {
    std::cout<<"TEST the test sound plays on the left, then on the right\n";
    Handle e;
    check(namplivi_sound_test(e.h)==NAMPLIVI_ERROR,"without a device, no test sound");
    for(const double rate:{48000.,44100.}) {
        silentDevice(e.h,rate);
        const auto before=levels(e.h);
        ok(namplivi_sound_test(e.h));
        const auto [left,right]=deviceOutputs(e.h,static_cast<size_t>(rate*2));
        const auto [leftFrom,leftTo]=sounding(left);const auto [rightFrom,rightTo]=sounding(right);
        check(leftFrom<128 && leftTo>leftFrom,"the left side sounds at once");
        check(rightFrom>leftTo+static_cast<size_t>(rate*.2) && rightTo<right.size(),"then the right one alone, after a silence, and it ends");
        check(leftTo-leftFrom==rightTo-rightFrom,"the same sound on both");
        check(std::equal(left.begin()+leftFrom,left.begin()+leftTo,right.begin()+rightFrom),"sample for sample");
        const float peak=peakOf(left.begin(),left.end());
        check(peak>.12f && peak<.25f,"clearly heard, well under the maximum");
        float step=0;for(size_t i=1;i<left.size();++i)step=std::max(step,std::abs(left[i]-left[i-1]));
        check(step<.0235f,"no click at its ends");
        const auto after=levels(e.h);
        check(after.outputClipped==before.outputClipped && after.inputClipped==before.inputClipped,"it is no clipping");
        check(silent(deviceOutputs(e.h,48000).left),"once only");
        ok(namplivi_stop(e.h));
    }
    std::cout<<"TEST the emergency mute ends the test sound\n";
    silentDevice(e.h,48000);
    ok(namplivi_sound_test(e.h));
    check(!silent(deviceOutputs(e.h,4096).left),"it plays");
    ok(namplivi_mute(e.h,1));
    auto muted=deviceOutputs(e.h,256);check(silent(muted.left) && silent(muted.right),"cut at the next buffer");
    ok(namplivi_mute(e.h,0));
    auto lifted=deviceOutputs(e.h,96000);check(silent(lifted.left) && silent(lifted.right),"lifted, the rest is not heard");
    check(poll(e.h).rtAllocations==0,"no allocation");
    std::cout<<"PASS the test sound\n";
}
