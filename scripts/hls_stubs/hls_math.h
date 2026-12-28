// Stand-in for the Vitis HLS header of the same name, for the g++ equivalence
// checks without Vitis. ScaleHLS's C++ includes it but uses nothing from it.
// When AP_INCLUDE points at a Vitis install, the real header is found first.
#pragma once
#include <cmath>
