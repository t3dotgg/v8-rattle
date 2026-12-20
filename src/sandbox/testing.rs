// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/testing.cc, src/sandbox/testing.h

use crate::instance_types;
use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::{_exit, pthread_attr_getstack, pthread_getattr_np, pthread_self, sigemptyset, stderr, sysconf, write};
use crate::include::v8_exception::Exception;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_platform::page_permissions;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_value::Value;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr_atomic_d82f7};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_95895, unordered_map_InstanceType_fa78, unordered_map_string_InstanceType, unordered_map_string_i32,
};
use crate::lib::x86_64_linux_gnu::bits::confname::_SC_PAGESIZE;
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::pthread_attr_t;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::siginfo_consts::SI_KERNEL;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::sys::ucontext::ucontext_t;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_a50cb, base_CmpNEImpl_T_T_425_301d5};
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::platform_linux::{MemoryRegion, SignalSafeMapsParser};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, PrimitiveArrayBase};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::instance_type::{InstanceType, IsExternalString_InstanceType, LAST_STRING_TYPE};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::js_segments::JSSegments;
use crate::src::objects::literal_objects::ClassBoilerplate;
use crate::src::objects::map::Map;
use crate::src::objects::objects::ToString;
use crate::src::objects::promise::PromiseReaction;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{ConsString, ExternalString, SeqOneByteString, SlicedString, ThinString};
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::sandbox::sandbox_zero_segment::kMinZeroSegmentSize;
use crate::src::wasm::wasm_objects::{
    WasmContinuationObject, WasmFuncRef, WasmGlobalObject, WasmInstanceObject, WasmMemoryObject, WasmModuleObject,
    WasmResumeData, WasmStackObject, WasmTableObject, WasmTagObject,
};
use rt::offset_of;

pub static SandboxTesting_mode_: rt::Global<SandboxTesting_Mode> = rt::Global::new(sandbox_testing_mode::kDisabled);

pub unsafe fn ThrowTypeError(isolate: *mut Isolate, message: basic_string_view<i8, char_traits_i8>) {
    Isolate::ThrowException(
        isolate,
        Exception::TypeError(
            MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                message.data(),
                new_string_type::kNormal,
                message.size() as i32,
            )),
            Local::<Value>::new(),
        ),
    );
}

pub unsafe fn PrintToStderr(output: *const i8) {
    // NOTE: This code MUST be async-signal safe.
    // NO malloc or stdio is allowed here.
    write(2, output as *const rt::c_void, rt::strlen(output));
}

pub unsafe fn GetAccessType(context: *mut rt::c_void) -> SandboxTesting_MemoryAccessType {
    let ctx = context as *mut ucontext_t;
    // See the X86-64 architecture manual for the error code bits.
    let err = (*ctx).uc_mcontext.gregs[19];
    if (err & (1i32 << 1) as i64) != 0 {
        return sandbox_testing_memory_access_type::kWrite;
    }
    if (err & (1i32 << 4) as i64) != 0 {
        return sandbox_testing_memory_access_type::kExecute;
    }
    sandbox_testing_memory_access_type::kRead
}

pub unsafe fn IsCrashInSafeMemoryRegion(faultaddr: usize, access_type: SandboxTesting_MemoryAccessType) -> bool {
    // If we don't have the known-safe memory regions (or cannot access them,
    // which is very unlikely), we need to rely on data from /proc/self/maps,
    // which is much less accurate.
    PrintToStderr(c"Cannot check if faulting address lies inside a know-safe memory region. Falling back to generic checks. Results will be inaccurate\n".as_ptr());
    // We never expect to fault on an instruction fetch.
    if access_type == sandbox_testing_memory_access_type::kExecute {
        return false;
    }
    rt::local!(parser, SignalSafeMapsParser);
    SignalSafeMapsParser::ctor(parser, -1, true);
    let _parser = rt::guard(parser);
    if !SignalSafeMapsParser::IsValid(parser) {
        PrintToStderr(c"Could not access /proc/self/maps so cannot determine if access violation is safe.\n".as_ptr());
        return false;
    }
    loop {
        let mut entry = SignalSafeMapsParser::Next(parser);
        if !__Cr_optional_15d95::<MemoryRegion>::__Cr_to_bool_const_58295(&raw const entry) {
            break;
        }
        if faultaddr >= (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).start
            && faultaddr < (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).end
        {
            // With in-sandbox corruption it is possible to cause (safe) access
            // violations inside the pointer table memory mappings. Unfortunately,
            // these can be both PROT_NONE and PROT_READ mappings (as some table have
            // RO segments), so we need to treat both of these as safe. However, we
            // should never see access violations on non-anonymous mappings, so we
            // can check for that here. Anonymous mappings will either not have a
            // name/path at all, or it will be something like [anon:foo-bar].
            if (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).pathname[0] != 0
                && (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).pathname[0] as u8 != b'['
            {
                return false;
            }
            return (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).permissions
                == page_permissions::kNoAccess
                || (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).permissions
                    == page_permissions::kRead;
        }
    }
    PrintToStderr(
        c"Could not find faulting address in /proc/self/maps so cannot determine if access violation is safe.\n"
            .as_ptr(),
    );
    false
}

pub unsafe fn FilterCrash(reason: *const i8) -> ! {
    // NOTE: This code MUST be async-signal safe.
    // NO malloc or stdio is allowed here.
    PrintToStderr(reason);
    PrintToStderr(c" Exiting process...\n".as_ptr());
    // In sandbox fuzzing mode, we want to exit with a non-zero status to
    // indicate to the fuzzer that the sample "failed" (ran into an unrecoverable
    // error) and should probably not be mutated further. Otherwise, we exit with
    // zero, which is for example needed for regression tests to make them "pass"
    // when no sandbox violation is detected.
    let status: i32 = if SandboxTesting::mode() == sandbox_testing_mode::kForFuzzing { -1 } else { 0 };
    _exit(status)
}

pub static g_old_handlers: rt::Global<[sigaction; 65]> = rt::Global::zeroed();

pub static kSignalsToHandle: rt::Const<[i32; 5]> = rt::Const::new([6, 5, 7, 4, 11]);

pub static g_is_sandbox_violation: rt::Global<__Cr_atomic_d82f7<bool>> = rt::Global::zeroed();

pub unsafe fn ReportSandboxViolation() {
    if <__Cr___atomic_base_65f19<bool>>::exchange(
        g_is_sandbox_violation.p() as *mut __Cr___atomic_base_65f19<bool>,
        true,
        memory_order_seq_cst,
    ) {
        return;
    }
    PrintToStderr(c"\n## V8 sandbox violation detected!\n\n".as_ptr());
}

pub unsafe fn UninstallCrashFilter() {
    // NOTE: This code MUST be async-signal safe.
    // NO malloc or stdio is allowed here.

    // It's important that we always restore all signal handlers. For example, if
    // we forward a SIGSEGV to Asan's signal handler, that signal handler may
    // terminate the process with SIGABRT, which we must then *not* ignore.
    //
    // Should any of the sigaction calls below ever fail, the default signal
    // handler will be invoked (due to SA_RESETHAND) and will terminate the
    // process, so there's no need to attempt to handle that condition.
    for signal in rt::values_in(kSignalsToHandle.p()) {
        rt::sigaction(
            signal,
            (g_old_handlers.p() as *mut sigaction).offset(signal as isize) as *const rt::c_void,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

pub unsafe fn ForwardToOldHandler(signal: i32, info: *mut siginfo_t, context: *mut rt::c_void) {
    if ((*(g_old_handlers.p() as *mut sigaction).offset(signal as isize)).sa_flags & 4) != 0 {
        rt::known(
            *(*(g_old_handlers.p() as *mut sigaction).offset(signal as isize)).__sigaction_handler.sa_sigaction(),
        )(signal, info, context);
    } else {
        let handler: Option<unsafe fn(i32)> = rt::plain_callback(
            (*(g_old_handlers.p() as *mut sigaction).offset(signal as isize)).__sigaction_handler.sa_handler,
        );
        if !handler.is_none() && rt::fn_address(handler) != 1 {
            rt::known(handler)(signal);
        } else {
            // In this case we simply return, let the faulting instruction re-trigger
            // the crash, and then let the kernel handle the signal appropriately.
        }
    }
}

/// Signal handler to check if a crash represents a sandbox violation or is a
/// safe crash (e.g. because an access violation happened inside the sandbox).
pub unsafe fn CrashFilter(signal: i32, info: *mut siginfo_t, context: *mut rt::c_void) {
    // NOTE: This code MUST be async-signal safe.
    // NO malloc or stdio is allowed here.

    MemoryProtectionKey::SetDefaultPermissionsForAllKeysInSignalHandler(false);
    let faultaddr = (*(*info)._sifields._sigfault()).si_addr as usize;
    // Conservatively assume we're dealing with a write access. We'll determine
    // the actual access type when we know the type of signal we caught.
    let mut access_type = sandbox_testing_memory_access_type::kWrite;
    match signal {
        6 => {
            // SIGABRT often indicates a failed CHECK or similar, which is harmless.
            FilterCrash(c"Caught harmless signal (SIGABRT).".as_ptr());
        }
        5 => {
            // Similarly, SIGTRAP may for example indicate UNREACHABLE code.
            FilterCrash(c"Caught harmless signal (SIGTRAP).".as_ptr());
        }
        4 => {
            access_type = sandbox_testing_memory_access_type::kExecute;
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

            let code = faultaddr as *mut u8;
            // "ud1" is 0x0f 0xb9 [...].
            if *code.add(0) == 0x0f && *code.add(1) == 0xb9 {
                FilterCrash(c"Caught harmless signal (SIGILL caused by ud1).".as_ptr());
            }
            // "ud1" with any prefix (e.g. 0x67) is [Prefix] 0x0f 0xb9 [...].
            if *code.add(1) == 0x0f && *code.add(2) == 0xb9 {
                FilterCrash(c"Caught harmless signal (SIGILL caused by ud1).".as_ptr());
            }
            // "ud2" is 0x0f 0x0b.
            if *code.add(0) == 0x0f && *code.add(1) == 0x0b {
                FilterCrash(c"Caught harmless signal (SIGILL caused by ud2).".as_ptr());
            }
        }
        7 | 11 => {
            access_type = GetAccessType(context);
            // If we want to, we could merge most of the checks below (apart from the
            // check for non-canonical addresses) into the safe-region check.
            // However, the way they currently are is a bit more explicit and makes
            // it very clear what we consider to be "safe" crashes.

            if Sandbox::Contains(Sandbox::current(), faultaddr) {
                FilterCrash(c"Caught harmless memory access violation (inside sandbox).".as_ptr());
            }
            if (*info).si_code == SI_KERNEL && faultaddr == 0 {
                // This combination indicates a crash at a non-canonical address on some
                // architectures on Linux (e.g., x64). Crashes at non-canonical
                // addresses are for example caused by failed external pointer type
                // checks. Memory accesses that _always_ land at a non-canonical address
                // are not exploitable and so these are filtered out here. However,
                // testcases need to be written with this in mind and must cause crashes
                // at valid addresses.
                FilterCrash(c"Caught harmless memory access violation (non-canonical address).".as_ptr());
            }
            if faultaddr >= 0x8000_0000_0000_0000 {
                // On Linux, it appears that the kernel will still report valid (i.e.
                // canonical) kernel space addresses via the si_addr field, so we need
                // to handle these separately. We've already filtered out non-canonical
                // addresses above, so here we can just test if the most-significant bit
                // of the address is set, and if so assume that it's a kernel address.
                FilterCrash(c"Caught harmless memory access violation (kernel space address).".as_ptr());
            }
            if faultaddr.wrapping_shr(Sandbox::kMaxVirtualAddressBitsForCrashFilter as u32) != 0 {
                // On some architectures (e.g., ARM64) unaddressable dereferences
                // trigger SEGV_MAPERR and the actual faultaddr (instead of SI_KERNEL
                // with nullptr). Filter out similarly to the non-canonical case above.
                FilterCrash(c"Caught harmless memory access violation (unaddressable access).".as_ptr());
            }
            if faultaddr < 0x1000 {
                // Nullptr dereferences are harmless as nothing can be mapped there. We
                // use the typical page size (which is also the default value of
                // mmap_min_addr on Linux) to determine what counts as a nullptr
                // dereference here.
                FilterCrash(c"Caught harmless memory access violation (nullptr dereference).".as_ptr());
            }
            if faultaddr < kMinZeroSegmentSize {
                // Currently we also ignore access violations in the first 4GB of the
                // virtual address space. See crbug.com/1470641 for more details.
                // We need to add some "padding" to the 4GB since we might access a
                // pointer that's < 4GB at an offset that makes the final address go
                // slightly above 4GB.
                FilterCrash(c"Caught harmless memory access violation (first 4GB of virtual address space).".as_ptr());
            }
            if IsCrashInSafeMemoryRegion(faultaddr, access_type) {
                // There are a number of other memory regions where crashes are safe
                // (and can be caused with in-sandbox corruption). Examples include the
                // various pointer tables, where a (safe) OOB crash can be triggered by
                // corrupting an in-sandbox table handle. These regions are registered
                // with the crash filter and if we get here, we crashed in one of them.
                // TODO(42202821): consider printing more information here, for example
                // the address range and the name of the safe mapping.
                FilterCrash(c"Caught harmless memory access violation (safe region).".as_ptr());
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
            let mut pthread_error = pthread_getattr_np(pthread_self(), attr);
            if pthread_error == 0 {
                let mut stack_base: usize = 0;
                let mut stack_size: usize = 0;
                pthread_error =
                    pthread_attr_getstack(attr, &raw mut stack_base as *mut *mut rt::c_void, &raw mut stack_size);
                // The main thread's stack on Linux typically has a fairly large gap
                // region (1MB by default), but other thread's stacks usually have
                // smaller guard regions so here we're conservative and assume that the
                // guard region consists only of a single page.
                let kMinStackGuardRegionSize = sysconf(_SC_PAGESIZE as i32) as usize;
                let stack_guard_region_start = stack_base.wrapping_sub(kMinStackGuardRegionSize);
                let stack_guard_region_end = stack_base;
                if pthread_error == 0 && stack_guard_region_start <= faultaddr && faultaddr < stack_guard_region_end {
                    FilterCrash(c"Caught harmless stack overflow.".as_ptr());
                }
            }
        }
        _ => {
            // This might happen if we add support for more signals, so report this
            // as a sandbox violation so it gets looked into.
            PrintToStderr(c"Unhandled signal".as_ptr());
        }
    }
    // If we get here, we've detected a sandbox violation.
    ReportSandboxViolation();
    if access_type == sandbox_testing_memory_access_type::kRead {
        PrintToStderr(c"The sandbox violation was a *read* access which is technically not a sandbox violation. This requires manual investigation.\n".as_ptr());
    }
    // Restore the original signal handlers now so we don't get invoked again.
    // For example, the next signal handler in the chain (e.g. the ASAN handler)
    // might decide to terminate the process with abort() and so we must not be
    // catching (and ignoring) SIGABRT from now on.
    UninstallCrashFilter();
    // Forward to the previous handler. We could also just return now and let the
    // application crash again (assuming we return to the same, crashing
    // instruction). However, that doesn't work in combination with sandbox
    // hardware support: ASAN's crash handler will not know about the PKEY
    // permissions and that it must be doing something equivalent to
    // SetDefaultPermissionsForAllKeysInSignalHandler() so it would quickly crash
    // when e.g. trying to unwind the crashing thread's stack.
    ForwardToOldHandler(signal, info, context);
    // The old handler might itself decide to return to the faulting instruction
    // (after uninstalling itself), so we need to allow for that.
}

pub unsafe fn InstallCrashFilter() {
    // Register an alternate stack for signal delivery so that signal handlers
    // can run properly even if for example the stack pointer has been corrupted
    // or the stack has overflowed.
    // Note that the alternate stack is currently only registered for the main
    // thread. Stack pointer corruption or stack overflows on background threads
    // may therefore still cause the signal handler to crash.
    OS::EnsureAlternativeSignalStackIsAvailableForCurrentThread();
    rt::local!(action, sigaction);
    rt::memset_inline(action as *mut rt::c_void, 0i32, size_of::<sigaction>());
    (*action).sa_flags = 4 | 0x08000000;
    *(*action).__sigaction_handler.sa_sigaction() =
        rt::c_callback(Some(CrashFilter as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
    sigemptyset(&raw mut (*action).sa_mask);
    let mut success = true;
    for signal in rt::values_in(kSignalsToHandle.p()) {
        success &= rt::sigaction(
            signal,
            action as *const rt::c_void,
            (g_old_handlers.p() as *mut sigaction).offset(signal as isize) as *mut rt::c_void,
        ) == 0;
    }
    rt::check!(success, V8_Fatal, c"success");
}

impl SandboxTesting {
    pub unsafe fn Enable(mode: SandboxTesting_Mode) {
        let _cmp = base_CmpEQImpl_T_T_424_a50cb(*SandboxTesting_mode_.p(), sandbox_testing_mode::kDisabled);
        rt::check!(_cmp, V8_Fatal, c"mode_ == Mode::kDisabled");
        let _cmp = base_CmpNEImpl_T_T_425_301d5(mode, sandbox_testing_mode::kDisabled);
        rt::check!(_cmp, V8_Fatal, c"mode != Mode::kDisabled");
        rt::check!(Sandbox::is_initialized(Sandbox::current()), V8_Fatal, c"Sandbox::current()->is_initialized()");
        *SandboxTesting_mode_.p() = mode;
        rt::fprintf(*stderr.p(), c"Sandbox testing mode is enabled. Only sandbox violations will be reported, all other crashes will be ignored.\n".as_ptr(), rt::va!());
        rt::fprintf(
            *stderr.p(),
            c"Sandbox bounds: [%p,%p)\n".as_ptr(),
            rt::va!(
                Sandbox::base(Sandbox::current()) as *mut rt::c_void,
                Sandbox::end(Sandbox::current()) as *mut rt::c_void
            ),
        );
        InstallCrashFilter();
    }

    pub unsafe fn Disable() {
        if *SandboxTesting_mode_.p() == sandbox_testing_mode::kDisabled {
            return;
        }
        *SandboxTesting_mode_.p() = sandbox_testing_mode::kDisabled;
        UninstallCrashFilter();
    }

    pub unsafe fn GetInstanceTypeMap() -> *mut unordered_map_string_InstanceType {
        // This mechanism is currently very crude and needs to be manually maintained
        // and extended (e.g. when adding a js test for the sandbox). In the future,
        // it would be nice to somehow automatically generate this map from the
        // object definitions and also support the class inheritance hierarchy.
        if SandboxTesting_GetInstanceTypeMap_g_known_instance_types_guard.begin() {
            LeakyObject::<unordered_map_string_InstanceType, 40>::base_ctor_233_999d1(
                SandboxTesting_GetInstanceTypeMap_g_known_instance_types.p(),
            );
            SandboxTesting_GetInstanceTypeMap_g_known_instance_types_guard.end();
        }
        let types = LeakyObject::<unordered_map_string_InstanceType, 40>::base_get_79fc9(
            SandboxTesting_GetInstanceTypeMap_g_known_instance_types.p(),
        );
        let is_initialized = unordered_map_string_InstanceType::size(types) != 0;
        if !is_initialized {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"JS_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_1.live()) =
                    instance_types::JS_OBJECT_TYPE;
            }
            {
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_2.p(), c"JS_FUNCTION_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_2.live()) =
                    instance_types::JS_FUNCTION_TYPE;
            }
            {
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_3.p(), c"JS_BOUND_FUNCTION_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_3.live()) =
                    instance_types::JS_BOUND_FUNCTION_TYPE;
            }
            {
                rt::temp!(t_4, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_4.p(), c"JS_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_4.live()) =
                    instance_types::JS_ARRAY_TYPE;
            }
            {
                rt::temp!(t_5, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_5.p(), c"JS_ARRAY_BUFFER_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_5.live()) =
                    instance_types::JS_ARRAY_BUFFER_TYPE;
            }
            {
                rt::temp!(t_6, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_6.p(), c"HEAP_NUMBER_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_6.live()) =
                    instance_types::HEAP_NUMBER_TYPE;
            }
            {
                rt::temp!(t_7, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_7.p(), c"FOREIGN_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_7.live()) =
                    instance_types::FOREIGN_TYPE;
            }
            {
                rt::temp!(t_8, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_8.p(), c"JS_REG_EXP_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_8.live()) =
                    instance_types::JS_REG_EXP_TYPE;
            }
            {
                rt::temp!(t_9, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_9.p(), c"JS_TYPED_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_9.live()) =
                    instance_types::JS_TYPED_ARRAY_TYPE;
            }
            {
                rt::temp!(t_10, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_10.p(), c"SEQ_ONE_BYTE_STRING_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_10.live()) =
                    instance_types::SEQ_ONE_BYTE_STRING_TYPE;
            }
            {
                rt::temp!(t_11, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_11.p(), c"SEQ_TWO_BYTE_STRING_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_11.live()) =
                    instance_types::SEQ_TWO_BYTE_STRING_TYPE;
            }
            {
                rt::temp!(t_12, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_12.p(),
                    c"INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_12.live()) =
                    instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE;
            }
            {
                rt::temp!(t_13, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_13.p(),
                    c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_13.live()) =
                    instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE;
            }
            {
                rt::temp!(t_14, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_14.p(),
                    c"SLICED_ONE_BYTE_STRING_TYPE".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_14.live()) =
                    instance_types::SLICED_ONE_BYTE_STRING_TYPE;
            }
            {
                rt::temp!(t_15, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_15.p(), c"CONS_ONE_BYTE_STRING_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_15.live()) =
                    instance_types::CONS_ONE_BYTE_STRING_TYPE;
            }
            {
                rt::temp!(t_16, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_16.p(), c"THIN_ONE_BYTE_STRING_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_16.live()) =
                    instance_types::THIN_ONE_BYTE_STRING_TYPE;
            }
            {
                rt::temp!(t_17, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_17.p(), c"FREE_SPACE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_17.live()) =
                    instance_types::FREE_SPACE_TYPE;
            }
            {
                rt::temp!(t_18, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_18.p(), c"SHARED_FUNCTION_INFO_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_18.live()) =
                    instance_types::SHARED_FUNCTION_INFO_TYPE;
            }
            {
                rt::temp!(t_19, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_19.p(), c"SCRIPT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_19.live()) =
                    instance_types::SCRIPT_TYPE;
            }
            {
                rt::temp!(t_20, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_20.p(), c"JS_PROMISE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_20.live()) =
                    instance_types::JS_PROMISE_TYPE;
            }
            {
                rt::temp!(t_21, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_21.p(), c"PROMISE_REACTION".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_21.live()) =
                    instance_types::PROMISE_REACTION_TYPE;
            }
            {
                rt::temp!(t_22, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_22.p(), c"JS_FUNCTION".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_22.live()) =
                    instance_types::JS_FUNCTION_TYPE;
            }
            {
                rt::temp!(t_23, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_23.p(), c"SHARED_FUNCTION_INFO".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_23.live()) =
                    instance_types::SHARED_FUNCTION_INFO_TYPE;
            }
            {
                rt::temp!(t_24, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_24.p(), c"FEEDBACK_CELL_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_24.live()) =
                    instance_types::FEEDBACK_CELL_TYPE;
            }
            {
                rt::temp!(t_25, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_25.p(), c"FEEDBACK_VECTOR_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_25.live()) =
                    instance_types::FEEDBACK_VECTOR_TYPE;
            }
            {
                rt::temp!(t_26, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_26.p(), c"FIXED_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_26.live()) =
                    instance_types::FIXED_ARRAY_TYPE;
            }
            {
                rt::temp!(t_27, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_27.p(), c"FIXED_DOUBLE_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_27.live()) =
                    instance_types::FIXED_DOUBLE_ARRAY_TYPE;
            }
            {
                rt::temp!(t_28, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_28.p(),
                    c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_28.live()) =
                    instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE;
            }
            let mut context_type = instance_types::FIRST_CONTEXT_TYPE;
            while context_type as i32 <= instance_types::LAST_CONTEXT_TYPE as i32 {
                let instance_type = context_type;
                {
                    rt::temp!(t_29, basic_string<i8>);
                    ToString(t_29.p(), instance_type);
                    *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_29.live()) =
                        instance_type;
                }
                context_type = context_type.wrapping_add(1);
            }
            {
                rt::temp!(t_30, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_30.p(), c"SCOPE_INFO_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_30.live()) =
                    instance_types::SCOPE_INFO_TYPE;
            }
            {
                rt::temp!(t_31, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_31.p(), c"MAP_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_31.live()) =
                    instance_types::MAP_TYPE;
            }
            {
                rt::temp!(t_32, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_32.p(), c"CLASS_BOILERPLATE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_32.live()) =
                    instance_types::CLASS_BOILERPLATE_TYPE;
            }
            {
                rt::temp!(t_33, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_33.p(),
                    c"WASM_CONTINUATION_OBJECT_TYPE".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_33.live()) =
                    instance_types::WASM_CONTINUATION_OBJECT_TYPE;
            }
            {
                rt::temp!(t_34, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_34.p(), c"WASM_FUNC_REF_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_34.live()) =
                    instance_types::WASM_FUNC_REF_TYPE;
            }
            {
                rt::temp!(t_35, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_35.p(), c"WASM_GLOBAL_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_35.live()) =
                    instance_types::WASM_GLOBAL_OBJECT_TYPE;
            }
            {
                rt::temp!(t_36, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_36.p(), c"WASM_INSTANCE_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_36.live()) =
                    instance_types::WASM_INSTANCE_OBJECT_TYPE;
            }
            {
                rt::temp!(t_37, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_37.p(), c"WASM_MEMORY_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_37.live()) =
                    instance_types::WASM_MEMORY_OBJECT_TYPE;
            }
            {
                rt::temp!(t_38, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_38.p(), c"WASM_MODULE_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_38.live()) =
                    instance_types::WASM_MODULE_OBJECT_TYPE;
            }
            {
                rt::temp!(t_39, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_39.p(), c"WASM_RESUME_DATA".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_39.live()) =
                    instance_types::WASM_RESUME_DATA_TYPE;
            }
            {
                rt::temp!(t_40, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_40.p(), c"WASM_STACK_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_40.live()) =
                    instance_types::WASM_STACK_OBJECT_TYPE;
            }
            {
                rt::temp!(t_41, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_41.p(), c"WASM_TABLE_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_41.live()) =
                    instance_types::WASM_TABLE_OBJECT_TYPE;
            }
            {
                rt::temp!(t_42, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_42.p(), c"WASM_TAG_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
                *unordered_map_string_InstanceType::__Cr_op_index_string_ref_5a87e(types, t_42.live()) =
                    instance_types::WASM_TAG_OBJECT_TYPE;
            }
        }
        types
    }
}

/// This mechanism is currently very crude and needs to be manually maintained
/// and extended (e.g. when adding a js test for the sandbox). In the future,
/// it would be nice to somehow automatically generate this map from the
/// object definitions and also support the class inheritance hierarchy.
pub static SandboxTesting_GetInstanceTypeMap_g_known_instance_types: rt::Global<
    LeakyObject<unordered_map_string_InstanceType, 40>,
> = rt::Global::zeroed();

pub static SandboxTesting_GetInstanceTypeMap_g_known_instance_types_guard: rt::StaticGuard = rt::StaticGuard::new();

impl SandboxTesting {
    pub unsafe fn GetFieldOffsetMap() -> *mut unordered_map_InstanceType_fa78 {
        // This mechanism is currently very crude and needs to be manually maintained
        // and extended (e.g. when adding a js test for the sandbox). In the future,
        // it would be nice to somehow automatically generate this map from the
        // object definitions and also support the class inheritance hierarchy.
        if SandboxTesting_GetFieldOffsetMap_g_known_fields_guard.begin() {
            LeakyObject::<unordered_map_InstanceType_fa78, 40>::base_ctor_233_999d1(
                SandboxTesting_GetFieldOffsetMap_g_known_fields.p(),
            );
            SandboxTesting_GetFieldOffsetMap_g_known_fields_guard.end();
        }
        let fields = LeakyObject::<unordered_map_InstanceType_fa78, 40>::base_get_79fc9(
            SandboxTesting_GetFieldOffsetMap_g_known_fields.p(),
        );
        let is_initialized = unordered_map_InstanceType_fa78::size(fields) != 0;
        if !is_initialized {
            {
                rt::temp!(t_1, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::MAP_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_1.p(), c"instance_type".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    },
                ) = offset_of!(Map, instance_type_) as i32;
            }
            {
                rt::temp!(t_2, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::HEAP_NUMBER_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                ) = offset_of!(HeapNumber, value_) as i32;
            }
            {
                rt::temp!(t_3, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::FIXED_DOUBLE_ARRAY_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_3.p(), c"length".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                ) = offset_of!(FixedDoubleArray, base.base.length_) as i32;
            }
            {
                rt::temp!(t_4, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::FIXED_DOUBLE_ARRAY_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_4.p(), c"data".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                ) = <PrimitiveArrayBase<FixedDoubleArray, f64>>::internal_OffsetOfElementAt_i32_73d83(0);
            }
            {
                rt::temp!(t_5, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::JS_FUNCTION_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_5.p(), c"dispatch_handle".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                ) = offset_of!(JSFunction, dispatch_handle_) as i32;
            }
            {
                rt::temp!(t_6, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::JS_FUNCTION_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_6.p(),
                            c"shared_function_info".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_6.live()
                    },
                ) = offset_of!(JSFunction, shared_function_info_) as i32;
            }
            {
                rt::temp!(t_7, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::JS_FUNCTION_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_7.p(), c"feedback_cell".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_7.live()
                    },
                ) = offset_of!(JSFunction, feedback_cell_) as i32;
            }
            {
                rt::temp!(t_8, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::JS_FUNCTION_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_8.p(), c"context".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_8.live()
                    },
                ) = offset_of!(JSFunction, context_) as i32;
            }
            {
                rt::temp!(t_9, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::JS_BOUND_FUNCTION_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_9.p(), c"bound_arguments".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_9.live()
                    },
                ) = offset_of!(JSBoundFunction, bound_arguments_) as i32;
            }
            {
                rt::temp!(t_10, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::JS_ARRAY_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_10.p(), c"elements".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_10.live()
                    },
                ) = offset_of!(JSObject, elements_) as i32;
            }
            {
                rt::temp!(t_11, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::JS_ARRAY_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_11.p(), c"length".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_11.live()
                    },
                ) = offset_of!(JSArray, length_) as i32;
            }
            {
                rt::temp!(t_12, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::JS_ARRAY_BUFFER_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_12.p(), c"extension".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_12.live()
                    },
                ) = offset_of!(JSArrayBuffer, extension_) as i32;
            }
            {
                rt::temp!(t_13, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::FOREIGN_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_13.p(), c"foreign_address".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_13.live()
                    },
                ) = offset_of!(Foreign, foreign_address_) as i32;
            }
            {
                rt::temp!(t_14, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::JS_REG_EXP_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_14.p(), c"data".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_14.live()
                    },
                ) = offset_of!(JSRegExp, data_) as i32;
            }
            {
                rt::temp!(t_15, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::JS_TYPED_ARRAY_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_15.p(), c"byte_length".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_15.live()
                    },
                ) = offset_of!(JSArrayBufferView, raw_byte_length_) as i32;
            }
            {
                rt::temp!(t_16, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::JS_TYPED_ARRAY_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_16.p(), c"byte_offset".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_16.live()
                    },
                ) = offset_of!(JSArrayBufferView, raw_byte_offset_) as i32;
            }
            {
                rt::temp!(t_17, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::JS_TYPED_ARRAY_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_17.p(), c"external_pointer".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_17.live()
                    },
                ) = offset_of!(JSTypedArray, external_pointer_) as i32;
            }
            {
                rt::temp!(t_18, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::JS_TYPED_ARRAY_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_18.p(), c"base_pointer".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_18.live()
                    },
                ) = offset_of!(JSTypedArray, base_pointer_) as i32;
            }
            {
                let mut string_type = instance_types::FIRST_STRING_TYPE;
                while string_type as i32 <= LAST_STRING_TYPE as i32 {
                    let instance_type = string_type;
                    {
                        rt::temp!(t_19, basic_string<i8>);
                        *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                            unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_33b21(
                                fields,
                                &raw const instance_type,
                            ),
                            {
                                <basic_string<i8>>::ctor_0(t_19.p(), c"length".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_19.live()
                            },
                        ) = offset_of!(crate::src::objects::string::String_, length_) as i32;
                    }
                    {
                        rt::temp!(t_20, basic_string<i8>);
                        *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                            unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_33b21(
                                fields,
                                &raw const instance_type,
                            ),
                            {
                                <basic_string<i8>>::ctor_0(t_20.p(), c"hash".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_20.live()
                            },
                        ) = offset_of!(crate::src::objects::string::String_, base.raw_hash_field_) as i32;
                    }
                    if IsExternalString_InstanceType(instance_type) {
                        {
                            rt::temp!(t_21, basic_string<i8>);
                            *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                                unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_33b21(
                                    fields,
                                    &raw const instance_type,
                                ),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_21.p(),
                                        c"resource".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_21.live()
                                },
                            ) = offset_of!(ExternalString, base.resource_) as i32;
                        }
                        {
                            rt::temp!(t_22, basic_string<i8>);
                            *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                                unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_33b21(
                                    fields,
                                    &raw const instance_type,
                                ),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_22.p(),
                                        c"resource_data".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_22.live()
                                },
                            ) = offset_of!(ExternalString, resource_data_) as i32;
                        }
                    }
                    string_type = string_type.wrapping_add(1);
                }
            }
            {
                rt::temp!(t_23, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::SLICED_ONE_BYTE_STRING_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_23.p(), c"parent".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_23.live()
                    },
                ) = offset_of!(SlicedString, parent_) as i32;
            }
            {
                rt::temp!(t_24, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::SLICED_ONE_BYTE_STRING_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_24.p(), c"offset".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_24.live()
                    },
                ) = offset_of!(SlicedString, offset_) as i32;
            }
            {
                rt::temp!(t_25, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::CONS_ONE_BYTE_STRING_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_25.p(), c"first".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_25.live()
                    },
                ) = offset_of!(ConsString, first_) as i32;
            }
            {
                rt::temp!(t_26, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::CONS_ONE_BYTE_STRING_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_26.p(), c"second".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_26.live()
                    },
                ) = offset_of!(ConsString, second_) as i32;
            }
            {
                rt::temp!(t_27, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::THIN_ONE_BYTE_STRING_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_27.p(), c"actual".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_27.live()
                    },
                ) = offset_of!(ThinString, actual_) as i32;
            }
            {
                rt::temp!(t_28, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::SEQ_ONE_BYTE_STRING_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_28.p(), c"chars".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_28.live()
                    },
                ) = size_of::<SeqOneByteString>() as i32;
            }
            {
                rt::temp!(t_29, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_29.p(), c"chars".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_29.live()
                    },
                ) = size_of::<SeqOneByteString>() as i32;
            }
            {
                rt::temp!(t_30, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::FREE_SPACE_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_30.p(), c"size_in_tagged".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_30.live()
                    },
                ) = offset_of!(FreeSpace, size_in_tagged_) as i32;
            }
            {
                rt::temp!(t_31, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::FREE_SPACE_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_31.p(), c"next".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_31.live()
                    },
                ) = offset_of!(FreeSpace, next_) as i32;
            }
            {
                rt::temp!(t_32, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::SHARED_FUNCTION_INFO_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_32.p(),
                            c"trusted_function_data".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_32.live()
                    },
                ) = offset_of!(SharedFunctionInfo, trusted_function_data_) as i32;
            }
            {
                rt::temp!(t_33, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::SHARED_FUNCTION_INFO_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_33.p(), c"length".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_33.live()
                    },
                ) = offset_of!(SharedFunctionInfo, length_) as i32;
            }
            {
                rt::temp!(t_34, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::SHARED_FUNCTION_INFO_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_34.p(),
                            c"formal_parameter_count".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_34.live()
                    },
                ) = offset_of!(SharedFunctionInfo, formal_parameter_count_) as i32;
            }
            {
                rt::temp!(t_35, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::SHARED_FUNCTION_INFO_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_35.p(), c"function_data".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_35.live()
                    },
                ) = offset_of!(SharedFunctionInfo, untrusted_function_data_) as i32;
            }
            {
                rt::temp!(t_36, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::SHARED_FUNCTION_INFO_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_36.p(), c"script".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_36.live()
                    },
                ) = offset_of!(SharedFunctionInfo, script_) as i32;
            }
            {
                rt::temp!(t_37, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::SHARED_FUNCTION_INFO_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_37.p(), c"unique_id".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_37.live()
                    },
                ) = offset_of!(SharedFunctionInfo, unique_id_) as i32;
            }
            {
                rt::temp!(t_38, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::SCRIPT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_38.p(), c"source".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_38.live()
                    },
                ) = offset_of!(Script, source_) as i32;
            }
            {
                rt::temp!(t_39, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::SCRIPT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_39.p(),
                            c"wasm_managed_native_module".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_39.live()
                    },
                ) = offset_of!(Script, eval_from_position_) as i32;
            }
            {
                rt::temp!(t_40, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::JS_PROMISE_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_40.p(),
                            c"reactions_or_result".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_40.live()
                    },
                ) = offset_of!(JSPromise, reactions_or_result_) as i32;
            }
            {
                rt::temp!(t_41, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::PROMISE_REACTION_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_41.p(), c"fulfill_handler".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_41.live()
                    },
                ) = offset_of!(PromiseReaction, fulfill_handler_) as i32;
            }
            {
                rt::temp!(t_42, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::PROMISE_REACTION_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_42.p(), c"reject_handler".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_42.live()
                    },
                ) = offset_of!(PromiseReaction, reject_handler_) as i32;
            }
            {
                rt::temp!(t_43, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::FEEDBACK_CELL_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_43.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_43.live()
                    },
                ) = offset_of!(FeedbackCell, value_) as i32;
            }
            {
                rt::temp!(t_44, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::FEEDBACK_VECTOR_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_44.p(), c"length".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_44.live()
                    },
                ) = offset_of!(FeedbackVector, length_) as i32;
            }
            {
                rt::temp!(t_45, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::FEEDBACK_VECTOR_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_45.p(), c"data".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_45.live()
                    },
                ) = FeedbackVector::kRawFeedbackSlotsOffset;
            }
            {
                rt::temp!(t_46, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::FIXED_ARRAY_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_46.p(), c"length".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_46.live()
                    },
                ) = offset_of!(FixedArray, base.base.length_) as i32;
            }
            {
                rt::temp!(t_47, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::FIXED_ARRAY_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_47.p(), c"data".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_47.live()
                    },
                ) = FixedArrayBase::kHeaderSize as i32;
            }
            {
                rt::temp!(t_48, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_48.p(), c"length".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_48.live()
                    },
                ) = offset_of!(WeakFixedArray, base.base.length_) as i32;
            }
            let mut context_type = instance_types::FIRST_CONTEXT_TYPE;
            while context_type as i32 <= instance_types::LAST_CONTEXT_TYPE as i32 {
                let instance_type = context_type;
                {
                    rt::temp!(t_49, basic_string<i8>);
                    *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                        unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_33b21(
                            fields,
                            &raw const instance_type,
                        ),
                        {
                            <basic_string<i8>>::ctor_0(t_49.p(), c"scope_info".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_49.live()
                        },
                    ) = Context::kScopeInfoOffset;
                }
                {
                    rt::temp!(t_50, basic_string<i8>);
                    *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                        unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_33b21(
                            fields,
                            &raw const instance_type,
                        ),
                        {
                            <basic_string<i8>>::ctor_0(t_50.p(), c"previous".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_50.live()
                        },
                    ) = Context::kPreviousOffset;
                }
                context_type = context_type.wrapping_add(1);
            }
            {
                rt::temp!(t_51, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::NATIVE_CONTEXT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_51.p(), c"microtask_queue".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_51.live()
                    },
                ) = NativeContext::kMicrotaskQueueOffset as i32;
            }
            {
                rt::temp!(t_52, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::SCOPE_INFO_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_52.p(), c"flags".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_52.live()
                    },
                ) = offset_of!(ScopeInfo, flags_) as i32;
            }
            {
                rt::temp!(t_53, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::SCOPE_INFO_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_53.p(), c"parameter_count".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_53.live()
                    },
                ) = offset_of!(ScopeInfo, parameter_count_) as i32;
            }
            {
                rt::temp!(t_54, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::SCOPE_INFO_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_54.p(),
                            c"context_local_count".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_54.live()
                    },
                ) = offset_of!(ScopeInfo, context_local_count_) as i32;
            }
            {
                rt::temp!(t_55, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::CLASS_BOILERPLATE_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_55.p(),
                            c"instance_properties_template".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_55.live()
                    },
                ) = offset_of!(ClassBoilerplate, instance_properties_template_) as i32;
            }
            {
                rt::temp!(t_56, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::JS_SEGMENTS_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_56.p(),
                            c"icu_iterator_with_text".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_56.live()
                    },
                ) = offset_of!(JSSegments, icu_iterator_with_text_) as i32;
            }
            {
                rt::temp!(t_57, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_CONTINUATION_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_57.p(), c"stack_obj".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_57.live()
                    },
                ) = offset_of!(WasmContinuationObject, stack_obj_) as i32;
            }
            {
                rt::temp!(t_58, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_FUNC_REF_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_58.p(), c"trusted_internal".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_58.live()
                    },
                ) = offset_of!(WasmFuncRef, trusted_internal_) as i32;
            }
            {
                rt::temp!(t_59, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_GLOBAL_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_59.p(), c"buffer".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_59.live()
                    },
                ) = offset_of!(WasmGlobalObject, buffer_) as i32;
            }
            {
                rt::temp!(t_60, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_GLOBAL_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_60.p(), c"raw_type".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_60.live()
                    },
                ) = offset_of!(WasmGlobalObject, raw_type_) as i32;
            }
            {
                rt::temp!(t_61, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_INSTANCE_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_61.p(), c"module_object".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_61.live()
                    },
                ) = offset_of!(WasmInstanceObject, module_object_) as i32;
            }
            {
                rt::temp!(t_62, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_INSTANCE_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_62.p(), c"trusted_data".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_62.live()
                    },
                ) = offset_of!(WasmInstanceObject, trusted_data_) as i32;
            }
            {
                rt::temp!(t_63, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_MEMORY_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_63.p(), c"array_buffer".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_63.live()
                    },
                ) = offset_of!(WasmMemoryObject, array_buffer_) as i32;
            }
            {
                rt::temp!(t_64, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_MEMORY_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_64.p(), c"instances".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_64.live()
                    },
                ) = offset_of!(WasmMemoryObject, instances_) as i32;
            }
            {
                rt::temp!(t_65, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_MEMORY_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_65.p(),
                            c"managed_backing_store".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_65.live()
                    },
                ) = offset_of!(WasmMemoryObject, managed_backing_store_) as i32;
            }
            {
                rt::temp!(t_66, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_MODULE_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_66.p(),
                            c"managed_native_module".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_66.live()
                    },
                ) = offset_of!(WasmModuleObject, managed_native_module_) as i32;
            }
            {
                rt::temp!(t_67, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_MODULE_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_67.p(), c"script".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_67.live()
                    },
                ) = offset_of!(WasmModuleObject, script_) as i32;
            }
            {
                rt::temp!(t_68, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_RESUME_DATA_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_68.p(), c"trusted_suspender".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_68.live()
                    },
                ) = offset_of!(WasmResumeData, trusted_suspender_) as i32;
            }
            {
                rt::temp!(t_69, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_STACK_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_69.p(), c"stack".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_69.live()
                    },
                ) = offset_of!(WasmStackObject, stack_) as i32;
            }
            {
                rt::temp!(t_70, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_TABLE_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_70.p(), c"current_length".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_70.live()
                    },
                ) = offset_of!(WasmTableObject, current_length_) as i32;
            }
            {
                rt::temp!(t_71, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_TABLE_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_71.p(), c"entries".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_71.live()
                    },
                ) = offset_of!(WasmTableObject, entries_) as i32;
            }
            {
                rt::temp!(t_72, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_TABLE_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_72.p(), c"maximum_length".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_72.live()
                    },
                ) = offset_of!(WasmTableObject, maximum_length_) as i32;
            }
            {
                rt::temp!(t_73, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_TABLE_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_73.p(), c"raw_type".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_73.live()
                    },
                ) = offset_of!(WasmTableObject, raw_type_) as i32;
            }
            {
                rt::temp!(t_74, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_TABLE_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_74.p(), c"trusted_data".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_74.live()
                    },
                ) = offset_of!(WasmTableObject, trusted_data_) as i32;
            }
            {
                rt::temp!(t_75, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_TABLE_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_75.p(),
                            c"trusted_dispatch_table".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_75.live()
                    },
                ) = offset_of!(WasmTableObject, trusted_dispatch_table_) as i32;
            }
            {
                rt::temp!(t_76, basic_string<i8>);
                *unordered_map_string_i32::__Cr_op_index_string_ref_53ee8(
                    unordered_map_InstanceType_fa78::__Cr_op_index_InstanceType_ref_57962(
                        fields,
                        &mut instance_types::WASM_TAG_OBJECT_TYPE,
                    ),
                    {
                        <basic_string<i8>>::ctor_0(t_76.p(), c"tag".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_76.live()
                    },
                ) = offset_of!(WasmTagObject, tag_) as i32;
            }
        }
        fields
    }
}

/// This mechanism is currently very crude and needs to be manually maintained
/// and extended (e.g. when adding a js test for the sandbox). In the future,
/// it would be nice to somehow automatically generate this map from the
/// object definitions and also support the class inheritance hierarchy.
pub static SandboxTesting_GetFieldOffsetMap_g_known_fields: rt::Global<
    LeakyObject<unordered_map_InstanceType_fa78, 40>,
> = rt::Global::zeroed();

pub static SandboxTesting_GetFieldOffsetMap_g_known_fields_guard: rt::StaticGuard = rt::StaticGuard::new();

impl SandboxTesting {
    pub unsafe fn GetFieldOffset(
        isolate_for_errors: *mut Isolate,
        instance_type: InstanceType,
        field_name: *const basic_string<i8>,
    ) -> __Cr_optional_15d95<i32> {
        let all_fields = Self::GetFieldOffsetMap();
        let fields_it = unordered_map_InstanceType_fa78::find_InstanceType_ref(all_fields, &raw const instance_type);
        if __Cr_op_eq_T_T_95895::<InstanceType, unordered_map_string_i32>(
            fields_it,
            unordered_map_InstanceType_fa78::end(all_fields),
        ) {
            rt::local!(error, ostringstream);
            ostringstream::ctor(error);
            let _error = rt::guard(error);
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(error as *mut ostream, c"Unknown object type \"".as_ptr()),
                        {
                            ToString(t_1.p(), instance_type);
                            t_1.live()
                        },
                    ),
                    c"\". If needed, add it in SandboxTesting::GetFieldOffsetMap".as_ptr(),
                );
            }
            ThrowTypeError(isolate_for_errors, ostringstream::view(error));
            return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
        }
        let obj_fields = &raw mut (*fields_it.op_arrow()).second;
        let offset_it = unordered_map_string_i32::__Cr_find_string_ref_58c91(obj_fields, field_name);
        if __Cr_op_eq_T_T_95895::<basic_string<i8>, i32>(offset_it, unordered_map_string_i32::end(obj_fields)) {
            rt::local!(error, ostringstream);
            ostringstream::ctor(error);
            let _error_2 = rt::guard(error);
            {
                rt::temp!(t_2, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(error as *mut ostream, c"Unknown field \"".as_ptr()),
                                field_name,
                            ),
                            c"\" of instance type ".as_ptr(),
                        ),
                        {
                            ToString(t_2.p(), instance_type);
                            t_2.live()
                        },
                    ),
                    c". If needed, add it in SandboxTesting::GetFieldOffsetMap".as_ptr(),
                );
            }
            ThrowTypeError(isolate_for_errors, ostringstream::view(error));
            return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
        }
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd((*offset_it.op_arrow()).second)
    }
}

/// Infrastructure for testing the security properties of the sandbox.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTesting {
    pub _empty: u8,
}

/// The different sandbox testing modes.
pub type SandboxTesting_Mode = i32;
pub mod sandbox_testing_mode {
    /// Sandbox testing mode is not active.
    pub const kDisabled: i32 = 0;
    /// Mode for testing the sandbox.
    ///
    /// This will enable the crash filter and install the memory corruption API
    /// (if enabled at compile time). If a harmless crash is detected, the
    /// process is terminated with exist status zero. This is useful so that
    /// tests pass if they for example fail a CHECK.
    pub const kForTesting: i32 = 1;
    /// Mode for fuzzing the sandbox.
    ///
    /// Similar to kForTesting, but if a harmless crash is detected, the process
    /// is terminated with a non-zero exit status so fuzzers can determine that
    /// execution terminated prematurely.
    pub const kForFuzzing: i32 = 2;
}

/// The different types of memory accesses. Used when classifying access
/// violations in the crash filter and for registering "safe" memory regions
/// via RegisterSafeMemoryRegion.
pub type SandboxTesting_MemoryAccessType = i32;
pub mod sandbox_testing_memory_access_type {
    pub const kRead: i32 = 1 << 0;
    pub const kWrite: i32 = 1 << 1;
    pub const kExecute: i32 = 1 << 2;
}

impl SandboxTesting {
    /// The current sandbox testing mode.
    #[inline]
    pub unsafe fn mode() -> SandboxTesting_Mode { *SandboxTesting_mode_.p() }
}
