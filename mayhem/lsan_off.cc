// Turns LeakSanitizer off at build time (ASan and UBSan stay on). Linked first into every fuzz binary via
// rustc -Zpre-link-arg, which also makes the binary's first debug-info CU DWARF 3 (rustc's prebuilt ASan runtime,
// otherwise first, is DWARF 5).
extern "C" int __lsan_is_turned_off() { return 1; }
