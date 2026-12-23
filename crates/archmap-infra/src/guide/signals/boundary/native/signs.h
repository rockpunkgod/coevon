/* Apple's Clang has no runtime check for a value that changes sign on the way
 * into another type of the same width. There the compiler points it out in the
 * tested file instead. */
#ifdef COEVON_STATIC_SIGNS
#pragma clang diagnostic push
#pragma clang diagnostic warning "-Wsign-conversion"
#endif
