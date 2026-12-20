// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/v8.cc, src/init/v8.h
// What libv8.so has in another form than src/init/v8.rs, or alone.

use super::*;
use crate::include::v8_platform::{PageAllocatorVtable, PlatformVtable, VirtualAddressSpaceVtable};

pub static ALLOCATE_CRASH_KEY_CALLBACK: rt::Global<Option<unsafe extern "C" fn(*const i8, i32) -> *mut rt::c_void>> =
    rt::Global::new(None);

pub static SET_CRASH_KEY_CALLBACK: rt::Global<Option<unsafe extern "C" fn(*mut rt::c_void, string_view)>> =
    rt::Global::new(None);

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
        if V8_FLAGS.freeze_flags_after_init.to_value() {
            FlagList::freeze_flags();
        }
        // Verify the abort mode was not changed by flag implications.
        if V8_FLAGS.trace_turbo.to_value() {
            // Create an empty file shared by the process (e.g. the wasm engine).
            {
                rt::temp!(t, string);
                rt::temp!(t_2, ofstream);
                ofstream::construct_with_c_str(
                    t_2.p(),
                    string::c_str_i8({
                        Isolate::get_turbo_cfg_file_name(t.p(), ptr::null_mut());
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
            !V8_FLAGS.interpreted_frames_native_stack.to_value() || !V8_FLAGS.jitless.to_value(),
            c"!v8_flags.interpreted_frames_native_stack || !v8_flags.jitless"
        );
        OS::initialize(V8_FLAGS.gc_fake_mmap.to_value());
        if V8_FLAGS.random_seed.to_value() != 0 {
            let object = get_platform_page_allocator();
            ((**(object as *const *const PageAllocatorVtable)).set_random_mmap_seed)(
                object,
                V8_FLAGS.random_seed.to_value() as isize,
            );
            let object_2 = get_platform_virtual_address_space();
            ((**(object_2 as *const *const VirtualAddressSpaceVtable)).set_random_seed)(
                object_2,
                V8_FLAGS.random_seed.to_value() as isize,
            );
        }
        if V8_FLAGS.print_flag_values.to_value() {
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
        let _cmp = cmp_eq_impl_usize(SANDBOX_SIZE, Sandbox::size(Sandbox::current()));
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
        ExternalReferenceTable::initialize_once_per_isolate_group(IsolateGroup::external_ref_table(
            IsolateGroup::current(),
        ));
        advance_startup_state(V8StartupState::V8Initialized);
    }

    pub unsafe fn set_crash_key_callbacks(
        allocate_callback: Option<unsafe extern "C" fn(*const i8, i32) -> *mut rt::c_void>,
        set_callback: Option<unsafe extern "C" fn(*mut rt::c_void, string_view)>,
    ) {
        check_eq_4!(
            allocate_callback.is_some(),
            set_callback.is_some(),
            c"allocate_callback != nullptr == set_callback != nullptr"
        );
        *ALLOCATE_CRASH_KEY_CALLBACK.p() = allocate_callback;
        *SET_CRASH_KEY_CALLBACK.p() = set_callback;
    }
}

impl Platform {
    /// Default implementation of current wall-clock time in milliseconds
    /// since epoch. Useful for implementing |current_clock_time_millis| if
    /// nothing special needed.
    pub unsafe fn system_clock_time_millis() -> f64 { OS::time_current_millis() }
}

pub unsafe fn platform_system_clock_time_millis_for_cxx() -> usize {
    let r = Platform::system_clock_time_millis();
    r.to_bits() as usize
}

pub unsafe fn sandbox_hardware_support_initialize_before_thread_creation_for_cxx() -> usize {
    SandboxHardwareSupport::initialize_before_thread_creation();
    0
}

impl SandboxHardwareSupport {
    /// Initialize sandbox hardware support. This needs to be called before
    /// creating any thread that might access sandbox memory since it sets up
    /// hardware permissions to the memory that will be inherited on clone.
    pub unsafe fn initialize_before_thread_creation() {}
}
