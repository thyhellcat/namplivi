# Writes OUTPUT, a C++ source defining the bytes of INPUT as namplivi::referenceRecordingBytes and
# their count as namplivi::referenceRecordingSize: a portable embedding, the same on every system.
# Run as `cmake -DINPUT=<file> -DOUTPUT=<file> -P embed.cmake`.
file(READ "${INPUT}" NAMPLIVI_HEX HEX)
string(LENGTH "${NAMPLIVI_HEX}" NAMPLIVI_DIGITS)
math(EXPR NAMPLIVI_SIZE "${NAMPLIVI_DIGITS} / 2")
# 32 bytes a line: one line of several megabytes slows the compiler down.
string(REGEX REPLACE "(................................................................)" "\\1\n" NAMPLIVI_HEX "${NAMPLIVI_HEX}")
string(REGEX REPLACE "([0-9a-f][0-9a-f])" "0x\\1," NAMPLIVI_HEX "${NAMPLIVI_HEX}")
file(WRITE "${OUTPUT}" "#include <cstddef>
namespace namplivi {
extern const unsigned char referenceRecordingBytes[];
extern const std::size_t referenceRecordingSize;
const unsigned char referenceRecordingBytes[]={
${NAMPLIVI_HEX}};
const std::size_t referenceRecordingSize=${NAMPLIVI_SIZE};
}
")
