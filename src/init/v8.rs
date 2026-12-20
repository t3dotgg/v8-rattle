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
use crate::src::snapshot::snapshot::set_snapshot_from_file;
#[cfg(feature = "mksnapshot")]
use crate::src::snapshot::snapshot_empty::set_snapshot_from_file;
#[cfg(not(any(
    feature = "mksnapshot",
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
use crate::src::snapshot::snapshot_external::set_snapshot_from_file;
use crate::include::v8_callbacks::{CrashKeySize, OOMDetails};
use crate::include::v8_internal::SANDBOX_SIZE;
use crate::include::v8_platform::{PageAllocatorVtable, Platform, PlatformVtable, VirtualAddressSpaceVtable};
use crate::include::v8_sandbox::SandboxHardwareSupport;
use crate::include::v8_snapshot::StartupData;
use crate::lib::atomic::{AtomicBaseV8StartupState, AtomicU8, MEMORY_ORDER_SEQ_CST, atomic};
use crate::lib::fstream::basic_ofstream;
use crate::lib::ios::ios_base;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::RegisteredExtension;
use crate::src::base::abort_mode::{AbortMode, G_ABORT_MODE};
use crate::src::base::atomicops::{relaxed_load_isize, relaxed_store_isize};
use crate::src::base::logging::{
    check, check_2, check_eq_4, check_not_null, cmp_eq_impl_usize_2, fatal, set_print_stack_trace, v8_fatal,
};
use crate::src::base::once::call_once;
use crate::src::base::platform::platform::OS;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::codegen::interface_descriptors::CallDescriptors;
use crate::src::common::code_memory_access::ThreadIsolation;
use crate::src::copies::base::logging::cmp_ne_impl_v8_startup_state;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagList, FlagValues, V8_FLAGS};
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::objects::elements::ElementsAccessor;
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::sandbox::testing::{SandboxTesting, SandboxTestingMode};
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::allocation::{get_platform_page_allocator, get_platform_virtual_address_space};
use crate::src::wasm::wasm_engine::WasmEngine;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8 {
    pub _empty: u8,
}

pub static V8_PLATFORM: rt::Global<*mut Platform> = rt::Global::new(std::ptr::null_mut::<Platform>());

pub static NO_OOM_DETAILS: rt::Const<OOMDetails> = rt::Const::new(rt::zeroed());

pub static HEAP_OOM: rt::Const<OOMDetails> =
    rt::Const::new(OOMDetails { is_heap_oom: true, detail: std::ptr::null::<i8>() });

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
    pub const fn v8_startup_state(number: i32) -> Self {
        if !matches!(number, 0..=8) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static V8_STARTUP_STATE: rt::Global<atomic<V8StartupState, AtomicBaseV8StartupState>> = rt::Global::zeroed();

pub static ALLOCATE_CRASH_KEY_CALLBACK: rt::Global<Option<unsafe fn(*const i8, i32) -> *mut rt::c_void>> =
    rt::Global::new(None);

pub static SET_CRASH_KEY_CALLBACK: rt::Global<Option<unsafe fn(*mut rt::c_void, basic_string_view<i8, CharTraitsI8>)>> =
    rt::Global::new(None);

pub unsafe fn advance_startup_state(expected_next_state: V8StartupState) {
    let mut current_state =
        AtomicBaseV8StartupState::to_v8_startup_state(V8_STARTUP_STATE.p() as *const AtomicBaseV8StartupState);
    let _cmp = cmp_ne_impl_v8_startup_state(current_state, V8StartupState::PlatformDisposed);
    rt::check!(_cmp, v8_fatal, c"current_state != V8StartupState::kPlatformDisposed");
    let next_state = V8StartupState::v8_startup_state((current_state as i32).wrapping_add(1));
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
            c"Wrong initialization order: from %d to %d, expected to %d!".as_ptr(),
            rt::va!(current_state as i32, next_state as i32, expected_next_state as i32),
        );
    }
    if !AtomicBaseV8StartupState::compare_exchange_strong(
        V8_STARTUP_STATE.p() as *mut AtomicBaseV8StartupState,
        &raw mut current_state,
        next_state,
        MEMORY_ORDER_SEQ_CST,
    ) {
        fatal!(
            c"Multiple threads are initializating V8 in the wrong order: expected %d got %d!".as_ptr(),
            current_state as i32,
            AtomicBaseV8StartupState::load(
                V8_STARTUP_STATE.p() as *const AtomicBaseV8StartupState,
                MEMORY_ORDER_SEQ_CST
            ) as i32
        );
    }
}

pub static INIT_SNAPSHOT_ONCE: rt::Global<AtomicU8> = rt::Global::zeroed();

impl V8 {
    pub unsafe fn initialize_platform(platform: *mut Platform) {
        advance_startup_state(V8StartupState::PlatformInitializing);
        check!((*V8_PLATFORM.p()).is_null(), c"!platform_");
        check_not_null!(platform, c"(platform) != nullptr");
        *V8_PLATFORM.p() = platform;
        let object = *V8_PLATFORM.p();
        set_print_stack_trace(((**(object as *const *const PlatformVtable)).get_stack_trace_printer)(object));
        TracingCategoryObserver::set_up();
        // Initialization needs to happen on platform-level, as this sets up some
        // cppgc internals that are needed to allow gracefully failing during cppgc
        // platform setup.
        CppHeap::initialize_once_per_process();
        advance_startup_state(V8StartupState::PlatformInitialized);
    }

    pub unsafe fn initialize_platform_for_testing(platform: *mut Platform) {
        if !matches!(
            AtomicBaseV8StartupState::to_v8_startup_state(V8_STARTUP_STATE.p() as *const AtomicBaseV8StartupState),
            V8StartupState::Idle
        ) {
            fatal!(c"The platform was initialized before. Note that running multiple tests in the same process is not supported.");
        }
        Self::initialize_platform(platform);
    }
}

pub unsafe fn choose_abort_mode() -> AbortMode {
    if FlagValues::SANDBOX_FUZZING.to_bool() || (*V8_FLAGS.p()).hole_fuzzing.to_bool() {
        // In this mode, controlled crashes are harmless. Furthermore, DCHECK
        // failures should be ignored (and execution should continue past them) as
        // they may otherwise hide issues.
        return AbortMode::ExitWithFailureAndIgnoreDcheckFailures;
    }
    if (*V8_FLAGS.p()).sandbox_testing.to_bool() && !(*V8_FLAGS.p()).run_as_sandbox_security_poc.to_bool() {
        // Similar to the above case, but here we want to exit with a status
        // indicating success (e.g. zero on unix). This is useful for example for
        // sandbox regression tests, which should "pass" if they crash in a
        // controlled fashion (e.g. in a SBXCHECK).
        return AbortMode::ExitWithSuccessAndIgnoreDcheckFailures;
    }
    if (*V8_FLAGS.p()).fuzzing.to_bool()
        || (*V8_FLAGS.p()).allow_natives_for_differential_fuzzing.to_bool()
        || (*V8_FLAGS.p()).run_as_security_poc.to_bool()
        || (*V8_FLAGS.p()).run_as_sandbox_security_poc.to_bool()
    {
        // For fuzzing, we want to ignore certain types of crashes that are known
        // to be safe (no security impact), such as OOMs and similar issues.
        return AbortMode::ExitIfNoSecurityImpact;
    }
    if (*V8_FLAGS.p()).hard_abort.to_bool() {
        return AbortMode::ImmediateCrash;
    }
    AbortMode::Default
}

impl V8 {
    /// Global actions.
    pub unsafe fn initialize() {
        advance_startup_state(V8StartupState::V8Initializing);
        check_2!(*V8_PLATFORM.p(), c"platform_");
        SynchronizationPointSupport::initialize();
        // Setting `g_abort_mode` needs to happen before `enforce_flag_implications` so
        // it can apply to flag contradictions.
        *G_ABORT_MODE.p() = choose_abort_mode();
        FlagList::enforce_flag_implications();
        // Initialize the default FlagList::Hash.
        FlagList::hash();
        // Before initializing internals, freeze the flags such that further changes
        // are not allowed. Global initialization of the Isolate or the WasmEngine
        // already reads flags, so they should not be changed afterwards.
        if (*V8_FLAGS.p()).freeze_flags_after_init.to_bool() {
            FlagList::freeze_flags();
        }
        // Verify the abort mode was not changed by flag implications.
        if (*V8_FLAGS.p()).trace_turbo.to_bool() {
            // Create an empty file shared by the process (e.g. the wasm engine).
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_ofstream);
                basic_ofstream::construct_with_s(
                    t_2.p(),
                    <basic_string<i8>>::c_str({
                        Isolate::get_turbo_cfg_file_name(t.p(), std::ptr::null_mut::<Isolate>());
                        t.live()
                    }),
                    ios_base::TRUNC,
                );
                t_2.live();
            }
        }
        // The --jitless and --interpreted-frames-native-stack flags are incompatible
        // since the latter requires code generation while the former prohibits code
        // generation.
        check!(
            !(*V8_FLAGS.p()).interpreted_frames_native_stack.to_bool() || !(*V8_FLAGS.p()).jitless.to_bool(),
            c"!v8_flags.interpreted_frames_native_stack || !v8_flags.jitless"
        );
        OS::initialize((*V8_FLAGS.p()).gc_fake_mmap.to_str());
        if (*V8_FLAGS.p()).random_seed.to_i32() != 0 {
            let object = get_platform_page_allocator();
            ((**(object as *const *const PageAllocatorVtable)).set_random_mmap_seed)(
                object,
                (*V8_FLAGS.p()).random_seed.to_i32() as isize,
            );
            let object_2 = get_platform_virtual_address_space();
            ((**(object_2 as *const *const VirtualAddressSpaceVtable)).set_random_seed)(
                object_2,
                (*V8_FLAGS.p()).random_seed.to_i32() as isize,
            );
        }
        if (*V8_FLAGS.p()).print_flag_values.to_bool() {
            FlagList::print_values();
        }
        // Fetch the ThreadIsolatedAllocator once since we need to keep the pointer in
        // protected memory.
        let object = Self::get_current_platform();
        ThreadIsolation::initialize(((**(object as *const *const PlatformVtable)).get_thread_isolated_allocator)(
            object,
        ));
        // If enabled, the sandbox must be initialized first.
        Sandbox::initialize_default_once_per_process(
            Self::get_current_platform(),
            get_platform_virtual_address_space(),
        );
        let _cmp = cmp_eq_impl_usize_2(SANDBOX_SIZE, Sandbox::size(Sandbox::current()));
        rt::check!(_cmp, v8_fatal, c"kSandboxSize == Sandbox::current()->size()");
        // Enable sandbox testing mode if requested.
        //
        // This will install the sandbox crash filter to ignore all crashes that do
        // not represent sandbox violations.
        //
        // Note: this should happen before the Wasm trap handler is installed, so that
        // the wasm trap handler is invoked first (and can handle Wasm OOB accesses),
        // then forwards all "real" crashes to the sandbox crash filter.
        if (*V8_FLAGS.p()).sandbox_testing.to_bool() || FlagValues::SANDBOX_FUZZING.to_bool() {
            let mode: SandboxTestingMode = if (*V8_FLAGS.p()).sandbox_testing.to_bool() {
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
        ExternalReferenceTable::initialize_once_per_isolate_group(IsolateGroup::external_ref_table(
            IsolateGroup::current(),
        ));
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
        *V8_PLATFORM.p() = std::ptr::null_mut::<Platform>();
        ThreadIsolation::tear_down();
        advance_startup_state(V8StartupState::PlatformDisposed);
    }

    pub unsafe fn get_current_platform() -> *mut Platform {
        let platform = relaxed_load_isize(V8_PLATFORM.p() as *const isize) as usize as *mut Platform;
        platform
    }

    pub unsafe fn set_platform_for_testing(platform: *mut Platform) {
        relaxed_store_isize(V8_PLATFORM.p() as *mut isize, platform as usize as isize);
    }

    pub unsafe fn set_snapshot_blob(snapshot_blob: *mut StartupData) {
        call_once::<StartupData>(INIT_SNAPSHOT_ONCE.p(), Some(set_snapshot_from_file), snapshot_blob);
    }

    pub unsafe fn set_crash_key_callbacks(
        allocate_callback: Option<unsafe fn(*const i8, i32) -> *mut rt::c_void>,
        set_callback: Option<unsafe fn(*mut rt::c_void, basic_string_view<i8, CharTraitsI8>)>,
    ) {
        check_eq_4!(
            !allocate_callback.is_none(),
            !set_callback.is_none(),
            c"allocate_callback != nullptr == set_callback != nullptr"
        );
        *ALLOCATE_CRASH_KEY_CALLBACK.p() = allocate_callback;
        *SET_CRASH_KEY_CALLBACK.p() = set_callback;
    }

    pub unsafe fn has_crash_key_callbacks() -> bool { !(*ALLOCATE_CRASH_KEY_CALLBACK.p()).is_none() }

    pub unsafe fn allocate_crash_key(key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        rt::known(*ALLOCATE_CRASH_KEY_CALLBACK.p())(key, size as i32)
    }

    pub unsafe fn add_crash_key(
        key: *const i8,
        size: CrashKeySize,
        value: basic_string_view<i8, CharTraitsI8>,
    ) -> *mut rt::c_void {
        let crash_key = Self::allocate_crash_key(key, size);
        Self::set_crash_key(crash_key, value);
        crash_key
    }

    pub unsafe fn set_crash_key(crash_key: *mut rt::c_void, value: basic_string_view<i8, CharTraitsI8>) {
        if crash_key.is_null() {
            return;
        }
        rt::known(*SET_CRASH_KEY_CALLBACK.p())(crash_key, value);
    }
}

impl Platform {
    pub unsafe fn system_clock_time_millis() -> f64 { OS::time_current_millis() }
}

impl SandboxHardwareSupport {
    pub unsafe fn initialize_before_thread_creation() {}
}
