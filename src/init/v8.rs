// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/v8.cc, src/init/v8.h

use crate::include::v8_callbacks::{CrashKeySize, OOMDetails};
use crate::include::v8_internal::SANDBOX_SIZE;
use crate::include::v8_platform::Platform;
use crate::include::v8_sandbox::SandboxHardwareSupport;
use crate::include::v8_snapshot::StartupData;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicV8StartupState, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::fstream::ofstream;
use crate::lib::ios::ios_base;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::RegisteredExtension;
use crate::src::base::abort_mode::{AbortMode, G_ABORT_MODE};
use crate::src::base::atomicops::{relaxed_load_isize, relaxed_store_isize};
use crate::src::base::logging::{check, check_2, check_eq, check_not_null, fatal, set_print_stack_trace, v8_fatal};
use crate::src::base::once::call_once;
use crate::src::base::platform::platform::OS;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::codegen::interface_descriptors::CallDescriptors;
use crate::src::common::code_memory_access::ThreadIsolation;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagList, FlagValues, V8_FLAGS};
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::objects::elements::ElementsAccessor;
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::sandbox::testing::{SandboxTesting, SandboxTestingMode};
use crate::src::snapshot::snapshot::set_snapshot_from_file_plain;
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::allocation::{get_platform_page_allocator, get_platform_virtual_address_space};
use crate::src::wasm::wasm_engine::WasmEngine;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8 {
    pub _empty: u8,
}

pub static V8_PLATFORM: rt::Global<Ptr<Platform>> = rt::Global::new(Ptr::null());

pub static NO_OOM_DETAILS: rt::Const<OOMDetails> = rt::Const::new(rt::zeroed());

pub static HEAP_OOM: rt::Const<OOMDetails> = rt::Const::new(OOMDetails { is_heap_oom: true, detail: Ptr::null() });

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum V8StartupState {
    Idle,
    PlatformInitializing,
    PlatformInitialized,
    V8Initializing,
    V8Initialized,
    V8Disposing,
    V8Disposed,
    PlatformDisposing,
    PlatformDisposed,
}

impl V8StartupState {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Idle as i32 || number > Self::PlatformDisposed as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static V8_STARTUP_STATE: rt::Global<AtomicV8StartupState> = rt::Global::zeroed();

#[cfg(not(feature = "libv8.so"))]
pub static ALLOCATE_CRASH_KEY_CALLBACK: rt::Global<Option<unsafe fn(*const i8, i32) -> *mut rt::c_void>> =
    rt::Global::new(None);

#[cfg(not(feature = "libv8.so"))]
pub static SET_CRASH_KEY_CALLBACK: rt::Global<Option<unsafe fn(*mut rt::c_void, string_view)>> = rt::Global::new(None);

pub unsafe fn advance_startup_state(expected_next_state: V8StartupState) {
    let mut current_state =
        AtomicBaseFalse::<V8StartupState, __cxx_atomic_base_impl<V8StartupState>>::to_value(&*V8_STARTUP_STATE.p());
    let _cmp = !matches!(current_state, V8StartupState::PlatformDisposed);
    rt::check!(_cmp, v8_fatal, c"current_state != V8StartupState::kPlatformDisposed");
    let next_state = V8StartupState::from_raw((current_state as i32).wrapping_add(1));
    if next_state != expected_next_state {
        // Ensure the following order:
        // v8::V8::initialize_platform(platform);
        // v8::V8::Initialize();
        // v8::Isolate* isolate = v8::Isolate::New(...);
        // ...
        // isolate->Dispose();
        // v8::V8::Dispose();
        // v8::V8::dispose_platform();
        v8_fatal(
            c"Wrong initialization order: from %d to %d, expected to %d!".p(),
            rt::va!(current_state as i32, next_state as i32, expected_next_state as i32),
        );
    }
    if !AtomicBaseFalse::<V8StartupState, __cxx_atomic_base_impl<V8StartupState>>::compare_exchange_strong(
        &*V8_STARTUP_STATE.p(),
        current_state.p(),
        next_state,
        MEMORY_ORDER_SEQ_CST,
    ) {
        v8_fatal(
            c"Multiple threads are initializating V8 in the wrong order: expected %d got %d!".p(),
            rt::va!(
                current_state as i32,
                AtomicBaseFalse::<V8StartupState, __cxx_atomic_base_impl<V8StartupState>>::load(
                    &*V8_STARTUP_STATE.p(),
                    MEMORY_ORDER_SEQ_CST
                ) as i32
            ),
        );
    }
}

pub static INIT_SNAPSHOT_ONCE: rt::Global<atomic<u8, __atomic_base<u8>>> = rt::Global::zeroed();

impl V8 {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn initialize_platform(platform: Ptr<Platform>) {
        advance_startup_state(V8StartupState::PlatformInitializing);
        check!((*V8_PLATFORM.p()).is_null(), c"!platform_");
        check_not_null!(platform, c"(platform) != nullptr");
        *V8_PLATFORM.p().m() = platform;
        set_print_stack_trace((*V8_PLATFORM.p()).dyn_get_stack_trace_printer());
        TracingCategoryObserver::set_up();
        // Initialization needs to happen on platform-level, as this sets up some
        // cppgc internals that are needed to allow gracefully failing during cppgc
        // platform setup.
        CppHeap::initialize_once_per_process();
        advance_startup_state(V8StartupState::PlatformInitialized);
    }

    pub unsafe fn initialize_platform_for_testing(platform: Ptr<Platform>) {
        if !matches!(
            AtomicBaseFalse::<V8StartupState, __cxx_atomic_base_impl<V8StartupState>>::to_value(&*V8_STARTUP_STATE.p()),
            V8StartupState::Idle
        ) {
            fatal!(c"The platform was initialized before. Note that running multiple tests in the same process is not supported.");
        }
        Self::initialize_platform(platform);
    }
}

pub unsafe fn choose_abort_mode() -> AbortMode {
    if FlagValues::SANDBOX_FUZZING.to_value() || V8_FLAGS.hole_fuzzing.to_value() {
        // In this mode, controlled crashes are harmless. Furthermore, DCHECK
        // failures should be ignored (and execution should continue past them) as
        // they may otherwise hide issues.
        return AbortMode::ExitWithFailureAndIgnoreDcheckFailures;
    }
    if V8_FLAGS.sandbox_testing.to_value() && !V8_FLAGS.run_as_sandbox_security_poc.to_value() {
        // Similar to the above case, but here we want to exit with a status
        // indicating success (e.g. zero on unix). This is useful for example for
        // sandbox regression tests, which should "pass" if they crash in a
        // controlled fashion (e.g. in a SBXCHECK).
        return AbortMode::ExitWithSuccessAndIgnoreDcheckFailures;
    }
    if V8_FLAGS.fuzzing.to_value()
        || V8_FLAGS.allow_natives_for_differential_fuzzing.to_value()
        || V8_FLAGS.run_as_security_poc.to_value()
        || V8_FLAGS.run_as_sandbox_security_poc.to_value()
    {
        // For fuzzing, we want to ignore certain types of crashes that are known
        // to be safe (no security impact), such as OOMs and similar issues.
        return AbortMode::ExitIfNoSecurityImpact;
    }
    if V8_FLAGS.hard_abort.to_value() {
        return AbortMode::ImmediateCrash;
    }
    AbortMode::Default
}

impl V8 {
    #[cfg(not(feature = "libv8.so"))]
    /// Global actions.
    pub unsafe fn initialize() {
        advance_startup_state(V8StartupState::V8Initializing);
        check_2!(*V8_PLATFORM.p(), c"platform_");
        SynchronizationPointSupport::initialize();
        // Setting `g_abort_mode` needs to happen before `enforce_flag_implications` so
        // it can apply to flag contradictions.
        *G_ABORT_MODE.p().m() = choose_abort_mode();
        FlagList::enforce_flag_implications();
        // Initialize the default FlagList::Hash.
        FlagList::hash();
        // Before initializing internals, freeze the flags such that further changes
        // are not allowed. Global initialization of the Isolate or the WasmEngine
        // already reads flags, so they should not be changed afterwards.
        if V8_FLAGS.freeze_flags_after_init.to_value() {
            FlagList::freeze_flags();
        }
        // Verify the abort mode was not changed by flag implications.
        rt::dcheck!(choose_abort_mode() == *G_ABORT_MODE.p());
        if V8_FLAGS.trace_turbo.to_value() {
            // Create an empty file shared by the process (e.g. the wasm engine).
            rt::object!(string, t = Isolate::get_turbo_cfg_file_name(Ptr::null()));
            rt::object!(t_2 = ofstream::construct_with_c_str(t.c_str(), ios_base::TRUNC));
        }
        // The --jitless and --interpreted-frames-native-stack flags are incompatible
        // since the latter requires code generation while the former prohibits code
        // generation.
        check!(
            !V8_FLAGS.interpreted_frames_native_stack.to_value() || !V8_FLAGS.jitless.to_value(),
            c"!v8_flags.interpreted_frames_native_stack || !v8_flags.jitless"
        );
        OS::initialize(V8_FLAGS.gc_fake_mmap.to_value());
        if V8_FLAGS.random_seed.to_value() != 0 {
            get_platform_page_allocator().set_random_mmap_seed(V8_FLAGS.random_seed.to_value() as isize);
            get_platform_virtual_address_space().set_random_seed(V8_FLAGS.random_seed.to_value() as isize);
        }
        if V8_FLAGS.print_flag_values.to_value() {
            FlagList::print_values();
        }
        // Fetch the ThreadIsolatedAllocator once since we need to keep the pointer in
        // protected memory.
        ThreadIsolation::initialize(Self::get_current_platform().dyn_get_thread_isolated_allocator());
        // If enabled, the sandbox must be initialized first.
        Sandbox::initialize_default_once_per_process(
            Self::get_current_platform(),
            get_platform_virtual_address_space(),
        );
        let _cmp = SANDBOX_SIZE == Sandbox::current().size();
        rt::check!(_cmp, v8_fatal, c"kSandboxSize == Sandbox::current()->size()");
        // Enable sandbox testing mode if requested.
        //
        // This will install the sandbox crash filter to ignore all crashes that do
        // not represent sandbox violations.
        //
        // Note: this should happen before the Wasm trap handler is installed, so that
        // the wasm trap handler is invoked first (and can handle Wasm OOB accesses),
        // then forwards all "real" crashes to the sandbox crash filter.
        if V8_FLAGS.sandbox_testing.to_value() || FlagValues::SANDBOX_FUZZING.to_value() {
            let mode: SandboxTestingMode = if V8_FLAGS.sandbox_testing.to_value() {
                SandboxTestingMode::ForTesting
            } else {
                SandboxTestingMode::ForFuzzing
            };
            SandboxTesting::enable(mode);
        }
        IsolateGroup::initialize_once_per_process();
        Isolate::initialize_once_per_process();
        CpuFeatures::probe(false);
        ElementsAccessor::initialize_once_per_process();
        Bootstrapper::initialize_once_per_process();
        CallDescriptors::initialize_once_per_process();
        WasmEngine::initialize_once_per_process();
        ExternalReferenceTable::initialize_once_per_isolate_group(IsolateGroup::current().external_ref_table());
        advance_startup_state(V8StartupState::V8Initialized);
    }

    pub unsafe fn dispose() {
        advance_startup_state(V8StartupState::V8Disposing);
        check_2!(*V8_PLATFORM.p(), c"platform_");
        WasmEngine::global_tear_down();
        CallDescriptors::tear_down();
        ElementsAccessor::tear_down();
        RegisteredExtension::unregister_all();
        FlagList::release_dynamic_allocations();
        IsolateGroup::tear_down_once_per_process();
        advance_startup_state(V8StartupState::V8Disposed);
    }

    pub unsafe fn dispose_platform() {
        advance_startup_state(V8StartupState::PlatformDisposing);
        check_2!(*V8_PLATFORM.p(), c"platform_");
        TracingCategoryObserver::tear_down();
        set_print_stack_trace(None);
        Sandbox::tear_down_default();
        *V8_PLATFORM.p().m() = Ptr::null();
        ThreadIsolation::tear_down();
        advance_startup_state(V8StartupState::PlatformDisposed);
    }

    pub unsafe fn get_current_platform() -> Ptr<Platform> {
        let platform = Ptr::new(relaxed_load_isize(V8_PLATFORM.p().raw() as *const isize) as usize as *mut Platform);
        rt::dcheck!(!platform.is_null());
        platform
    }

    pub unsafe fn set_platform_for_testing(platform: Ptr<Platform>) {
        relaxed_store_isize(V8_PLATFORM.p().raw() as *mut isize, platform.raw() as usize as isize);
    }

    pub unsafe fn set_snapshot_blob(snapshot_blob: Ptr<StartupData>) {
        call_once(INIT_SNAPSHOT_ONCE.p(), Some(set_snapshot_from_file_plain), snapshot_blob);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_crash_key_callbacks(
        allocate_callback: Option<unsafe fn(*const i8, i32) -> *mut rt::c_void>,
        set_callback: Option<unsafe fn(*mut rt::c_void, string_view)>,
    ) {
        check_eq!(
            allocate_callback.is_some(),
            set_callback.is_some(),
            c"allocate_callback != nullptr == set_callback != nullptr"
        );
        *ALLOCATE_CRASH_KEY_CALLBACK.p().m() = allocate_callback;
        *SET_CRASH_KEY_CALLBACK.p().m() = set_callback;
    }

    // DCHECK_EQ(allocate_crash_key_callback != nullptr, set_crash_key_callback != nullptr);
    pub unsafe fn has_crash_key_callbacks() -> bool { (*ALLOCATE_CRASH_KEY_CALLBACK.p()).is_some() }

    // DCHECK_NOT_NULL(allocate_crash_key_callback);
    pub unsafe fn allocate_crash_key(key: Ptr<i8>, size: CrashKeySize) -> Ptr<rt::c_void> {
        Ptr::new(rt::known(*ALLOCATE_CRASH_KEY_CALLBACK.p())(key.raw(), size as i32))
    }

    pub unsafe fn add_crash_key(key: Ptr<i8>, size: CrashKeySize, value: string_view) -> Ptr<rt::c_void> {
        let crash_key = Self::allocate_crash_key(key, size);
        Self::set_crash_key(crash_key, value);
        crash_key
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_crash_key(crash_key: Ptr<rt::c_void>, value: string_view) {
        if crash_key.is_null() {
            return;
        }
        rt::dcheck!((*SET_CRASH_KEY_CALLBACK.p()).is_some());
        rt::known(*SET_CRASH_KEY_CALLBACK.p())(crash_key.raw(), value);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Platform {
    pub unsafe fn system_clock_time_millis() -> f64 { OS::time_current_millis() }
}

#[cfg(not(feature = "libv8.so"))]
impl SandboxHardwareSupport {
    pub unsafe fn initialize_before_thread_creation() {}
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/init/v8.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
