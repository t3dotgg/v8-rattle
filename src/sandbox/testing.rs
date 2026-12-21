// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/testing.cc, src/sandbox/testing.h

use std::ptr;
use crate::instance_types;
use crate::imports::{
    _exit_2, pthread_attr_getstack, pthread_getattr_np, pthread_self, sigemptyset, stderr, sysconf, write,
};
use crate::include::v8_exception::Exception;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_platform::PagePermissions;
use crate::include::v8_primitive::{NewStringType, String};
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_SEQ_CST, __cxx_atomic_base_impl};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::{UnorderedMapInstanceType, UnorderedMapStringUnorderedMap, eq};
use crate::lib::x86_64_linux_gnu::bits::confname::_SC_PAGESIZE;
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::pthread_attr_t;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::siginfo_consts::SI_KERNEL;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::sys::ucontext::{REG_ERR, ucontext_t};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::platform_linux::SignalSafeMapsParser;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, PrimitiveArrayBase};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::instance_type::{InstanceType, LAST_STRING_TYPE, is_external_string};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::js_segments::JSSegments;
use crate::src::objects::literal_objects::ClassBoilerplate;
use crate::src::objects::map::Map;
use crate::src::objects::objects::to_string;
use crate::src::objects::promise::PromiseReaction;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{ConsString, ExternalString, SeqOneByteString, SlicedString, ThinString};
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::sandbox::sandbox_zero_segment::MIN_ZERO_SEGMENT_SIZE;
use crate::src::wasm::wasm_objects::{
    WasmContinuationObject, WasmFuncRef, WasmGlobalObject, WasmInstanceObject, WasmMemoryObject, WasmModuleObject,
    WasmResumeData, WasmStackObject, WasmTableObject, WasmTagObject,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// Infrastructure for testing the security properties of the sandbox.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTesting {
    pub _empty: u8,
}

/// The different sandbox testing modes.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SandboxTestingMode {
    /// Sandbox testing mode is not active.
    Disabled,
    /// Mode for testing the sandbox.
    ///
    /// This will enable the crash filter and install the memory corruption API
    /// (if enabled at compile time). If a harmless crash is detected, the
    /// process is terminated with exist status zero. This is useful so that
    /// tests pass if they for example fail a CHECK.
    ForTesting,
    /// Mode for fuzzing the sandbox.
    ///
    /// Similar to ForTesting, but if a harmless crash is detected, the process
    /// is terminated with a non-zero exit status so fuzzers can determine that
    /// execution terminated prematurely.
    ForFuzzing,
}

/// The different types of memory accesses. Used when classifying access
/// violations in the crash filter and for registering "safe" memory regions
/// via RegisterSafeMemoryRegion.
pub type MemoryAccessType = i32;
pub mod memory_access_type {
    pub const READ: i32 = 1 << 0;
    pub const WRITE: i32 = 1 << 1;
    pub const EXECUTE: i32 = 1 << 2;
}

impl SandboxTesting {
    /// The current sandbox testing mode.
    #[inline]
    pub unsafe fn mode() -> SandboxTestingMode { *SANDBOX_TESTING_MODE.p() }
}

pub static SANDBOX_TESTING_MODE: rt::Global<SandboxTestingMode> = rt::Global::new(SandboxTestingMode::Disabled);

pub unsafe fn throw_type_error(isolate: Ptr<Isolate>, message: string_view) {
    isolate.throw_exception(Exception::type_error(
        Ptr::to(&mut String::new_from_utf8(isolate, message.data(), NewStringType::Normal, message.size() as i32))
            .to_local_checked(),
        Local::new(),
    ));
}

pub unsafe fn print_to_stderr(output: Ptr<i8>) {
    // NOTE: This code MUST be async-signal safe.
    // NO malloc or stdio is allowed here.
    write(2, output.raw() as *const rt::c_void, rt::strlen(output));
}

pub unsafe fn get_access_type(context: Ptr<rt::c_void>) -> MemoryAccessType {
    let ctx = context.cast::<ucontext_t>();
    // See the X86-64 architecture manual for the error code bits.
    let err = ctx.uc_mcontext.gregs[REG_ERR as usize];
    if (err & (1i32 << 1) as i64) != 0 {
        return memory_access_type::WRITE;
    }
    if (err & (1i32 << 4) as i64) != 0 {
        return memory_access_type::EXECUTE;
    }
    memory_access_type::READ
}

pub unsafe fn is_crash_in_safe_memory_region(faultaddr: usize, access_type: MemoryAccessType) -> bool {
    // If we don't have the known-safe memory regions (or cannot access them,
    // which is very unlikely), we need to rely on data from /proc/self/maps,
    // which is much less accurate.
    print_to_stderr(c"Cannot check if faulting address lies inside a know-safe memory region. Falling back to generic checks. Results will be inaccurate\n".p());
    // We never expect to fault on an instruction fetch.
    if access_type == memory_access_type::EXECUTE {
        return false;
    }
    rt::object!(parser = SignalSafeMapsParser::construct(-1, true));
    if !parser.is_valid() {
        print_to_stderr(c"Could not access /proc/self/maps so cannot determine if access violation is safe.\n".p());
        return false;
    }
    loop {
        let entry = parser.next();
        if !entry.to_bool_3() {
            break;
        }
        if faultaddr >= entry.arrow_mut_memory_region().start && faultaddr < entry.arrow_mut_memory_region().end {
            // With in-sandbox corruption it is possible to cause (safe) access
            // violations inside the pointer table memory mappings. Unfortunately,
            // these can be both PROT_NONE and PROT_READ mappings (as some table have
            // RO segments), so we need to treat both of these as safe. However, we
            // should never see access violations on non-anonymous mappings, so we
            // can check for that here. Anonymous mappings will either not have a
            // name/path at all, or it will be something like [anon:foo-bar].
            if entry.arrow_mut_memory_region().pathname[0] != 0
                && entry.arrow_mut_memory_region().pathname[0] as u8 != b'['
            {
                return false;
            }
            return matches!(entry.arrow_mut_memory_region().permissions, PagePermissions::NoAccess)
                || matches!(entry.arrow_mut_memory_region().permissions, PagePermissions::Read);
        }
    }
    print_to_stderr(
        c"Could not find faulting address in /proc/self/maps so cannot determine if access violation is safe.\n".p(),
    );
    false
}

pub unsafe fn filter_crash(reason: Ptr<i8>) -> ! {
    // NOTE: This code MUST be async-signal safe.
    // NO malloc or stdio is allowed here.
    print_to_stderr(reason);
    print_to_stderr(c" Exiting process...\n".p());
    // In sandbox fuzzing mode, we want to exit with a non-zero status to
    // indicate to the fuzzer that the sample "failed" (ran into an unrecoverable
    // error) and should probably not be mutated further. Otherwise, we exit with
    // zero, which is for example needed for regression tests to make them "pass"
    // when no sandbox violation is detected.
    let status: i32 = if matches!(SandboxTesting::mode(), SandboxTestingMode::ForFuzzing) { -1 } else { 0 };
    _exit_2(status)
}

pub static G_OLD_HANDLERS: rt::Global<[sigaction; 65]> = rt::Global::zeroed();

pub static SIGNALS_TO_HANDLE: rt::Const<[i32; 5]> = rt::Const::new([6, 5, 7, 4, 11]);

pub static G_IS_SANDBOX_VIOLATION: rt::Global<AtomicBool> = rt::Global::zeroed();

pub unsafe fn report_sandbox_violation() {
    if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
        &*G_IS_SANDBOX_VIOLATION.p(),
        true,
        MEMORY_ORDER_SEQ_CST,
    ) {
        return;
    }
    print_to_stderr(c"\n## V8 sandbox violation detected!\n\n".p());
}

pub unsafe fn uninstall_crash_filter() {
    // NOTE: This code MUST be async-signal safe.
    // NO malloc or stdio is allowed here.

    // It's important that we always restore all signal handlers. For example, if
    // we forward a SIGSEGV to Asan's signal handler, that signal handler may
    // terminate the process with SIGABRT, which we must then *not* ignore.
    //
    // Should any of the sigaction calls below ever fail, the default signal
    // handler will be invoked (due to SA_RESETHAND) and will terminate the
    // process, so there's no need to attempt to handle that condition.
    for signal in rt::values_in(SIGNALS_TO_HANDLE.p()) {
        rt::sigaction(
            signal,
            G_OLD_HANDLERS.p().cast::<sigaction>().offset(signal as isize).raw() as *mut rt::c_void,
            ptr::null_mut::<rt::c_void>(),
        );
    }
}

pub unsafe fn forward_to_old_handler(signal: i32, info: Ptr<siginfo_t>, context: Ptr<rt::c_void>) {
    if (G_OLD_HANDLERS.p().cast::<sigaction>().offset(signal as isize).sa_flags & 4) != 0 {
        rt::known(*G_OLD_HANDLERS.p().cast::<sigaction>().offset(signal as isize).__sigaction_handler.sa_sigaction())(
            signal,
            info.raw(),
            context.raw(),
        );
    } else {
        let handler: Option<unsafe fn(i32)> = rt::plain_callback(
            G_OLD_HANDLERS.p().cast::<sigaction>().offset(signal as isize).__sigaction_handler.sa_handler,
        );
        if handler.is_some() && rt::fn_address(handler) != 1 {
            rt::known(handler)(signal);
        } else {
            // In this case we simply return, let the faulting instruction re-trigger
            // the crash, and then let the kernel handle the signal appropriately.
        }
    }
}

pub unsafe fn crash_filter_plain(p0: i32, p1: *mut siginfo_t, p2: *mut rt::c_void) {
    crash_filter(p0, Ptr::new(p1), Ptr::new(p2))
}

/// Signal handler to check if a crash represents a sandbox violation or is a
/// safe crash (e.g. because an access violation happened inside the sandbox).
pub unsafe fn crash_filter(signal: i32, info: Ptr<siginfo_t>, context: Ptr<rt::c_void>) {
    // NOTE: This code MUST be async-signal safe.
    // NO malloc or stdio is allowed here.

    MemoryProtectionKey::set_default_permissions_for_all_keys_in_signal_handler(false);
    let faultaddr = info._sifields._sigfault().si_addr.raw() as usize;
    // Conservatively assume we're dealing with a write access. We'll determine
    // the actual access type when we know the type of signal we caught.
    let mut access_type = memory_access_type::WRITE;
    match signal {
        6 => {
            // SIGABRT often indicates a failed CHECK or similar, which is harmless.
            filter_crash(c"Caught harmless signal (SIGABRT).".p());
        }
        5 => {
            // Similarly, SIGTRAP may for example indicate UNREACHABLE code.
            filter_crash(c"Caught harmless signal (SIGTRAP).".p());
        }
        4 => {
            access_type = memory_access_type::EXECUTE;
            // In the case of SIGILL, faultaddr will point to the faulting
            // instruction.
            //
            // In general, SIGILL can be caused by either:
            // * A release-mode assertion fail (e.g. __builtin_unreachable()) for
            //   which the compiler generates a `udX` instruction. This is harmless.
            // * A bug causing us to execute random invalid machine code. This is bad.
            //
            // Here we try to detect which of these cases happened by looking at the
            // faulting instruction. This is a little sketchy as the read could fail.
            // However, the CPU has just attempted to execute the instruction, so it
            // _should_ be readable. If we ever see segfaults here, we could change it
            // to a "safe" read by e.g. using pipes and the read/write syscalls.

            let code = Ptr::new(faultaddr as *mut u8);
            // "ud1" is 0x0f 0xb9 [...].
            if *code.add(0) == 0x0f && *code.add(1) == 0xb9 {
                filter_crash(c"Caught harmless signal (SIGILL caused by ud1).".p());
            }
            // "ud1" with any prefix (e.g. 0x67) is [Prefix] 0x0f 0xb9 [...].
            if *code.add(1) == 0x0f && *code.add(2) == 0xb9 {
                filter_crash(c"Caught harmless signal (SIGILL caused by ud1).".p());
            }
            // "ud2" is 0x0f 0x0b.
            if *code.add(0) == 0x0f && *code.add(1) == 0x0b {
                filter_crash(c"Caught harmless signal (SIGILL caused by ud2).".p());
            }
        }
        7 | 11 => {
            access_type = get_access_type(context);
            // If we want to, we could merge most of the checks below (apart from the
            // check for non-canonical addresses) into the safe-region check.
            // However, the way they currently are is a bit more explicit and makes
            // it very clear what we consider to be "safe" crashes.

            if Sandbox::current().contains(faultaddr) {
                filter_crash(c"Caught harmless memory access violation (inside sandbox).".p());
            }
            if info.si_code == SI_KERNEL && faultaddr == 0 {
                // This combination indicates a crash at a non-canonical address on some
                // architectures on Linux (e.g., x64). Crashes at non-canonical
                // addresses are for example caused by failed external pointer type
                // checks. Memory accesses that _always_ land at a non-canonical address
                // are not exploitable and so these are filtered out here. However,
                // testcases need to be written with this in mind and must cause crashes
                // at valid addresses.
                filter_crash(c"Caught harmless memory access violation (non-canonical address).".p());
            }
            if faultaddr >= 0x8000_0000_0000_0000 {
                // On Linux, it appears that the kernel will still report valid (i.e.
                // canonical) kernel space addresses via the si_addr field, so we need
                // to handle these separately. We've already filtered out non-canonical
                // addresses above, so here we can just test if the most-significant bit
                // of the address is set, and if so assume that it's a kernel address.
                filter_crash(c"Caught harmless memory access violation (kernel space address).".p());
            }
            if faultaddr >> Sandbox::MAX_VIRTUAL_ADDRESS_BITS_FOR_CRASH_FILTER != 0 {
                // On some architectures (e.g., ARM64) unaddressable dereferences
                // trigger SEGV_MAPERR and the actual faultaddr (instead of SI_KERNEL
                // with nullptr). Filter out similarly to the non-canonical case above.
                filter_crash(c"Caught harmless memory access violation (unaddressable access).".p());
            }
            if faultaddr < 0x1000 {
                // Nullptr dereferences are harmless as nothing can be mapped there. We
                // use the typical page size (which is also the default value of
                // mmap_min_addr on Linux) to determine what counts as a nullptr
                // dereference here.
                filter_crash(c"Caught harmless memory access violation (nullptr dereference).".p());
            }
            if faultaddr < MIN_ZERO_SEGMENT_SIZE {
                // Currently we also ignore access violations in the first 4GB of the
                // virtual address space. See crbug.com/1470641 for more details.
                // We need to add some "padding" to the 4GB since we might access a
                // pointer that's < 4GB at an offset that makes the final address go
                // slightly above 4GB.
                filter_crash(c"Caught harmless memory access violation (first 4GB of virtual address space).".p());
            }
            if is_crash_in_safe_memory_region(faultaddr, access_type) {
                // There are a number of other memory regions where crashes are safe
                // (and can be caused with in-sandbox corruption). Examples include the
                // various pointer tables, where a (safe) OOB crash can be triggered by
                // corrupting an in-sandbox table handle. These regions are registered
                // with the crash filter and if we get here, we crashed in one of them.
                // TODO(42202821): consider printing more information here, for example
                // the address range and the name of the safe mapping.
                filter_crash(c"Caught harmless memory access violation (safe region).".p());
            }
            // Stack overflow detection.
            //
            // On Linux, we generally have two types of stacks:
            //  1. The main thread's stack, allocated by the kernel, and
            //  2. The stacks of any other thread, allocated by the application
            //
            // These stacks differ in some ways, and that affects the way stack
            // overflows (caused e.g. by unbounded recursion) materialize: for (1) the
            // kernel will use a "gap" region below the stack segment, i.e. an
            // unmapped area into which the kernel itself will not place any mappings
            // and into which the stack cannot grow. A stack overflow therefore
            // crashes with a SEGV_MAPERR. On the other hand, for (2) the application
            // is responsible for allocating the stack and therefore also for
            // allocating any guard regions around it. As these guard regions must be
            // regular mappings (with PROT_NONE), a stack overflow will crash with a
            // SEGV_ACCERR.
            //
            // It's relatively hard to reliably and accurately detect stack overflow,
            // so here we use a simple heuristic: did we crash on any kind of access
            // violation on an address just below the current thread's stack region.
            // This may cause both false positives (e.g. an access not through the
            // stack pointer register that happens to also land just below the stack)
            // and false negatives (e.g. a stack overflow on the main thread that
            // "jumps over" the first page of the gap region), but is probably good
            // enough in practice.
            rt::local!(attr, pthread_attr_t);
            let mut pthread_error = pthread_getattr_np(pthread_self(), attr.raw());
            if pthread_error == 0 {
                let mut stack_base: usize = 0;
                let mut stack_size: usize = 0;
                pthread_error = pthread_attr_getstack(
                    attr.raw(),
                    stack_base.p().raw() as *mut Ptr<rt::c_void>,
                    stack_size.p().raw(),
                );
                // The main thread's stack on Linux typically has a fairly large gap
                // region (1MB by default), but other thread's stacks usually have
                // smaller guard regions so here we're conservative and assume that the
                // guard region consists only of a single page.
                let min_stack_guard_region_size = sysconf(_SC_PAGESIZE as i32) as usize;
                let stack_guard_region_start = stack_base.wrapping_sub(min_stack_guard_region_size);
                let stack_guard_region_end = stack_base;
                if pthread_error == 0 && stack_guard_region_start <= faultaddr && faultaddr < stack_guard_region_end {
                    filter_crash(c"Caught harmless stack overflow.".p());
                }
            }
        }
        _ => {
            // This might happen if we add support for more signals, so report this
            // as a sandbox violation so it gets looked into.
            print_to_stderr(c"Unhandled signal".p());
        }
    }
    // If we get here, we've detected a sandbox violation.
    report_sandbox_violation();
    if access_type == memory_access_type::READ {
        print_to_stderr(c"The sandbox violation was a *read* access which is technically not a sandbox violation. This requires manual investigation.\n".p());
    }
    // Restore the original signal handlers now so we don't get invoked again.
    // For example, the next signal handler in the chain (e.g. the ASAN handler)
    // might decide to terminate the process with abort() and so we must not be
    // catching (and ignoring) SIGABRT from now on.
    uninstall_crash_filter();
    // Forward to the previous handler. We could also just return now and let the
    // application crash again (assuming we return to the same, crashing
    // instruction). However, that doesn't work in combination with sandbox
    // hardware support: ASAN's crash handler will not know about the PKEY
    // permissions and that it must be doing something equivalent to
    // set_default_permissions_for_all_keys_in_signal_handler() so it would quickly crash
    // when e.g. trying to unwind the crashing thread's stack.
    forward_to_old_handler(signal, info, context);
    // The old handler might itself decide to return to the faulting instruction
    // (after uninstalling itself), so we need to allow for that.
}

pub unsafe fn install_crash_filter() {
    // Register an alternate stack for signal delivery so that signal handlers
    // can run properly even if for example the stack pointer has been corrupted
    // or the stack has overflowed.
    // Note that the alternate stack is currently only registered for the main
    // thread. Stack pointer corruption or stack overflows on background threads
    // may therefore still cause the signal handler to crash.
    OS::ensure_alternative_signal_stack_is_available_for_current_thread();
    rt::local!(action, sigaction);
    rt::memset_inline(action.cast::<rt::c_void>(), 0i32, size_of::<sigaction>());
    action.m().sa_flags = 4 | 0x08000000;
    *action.__sigaction_handler.sa_sigaction().m() =
        rt::c_callback(Some(crash_filter_plain as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
    sigemptyset(action.sa_mask.p().raw());
    let mut success = true;
    for signal in rt::values_in(SIGNALS_TO_HANDLE.p()) {
        success &= rt::sigaction(
            signal,
            action.raw() as *mut rt::c_void,
            G_OLD_HANDLERS.p().cast::<sigaction>().offset(signal as isize).raw() as *mut rt::c_void,
        ) == 0;
    }
    check!(success, c"success");
}

impl SandboxTesting {
    pub unsafe fn enable(mode: SandboxTestingMode) {
        let _cmp = matches!(*SANDBOX_TESTING_MODE.p(), SandboxTestingMode::Disabled);
        rt::check!(_cmp, v8_fatal, c"mode_ == Mode::kDisabled");
        let _cmp = !matches!(mode, SandboxTestingMode::Disabled);
        rt::check!(_cmp, v8_fatal, c"mode != Mode::kDisabled");
        check!(Sandbox::current().is_initialized(), c"Sandbox::current()->is_initialized()");
        *SANDBOX_TESTING_MODE.p().m() = mode;
        rt::fprintf(*stderr.p(), c"Sandbox testing mode is enabled. Only sandbox violations will be reported, all other crashes will be ignored.\n".p(), rt::va!());
        rt::fprintf(
            *stderr.p(),
            c"Sandbox bounds: [%p,%p)\n".p(),
            rt::va!(
                Ptr::new(Sandbox::current().base() as *mut rt::c_void),
                Ptr::new(Sandbox::current().end() as *mut rt::c_void)
            ),
        );
        install_crash_filter();
    }

    pub unsafe fn disable() {
        if matches!(*SANDBOX_TESTING_MODE.p(), SandboxTestingMode::Disabled) {
            return;
        }
        *SANDBOX_TESTING_MODE.p().m() = SandboxTestingMode::Disabled;
        uninstall_crash_filter();
    }

    pub unsafe fn get_instance_type_map() -> Ptr<UnorderedMapInstanceType> {
        // This mechanism is currently very crude and needs to be manually maintained
        // and extended (e.g. when adding a js test for the sandbox). In the future,
        // it would be nice to somehow automatically generate this map from the
        // object definitions and also support the class inheritance hierarchy.
        if G_KNOWN_INSTANCE_TYPES_GUARD.begin() {
            G_KNOWN_INSTANCE_TYPES.p().construct();
            G_KNOWN_INSTANCE_TYPES_GUARD.end();
        }
        let types = G_KNOWN_INSTANCE_TYPES.p().get();
        let is_initialized = types.size() != 0;
        if !is_initialized {
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"JS_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::JS_OBJECT_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"JS_FUNCTION_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::JS_FUNCTION_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"JS_BOUND_FUNCTION_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::JS_BOUND_FUNCTION_TYPE;
            *types
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"JS_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = instance_types::JS_ARRAY_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"JS_ARRAY_BUFFER_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::JS_ARRAY_BUFFER_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"HEAP_NUMBER_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::HEAP_NUMBER_TYPE;
            *types
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"FOREIGN_TYPE".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = instance_types::FOREIGN_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"JS_REG_EXP_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::JS_REG_EXP_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"JS_TYPED_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::JS_TYPED_ARRAY_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"SEQ_ONE_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::SEQ_ONE_BYTE_STRING_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"SEQ_TWO_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::SEQ_TWO_BYTE_STRING_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"INTERNALIZED_ONE_BYTE_STRING_TYPE".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ))
                .m() = instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ))
                .m() = instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"SLICED_ONE_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>)))
                        .0,
                ))
                .m() = instance_types::SLICED_ONE_BYTE_STRING_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"CONS_ONE_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::CONS_ONE_BYTE_STRING_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"THIN_ONE_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::THIN_ONE_BYTE_STRING_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"FREE_SPACE_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::FREE_SPACE_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"SHARED_FUNCTION_INFO_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::SHARED_FUNCTION_INFO_TYPE;
            *types
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"SCRIPT_TYPE".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = instance_types::SCRIPT_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"JS_PROMISE_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::JS_PROMISE_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"PROMISE_REACTION".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::PROMISE_REACTION_TYPE;
            *types
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"JS_FUNCTION".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = instance_types::JS_FUNCTION_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"SHARED_FUNCTION_INFO".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::SHARED_FUNCTION_INFO_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"FEEDBACK_CELL_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::FEEDBACK_CELL_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"FEEDBACK_VECTOR_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::FEEDBACK_VECTOR_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"FIXED_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::FIXED_ARRAY_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"FIXED_DOUBLE_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::FIXED_DOUBLE_ARRAY_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ))
                .m() = instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE;
            let mut context_type = instance_types::FIRST_CONTEXT_TYPE;
            while context_type as i32 <= instance_types::LAST_CONTEXT_TYPE as i32 {
                {
                    let instance_type = context_type;
                    rt::object!(string, t = to_string(instance_type));
                    *types.index(t).m() = instance_type;
                }
                context_type += 1;
            }
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"SCOPE_INFO_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::SCOPE_INFO_TYPE;
            *types
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"MAP_TYPE".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = instance_types::MAP_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"CLASS_BOILERPLATE_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::CLASS_BOILERPLATE_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"WASM_CONTINUATION_OBJECT_TYPE".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ))
                .m() = instance_types::WASM_CONTINUATION_OBJECT_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"WASM_FUNC_REF_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::WASM_FUNC_REF_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"WASM_GLOBAL_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::WASM_GLOBAL_OBJECT_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"WASM_INSTANCE_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::WASM_INSTANCE_OBJECT_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"WASM_MEMORY_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::WASM_MEMORY_OBJECT_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"WASM_MODULE_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::WASM_MODULE_OBJECT_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"WASM_RESUME_DATA".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::WASM_RESUME_DATA_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"WASM_STACK_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::WASM_STACK_OBJECT_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"WASM_TABLE_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::WASM_TABLE_OBJECT_TYPE;
            *types
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"WASM_TAG_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = instance_types::WASM_TAG_OBJECT_TYPE;
        }
        types
    }
}

/// This mechanism is currently very crude and needs to be manually maintained
/// and extended (e.g. when adding a js test for the sandbox). In the future,
/// it would be nice to somehow automatically generate this map from the
/// object definitions and also support the class inheritance hierarchy.
pub static G_KNOWN_INSTANCE_TYPES: rt::Global<LeakyObject<UnorderedMapInstanceType>> = rt::Global::zeroed();

pub static G_KNOWN_INSTANCE_TYPES_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SandboxTesting {
    pub unsafe fn get_field_offset_map() -> Ptr<UnorderedMapStringUnorderedMap> {
        // This mechanism is currently very crude and needs to be manually maintained
        // and extended (e.g. when adding a js test for the sandbox). In the future,
        // it would be nice to somehow automatically generate this map from the
        // object definitions and also support the class inheritance hierarchy.
        if G_KNOWN_FIELDS_GUARD.begin() {
            G_KNOWN_FIELDS.p().construct();
            G_KNOWN_FIELDS_GUARD.end();
        }
        let fields = G_KNOWN_FIELDS.p().get();
        let is_initialized = fields.size() != 0;
        if !is_initialized {
            *fields
                .index(Ptr::to(&mut instance_types::MAP_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"instance_type".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(Map, instance_type) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::HEAP_NUMBER_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"value".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(HeapNumber, value) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::FIXED_DOUBLE_ARRAY_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"length".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(FixedDoubleArray, base.base.length) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::FIXED_DOUBLE_ARRAY_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"data".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = <PrimitiveArrayBase<FixedDoubleArray, f64>>::offset_of_element_at(0);
            *fields
                .index(Ptr::to(&mut instance_types::JS_FUNCTION_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"dispatch_handle".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(JSFunction, dispatch_handle) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::JS_FUNCTION_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"shared_function_info".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(JSFunction, shared_function_info) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::JS_FUNCTION_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"feedback_cell".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(JSFunction, feedback_cell) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::JS_FUNCTION_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"context".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(JSFunction, context) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::JS_BOUND_FUNCTION_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"bound_arguments".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(JSBoundFunction, bound_arguments) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::JS_ARRAY_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"elements".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(JSObject, elements) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::JS_ARRAY_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"length".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(JSArray, length) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::JS_ARRAY_BUFFER_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"extension".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(JSArrayBuffer, extension) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::FOREIGN_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"foreign_address".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(Foreign, foreign_address) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::JS_REG_EXP_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"data".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(JSRegExp, data) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::JS_TYPED_ARRAY_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"byte_length".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(JSArrayBufferView, raw_byte_length) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::JS_TYPED_ARRAY_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"byte_offset".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(JSArrayBufferView, raw_byte_offset) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::JS_TYPED_ARRAY_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"external_pointer".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(JSTypedArray, external_pointer) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::JS_TYPED_ARRAY_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"base_pointer".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(JSTypedArray, base_pointer) as i32;
            {
                let mut string_type = instance_types::FIRST_STRING_TYPE;
                while string_type as i32 <= LAST_STRING_TYPE as i32 {
                    let instance_type = string_type;
                    *fields
                        .index_copy(instance_type.p())
                        .index(Ptr::to(
                            &mut rt::scoped(string::with_value(c"length".p(), rt::zeroed!(allocator<i8>))).0,
                        ))
                        .m() = offset_of!(crate::src::objects::string::String, length) as i32;
                    *fields
                        .index_copy(instance_type.p())
                        .index(Ptr::to(&mut rt::scoped(string::with_value(c"hash".p(), rt::zeroed!(allocator<i8>))).0))
                        .m() = offset_of!(crate::src::objects::string::String, base.raw_hash_field) as i32;
                    if is_external_string(instance_type) {
                        *fields
                            .index_copy(instance_type.p())
                            .index(Ptr::to(
                                &mut rt::scoped(string::with_value(c"resource".p(), rt::zeroed!(allocator<i8>))).0,
                            ))
                            .m() = offset_of!(ExternalString, base.resource) as i32;
                        *fields
                            .index_copy(instance_type.p())
                            .index(Ptr::to(
                                &mut rt::scoped(string::with_value(c"resource_data".p(), rt::zeroed!(allocator<i8>))).0,
                            ))
                            .m() = offset_of!(ExternalString, resource_data) as i32;
                    }
                    string_type += 1;
                }
            }
            *fields
                .index(Ptr::to(&mut instance_types::SLICED_ONE_BYTE_STRING_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"parent".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(SlicedString, parent) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::SLICED_ONE_BYTE_STRING_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"offset".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(SlicedString, offset) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::CONS_ONE_BYTE_STRING_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"first".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(ConsString, first) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::CONS_ONE_BYTE_STRING_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"second".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(ConsString, second) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::THIN_ONE_BYTE_STRING_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"actual".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(ThinString, actual) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::SEQ_ONE_BYTE_STRING_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"chars".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = size_of::<SeqOneByteString>() as i32;
            *fields
                .index(Ptr::to(&mut instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"chars".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = size_of::<SeqOneByteString>() as i32;
            *fields
                .index(Ptr::to(&mut instance_types::FREE_SPACE_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"size_in_tagged".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(FreeSpace, size_in_tagged) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::FREE_SPACE_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"next".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(FreeSpace, next) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::SHARED_FUNCTION_INFO_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"trusted_function_data".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(SharedFunctionInfo, trusted_function_data) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::SHARED_FUNCTION_INFO_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"length".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(SharedFunctionInfo, length) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::SHARED_FUNCTION_INFO_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"formal_parameter_count".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(SharedFunctionInfo, formal_parameter_count) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::SHARED_FUNCTION_INFO_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"function_data".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(SharedFunctionInfo, untrusted_function_data) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::SHARED_FUNCTION_INFO_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"script".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(SharedFunctionInfo, script) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::SHARED_FUNCTION_INFO_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"unique_id".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(SharedFunctionInfo, unique_id) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::SCRIPT_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"source".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(Script, source) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::SCRIPT_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"wasm_managed_native_module".p(), rt::zeroed!(allocator<i8>)))
                        .0,
                ))
                .m() = offset_of!(Script, eval_from_position) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::JS_PROMISE_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"reactions_or_result".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(JSPromise, reactions_or_result) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::PROMISE_REACTION_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"fulfill_handler".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(PromiseReaction, fulfill_handler) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::PROMISE_REACTION_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"reject_handler".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(PromiseReaction, reject_handler) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::FEEDBACK_CELL_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"value".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(FeedbackCell, value) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::FEEDBACK_VECTOR_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"length".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(FeedbackVector, length) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::FEEDBACK_VECTOR_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"data".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = FeedbackVector::RAW_FEEDBACK_SLOTS_OFFSET;
            *fields
                .index(Ptr::to(&mut instance_types::FIXED_ARRAY_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"length".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(FixedArray, base.base.length) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::FIXED_ARRAY_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"data".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = FixedArrayBase::HEADER_SIZE as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"length".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(WeakFixedArray, base.base.length) as i32;
            let mut context_type = instance_types::FIRST_CONTEXT_TYPE;
            while context_type as i32 <= instance_types::LAST_CONTEXT_TYPE as i32 {
                let instance_type = context_type;
                *fields
                    .index_copy(instance_type.p())
                    .index(Ptr::to(
                        &mut rt::scoped(string::with_value(c"scope_info".p(), rt::zeroed!(allocator<i8>))).0,
                    ))
                    .m() = Context::SCOPE_INFO_OFFSET;
                *fields
                    .index_copy(instance_type.p())
                    .index(Ptr::to(&mut rt::scoped(string::with_value(c"previous".p(), rt::zeroed!(allocator<i8>))).0))
                    .m() = Context::PREVIOUS_OFFSET;
                context_type += 1;
            }
            *fields
                .index(Ptr::to(&mut instance_types::NATIVE_CONTEXT_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"microtask_queue".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = NativeContext::MICROTASK_QUEUE_OFFSET as i32;
            *fields
                .index(Ptr::to(&mut instance_types::SCOPE_INFO_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"flags".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(ScopeInfo, flags) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::SCOPE_INFO_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"parameter_count".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(ScopeInfo, parameter_count) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::SCOPE_INFO_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"context_local_count".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(ScopeInfo, context_local_count) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::CLASS_BOILERPLATE_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"instance_properties_template".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ))
                .m() = offset_of!(ClassBoilerplate, instance_properties_template) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::JS_SEGMENTS_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"icu_iterator_with_text".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(JSSegments, icu_iterator_with_text) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_CONTINUATION_OBJECT_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"stack_obj".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(WasmContinuationObject, stack_obj) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_FUNC_REF_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"trusted_internal".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(WasmFuncRef, trusted_internal) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_GLOBAL_OBJECT_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"buffer".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(WasmGlobalObject, buffer) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_GLOBAL_OBJECT_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"raw_type".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(WasmGlobalObject, raw_type) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_INSTANCE_OBJECT_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"module_object".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(WasmInstanceObject, module_object) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_INSTANCE_OBJECT_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"trusted_data".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(WasmInstanceObject, trusted_data) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_MEMORY_OBJECT_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"array_buffer".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(WasmMemoryObject, array_buffer) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_MEMORY_OBJECT_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"instances".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(WasmMemoryObject, instances) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_MEMORY_OBJECT_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"managed_backing_store".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(WasmMemoryObject, managed_backing_store) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_MODULE_OBJECT_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"managed_native_module".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(WasmModuleObject, managed_native_module) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_MODULE_OBJECT_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"script".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(WasmModuleObject, script) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_RESUME_DATA_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"trusted_suspender".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(WasmResumeData, trusted_suspender) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_STACK_OBJECT_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"stack".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(WasmStackObject, stack) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_TABLE_OBJECT_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"current_length".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(WasmTableObject, current_length) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_TABLE_OBJECT_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"entries".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(WasmTableObject, entries) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_TABLE_OBJECT_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"maximum_length".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(WasmTableObject, maximum_length) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_TABLE_OBJECT_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"raw_type".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(WasmTableObject, raw_type) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_TABLE_OBJECT_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"trusted_data".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(WasmTableObject, trusted_data) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_TABLE_OBJECT_TYPE))
                .index(Ptr::to(
                    &mut rt::scoped(string::with_value(c"trusted_dispatch_table".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .m() = offset_of!(WasmTableObject, trusted_dispatch_table) as i32;
            *fields
                .index(Ptr::to(&mut instance_types::WASM_TAG_OBJECT_TYPE))
                .index(Ptr::to(&mut rt::scoped(string::with_value(c"tag".p(), rt::zeroed!(allocator<i8>))).0))
                .m() = offset_of!(WasmTagObject, tag) as i32;
        }
        fields
    }
}

/// This mechanism is currently very crude and needs to be manually maintained
/// and extended (e.g. when adding a js test for the sandbox). In the future,
/// it would be nice to somehow automatically generate this map from the
/// object definitions and also support the class inheritance hierarchy.
pub static G_KNOWN_FIELDS: rt::Global<LeakyObject<UnorderedMapStringUnorderedMap>> = rt::Global::zeroed();

pub static G_KNOWN_FIELDS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SandboxTesting {
    pub unsafe fn get_field_offset(
        isolate_for_errors: Ptr<Isolate>,
        instance_type: InstanceType,
        field_name: Ptr<string>,
    ) -> optional_2<i32> {
        let all_fields = Self::get_field_offset_map();
        let fields_it = all_fields.find_mut_3(instance_type.p());
        if eq(fields_it, all_fields.end_mut()) {
            rt::object!(error = ostringstream::construct());
            {
                let a = print_str(error.cast(), c"Unknown object type \"".p());
                rt::object!(string, t = to_string(instance_type));
                print_str(print_string(a, t), c"\". If needed, add it in SandboxTesting::GetFieldOffsetMap".p());
            }
            throw_type_error(isolate_for_errors, error.view());
            return optional_2::from_nullopt_t(NULLOPT);
        }
        let obj_fields = fields_it.second.p();
        let offset_it = obj_fields.find_mut(field_name);
        if eq(offset_it, obj_fields.end_mut()) {
            rt::object!(error = ostringstream::construct());
            {
                let a = print_str(
                    print_string(print_str(error.cast(), c"Unknown field \"".p()), field_name),
                    c"\" of instance type ".p(),
                );
                rt::object!(string, t = to_string(instance_type));
                print_str(print_string(a, t), c". If needed, add it in SandboxTesting::GetFieldOffsetMap".p());
            }
            throw_type_error(isolate_for_errors, error.view());
            return optional_2::from_nullopt_t(NULLOPT);
        }
        optional_2::from_value_2(offset_it.second)
    }
}
