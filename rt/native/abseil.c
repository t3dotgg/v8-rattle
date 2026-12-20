// What we give the image in place of a function of Abseil. build.py links it with --wrap.

// Abseil's Mutex, which V8's own mutexes are, wants the processor's frequency when a thread has to wait for the first time. Abseil measures it: the thread
// sleeps for 1, 2, 4.. ms until two measurements agree, so at least 3 ms, and any thread that asks meanwhile waits too. That was V8's main thread at
// each start, or the first worker with the first task. The only use of the number is to look up the thread's priority again after about a second, so a
// guess does as well. (absl::base_internal::NominalCPUFrequency; 0 would be a new look at each wait.)
double __wrap__ZN4absl13base_internal19NominalCPUFrequencyEv(void);
double __wrap__ZN4absl13base_internal19NominalCPUFrequencyEv(void) { return 3e9; }
