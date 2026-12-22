#pragma once
#include "processing_node.h"
#include <memory>
namespace reference {
// The harmonizer as it was with its first five settings, the tonic, the scale, the interval, the
// direction and the mix, in slots 0 to 4: what every setting added since must leave unchanged at its
// start. It plays through the engine's own pitch block.
std::unique_ptr<namplivi::ProcessingNode> firstHarmonizer(const namplivi::PrepareSpec&,const namplivi::NodeParameters& initial);
}
