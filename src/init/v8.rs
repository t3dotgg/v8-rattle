// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/v8.cc, src/init/v8.h

#[cfg(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
))]
use crate::src::snapshot::snapshot::SetSnapshotFromFile;
#[cfg(feature = "mksnapshot")]
use crate::src::snapshot::snapshot_empty::SetSnapshotFromFile;
#[cfg(not(any(
    feature = "mksnapshot",
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
use crate::src::snapshot::snapshot_external::SetSnapshotFromFile;
use crate::include::v8_callbacks::{CrashKeySize, OOMDetails};
use crate::include::v8_internal::kSandboxSize;
use crate::include::v8_platform::{PageAllocator_vtable, Platform, Platform_vtable, VirtualAddressSpace_vtable};
use crate::include::v8_sandbox::SandboxHardwareSupport;
use crate::include::v8_snapshot::StartupData;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr_atomic_d82f7, atomic_u8};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::fstream::ofstream;
use crate::lib::ios::ios_base;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::RegisteredExtension;
use crate::src::base::abort_mode::{AbortMode, abort_mode, g_abort_mode};
use crate::src::base::atomicops::{Relaxed_Load_isize, Relaxed_Store_isize};
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_usize_usize, SetPrintStackTrace, V8_Fatal, base_CmpNEImpl_T_T_425_301d5,
};
use crate::src::base::platform::platform::OS;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::codegen::interface_descriptors::CallDescriptors;
use crate::src::common::code_memory_access::ThreadIsolation;
use crate::src::copies::base::once::CallOnce_StartupData_ptr;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagList, FlagValues, v8_flags};
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::objects::elements::ElementsAccessor;
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::sandbox::testing::{SandboxTesting, SandboxTesting_Mode, sandbox_testing_mode};
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::allocation::{GetPlatformPageAllocator, GetPlatformVirtualAddressSpace};
use crate::src::wasm::wasm_engine::WasmEngine;

pub static V8_platform_: rt::Global<*mut Platform> = rt::Global::new(std::ptr::null_mut::<Platform>());

pub static V8_kNoOOMDetails: rt::Const<OOMDetails> = rt::Const::new(rt::zeroed());

pub static V8_kHeapOOM: rt::Const<OOMDetails> =
    rt::Const::new(OOMDetails { is_heap_oom: true, detail: std::ptr::null::<i8>() });

pub type V8StartupState = i32;
pub mod v8_startup_state {
    pub const kIdle: i32 = 0;
    pub const kPlatformInitializing: i32 = 1;
    pub const kPlatformInitialized: i32 = 2;
    pub const kV8Initializing: i32 = 3;
    pub const kV8Initialized: i32 = 4;
    pub const kV8Disposing: i32 = 5;
    pub const kV8Disposed: i32 = 6;
    pub const kPlatformDisposing: i32 = 7;
    pub const kPlatformDisposed: i32 = 8;
}

pub static v8_startup_state_: rt::Global<__Cr_atomic_d82f7<i32>> = rt::Global::zeroed();

pub static allocate_crash_key_callback_: rt::Global<Option<unsafe fn(*const i8, CrashKeySize) -> *mut rt::c_void>> =
    rt::Global::new(None);

pub static set_crash_key_callback_: rt::Global<
    Option<unsafe fn(*mut rt::c_void, basic_string_view<i8, char_traits_i8>)>,
> = rt::Global::new(None);

pub unsafe fn AdvanceStartupState(expected_next_state: V8StartupState) {
    let mut current_state = <__Cr___atomic_base_65f19<i32>>::to_V8StartupState(
        v8_startup_state_.p() as *const __Cr___atomic_base_65f19<i32>
    );
    let _cmp = base_CmpNEImpl_T_T_425_301d5(current_state, v8_startup_state::kPlatformDisposed);
    rt::check!(_cmp, V8_Fatal, c"current_state != V8StartupState::kPlatformDisposed");
    let next_state: V8StartupState = current_state.wrapping_add(1);
    if next_state != expected_next_state {
        // Ensure the following order:
        // v8::V8::InitializePlatform(platform);
        // v8::V8::Initialize();
        // v8::Isolate* isolate = v8::Isolate::New(...);
        // ...
        // isolate->Dispose();
        // v8::V8::Dispose();
        // v8::V8::DisposePlatform();
        V8_Fatal(
            c"Wrong initialization order: from %d to %d, expected to %d!".as_ptr(),
            rt::va!(current_state, next_state, expected_next_state),
        );
    }
    if !<__Cr___atomic_base_65f19<i32>>::compare_exchange_strong(
        v8_startup_state_.p() as *mut __Cr___atomic_base_65f19<i32>,
        &raw mut current_state,
        next_state,
        memory_order_seq_cst,
    ) {
        V8_Fatal(
            c"Multiple threads are initializating V8 in the wrong order: expected %d got %d!".as_ptr(),
            rt::va!(
                current_state,
                <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
                    v8_startup_state_.p() as *const __Cr___atomic_base_65f19<i32>,
                    memory_order_seq_cst
                )
            ),
        );
    }
}

pub static init_snapshot_once: rt::Global<atomic_u8> = rt::Global::zeroed();

impl V8 {
    pub unsafe fn InitializePlatform(platform: *mut Platform) {
        AdvanceStartupState(v8_startup_state::kPlatformInitializing);
        rt::check!((*V8_platform_.p()).is_null(), V8_Fatal, c"!platform_");
        rt::check!(!platform.is_null(), V8_Fatal, c"(platform) != nullptr");
        *V8_platform_.p() = platform;
        let this_1 = *V8_platform_.p();
        SetPrintStackTrace(((**(this_1 as *const *const Platform_vtable)).GetStackTracePrinter)(this_1));
        TracingCategoryObserver::SetUp();
        // Initialization needs to happen on platform-level, as this sets up some
        // cppgc internals that are needed to allow gracefully failing during cppgc
        // platform setup.
        CppHeap::InitializeOncePerProcess();
        AdvanceStartupState(v8_startup_state::kPlatformInitialized);
    }

    pub unsafe fn InitializePlatformForTesting(platform: *mut Platform) {
        if <__Cr___atomic_base_65f19<i32>>::to_V8StartupState(
            v8_startup_state_.p() as *const __Cr___atomic_base_65f19<i32>
        ) != v8_startup_state::kIdle
        {
            rt::fatal!(V8_Fatal, c"The platform was initialized before. Note that running multiple tests in the same process is not supported.");
        }
        Self::InitializePlatform(platform);
    }
}

pub unsafe fn ChooseAbortMode() -> AbortMode {
    if FlagValues::sandbox_fuzzing.to_bool() || (*v8_flags.p()).hole_fuzzing.to_bool() {
        // In this mode, controlled crashes are harmless. Furthermore, DCHECK
        // failures should be ignored (and execution should continue past them) as
        // they may otherwise hide issues.
        return abort_mode::kExitWithFailureAndIgnoreDcheckFailures;
    }
    if (*v8_flags.p()).sandbox_testing.to_bool() && !(*v8_flags.p()).run_as_sandbox_security_poc.to_bool() {
        // Similar to the above case, but here we want to exit with a status
        // indicating success (e.g. zero on unix). This is useful for example for
        // sandbox regression tests, which should "pass" if they crash in a
        // controlled fashion (e.g. in a SBXCHECK).
        return abort_mode::kExitWithSuccessAndIgnoreDcheckFailures;
    }
    if (*v8_flags.p()).fuzzing.to_bool()
        || (*v8_flags.p()).allow_natives_for_differential_fuzzing.to_bool()
        || (*v8_flags.p()).run_as_security_poc.to_bool()
        || (*v8_flags.p()).run_as_sandbox_security_poc.to_bool()
    {
        // For fuzzing, we want to ignore certain types of crashes that are known
        // to be safe (no security impact), such as OOMs and similar issues.
        return abort_mode::kExitIfNoSecurityImpact;
    }
    if (*v8_flags.p()).hard_abort.to_bool() {
        return abort_mode::kImmediateCrash;
    }
    abort_mode::kDefault
}

impl V8 {
    /// Global actions.
    pub unsafe fn Initialize() {
        AdvanceStartupState(v8_startup_state::kV8Initializing);
        rt::check!(!(*V8_platform_.p()).is_null(), V8_Fatal, c"platform_");
        SynchronizationPointSupport::Initialize();
        // Setting `g_abort_mode` needs to happen before `EnforceFlagImplications` so
        // it can apply to flag contradictions.
        *g_abort_mode.p() = ChooseAbortMode();
        FlagList::EnforceFlagImplications();
        // Initialize the default FlagList::Hash.
        FlagList::Hash();
        // Before initializing internals, freeze the flags such that further changes
        // are not allowed. Global initialization of the Isolate or the WasmEngine
        // already reads flags, so they should not be changed afterwards.
        if (*v8_flags.p()).freeze_flags_after_init.to_bool() {
            FlagList::FreezeFlags();
        }
        // Verify the abort mode was not changed by flag implications.
        if (*v8_flags.p()).trace_turbo.to_bool() {
            // Create an empty file shared by the process (e.g. the wasm engine).
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, ofstream);
                ofstream::ctor_i8_ptr(
                    t_1.p(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        Isolate::GetTurboCfgFileName(t_2.p(), std::ptr::null_mut::<Isolate>());
                        t_2.live()
                    }),
                    ios_base::trunc,
                );
                t_1.live();
            }
        }
        // The --jitless and --interpreted-frames-native-stack flags are incompatible
        // since the latter requires code generation while the former prohibits code
        // generation.
        rt::check!(
            !(*v8_flags.p()).interpreted_frames_native_stack.to_bool() || !(*v8_flags.p()).jitless.to_bool(),
            V8_Fatal,
            c"!v8_flags.interpreted_frames_native_stack || !v8_flags.jitless"
        );
        OS::Initialize((*v8_flags.p()).gc_fake_mmap.to_i8_ptr());
        if (*v8_flags.p()).random_seed.to_i32() != 0 {
            let this_3 = GetPlatformPageAllocator();
            ((**(this_3 as *const *const PageAllocator_vtable)).SetRandomMmapSeed)(
                this_3,
                (*v8_flags.p()).random_seed.to_i32() as isize,
            );
            let this_4 = GetPlatformVirtualAddressSpace();
            ((**(this_4 as *const *const VirtualAddressSpace_vtable)).SetRandomSeed)(
                this_4,
                (*v8_flags.p()).random_seed.to_i32() as isize,
            );
        }
        if (*v8_flags.p()).print_flag_values.to_bool() {
            FlagList::PrintValues();
        }
        // Fetch the ThreadIsolatedAllocator once since we need to keep the pointer in
        // protected memory.
        let this_5 = Self::GetCurrentPlatform();
        ThreadIsolation::Initialize(((**(this_5 as *const *const Platform_vtable)).GetThreadIsolatedAllocator)(this_5));
        // If enabled, the sandbox must be initialized first.
        Sandbox::InitializeDefaultOncePerProcess(Self::GetCurrentPlatform(), GetPlatformVirtualAddressSpace());
        let _cmp = CmpEQImpl_usize_usize(kSandboxSize, Sandbox::size(Sandbox::current()));
        rt::check!(_cmp, V8_Fatal, c"kSandboxSize == Sandbox::current()->size()");
        // Enable sandbox testing mode if requested.
        //
        // This will install the sandbox crash filter to ignore all crashes that do
        // not represent sandbox violations.
        //
        // Note: this should happen before the Wasm trap handler is installed, so that
        // the wasm trap handler is invoked first (and can handle Wasm OOB accesses),
        // then forwards all "real" crashes to the sandbox crash filter.
        if (*v8_flags.p()).sandbox_testing.to_bool() || FlagValues::sandbox_fuzzing.to_bool() {
            let mode: SandboxTesting_Mode = if (*v8_flags.p()).sandbox_testing.to_bool() {
                sandbox_testing_mode::kForTesting
            } else {
                sandbox_testing_mode::kForFuzzing
            };
            SandboxTesting::Enable(mode);
        }
        IsolateGroup::InitializeOncePerProcess();
        Isolate::InitializeOncePerProcess();
        CpuFeatures::Probe(false);
        ElementsAccessor::InitializeOncePerProcess();
        Bootstrapper::InitializeOncePerProcess();
        CallDescriptors::InitializeOncePerProcess();
        WasmEngine::InitializeOncePerProcess();
        ExternalReferenceTable::InitializeOncePerIsolateGroup(
            IsolateGroup::external_ref_table(IsolateGroup::current()),
        );
        AdvanceStartupState(v8_startup_state::kV8Initialized);
    }

    pub unsafe fn Dispose() {
        AdvanceStartupState(v8_startup_state::kV8Disposing);
        rt::check!(!(*V8_platform_.p()).is_null(), V8_Fatal, c"platform_");
        WasmEngine::GlobalTearDown();
        CallDescriptors::TearDown();
        ElementsAccessor::TearDown();
        RegisteredExtension::UnregisterAll();
        FlagList::ReleaseDynamicAllocations();
        IsolateGroup::TearDownOncePerProcess();
        AdvanceStartupState(v8_startup_state::kV8Disposed);
    }

    pub unsafe fn DisposePlatform() {
        AdvanceStartupState(v8_startup_state::kPlatformDisposing);
        rt::check!(!(*V8_platform_.p()).is_null(), V8_Fatal, c"platform_");
        TracingCategoryObserver::TearDown();
        SetPrintStackTrace(None);
        Sandbox::TearDownDefault();
        *V8_platform_.p() = std::ptr::null_mut::<Platform>();
        ThreadIsolation::TearDown();
        AdvanceStartupState(v8_startup_state::kPlatformDisposed);
    }

    pub unsafe fn GetCurrentPlatform() -> *mut Platform {
        let platform = Relaxed_Load_isize(V8_platform_.p() as *const isize) as usize as *mut Platform;
        platform
    }

    pub unsafe fn SetPlatformForTesting(platform: *mut Platform) {
        Relaxed_Store_isize(V8_platform_.p() as *mut isize, platform as usize as isize);
    }

    pub unsafe fn SetSnapshotBlob(snapshot_blob: *mut StartupData) {
        CallOnce_StartupData_ptr(init_snapshot_once.p(), Some(SetSnapshotFromFile), snapshot_blob);
    }

    pub unsafe fn SetCrashKeyCallbacks(
        allocate_callback: Option<unsafe fn(*const i8, CrashKeySize) -> *mut rt::c_void>,
        set_callback: Option<unsafe fn(*mut rt::c_void, basic_string_view<i8, char_traits_i8>)>,
    ) {
        let _cmp = CmpEQImpl_bool_bool(!allocate_callback.is_none(), !set_callback.is_none());
        rt::check!(_cmp, V8_Fatal, c"allocate_callback != nullptr == set_callback != nullptr");
        *allocate_crash_key_callback_.p() = allocate_callback;
        *set_crash_key_callback_.p() = set_callback;
    }

    pub unsafe fn HasCrashKeyCallbacks() -> bool { !(*allocate_crash_key_callback_.p()).is_none() }

    pub unsafe fn AllocateCrashKey(key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        rt::known(*allocate_crash_key_callback_.p())(key, size)
    }

    pub unsafe fn AddCrashKey(
        key: *const i8,
        size: CrashKeySize,
        value: basic_string_view<i8, char_traits_i8>,
    ) -> *mut rt::c_void {
        let crash_key = Self::AllocateCrashKey(key, size);
        Self::SetCrashKey(crash_key, value);
        crash_key
    }

    pub unsafe fn SetCrashKey(crash_key: *mut rt::c_void, value: basic_string_view<i8, char_traits_i8>) {
        if crash_key.is_null() {
            return;
        }
        rt::known(*set_crash_key_callback_.p())(crash_key, value);
    }
}

impl Platform {
    pub unsafe fn SystemClockTimeMillis() -> f64 { OS::TimeCurrentMillis() }
}

impl SandboxHardwareSupport {
    pub unsafe fn InitializeBeforeThreadCreation() {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8 {
    pub _empty: u8,
}
