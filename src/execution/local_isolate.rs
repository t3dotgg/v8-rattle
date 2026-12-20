// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/local-isolate-inl.h, src/execution/local-isolate.cc, src/execution/local-isolate.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::v8_internal::KB;
use crate::include::v8_platform::{Allocator, AllocatorVtable};
use crate::include::v8_snapshot::StartupData;
use crate::lib::memory::{UniquePtrLocalLogger, UniquePtrPersistentHandles};
use crate::lib::optional::OptionalMutexGuard;
use crate::lib::string::basic_string;
use crate::src::ast::ast_value_factory::AstStringConstants;
use crate::src::base::logging::unreachable;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::platform::StackSlot;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::bigint::bigint::{Platform, Processor};
use crate::src::common::globals::ThreadKind;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::Call_2;
use crate::src::execution::isolate;
use crate::src::execution::isolate::{
    AsIsolate, AsLocalIsolate, BigintProcessor, DefaultLocale, Factory, ForSandbox, GetAndIncNextUniqueSfiId, Heap,
    Isolate, Root, StackLimitCheck,
};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle;
use crate::src::heap::base::stack::{SetMarkerAndCallback, SetMarkerForBackgroundThreadAndCallback_2, Stack};
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::{
    ExecuteBackgroundThreadWhileParkedClosure, ExecuteMainThreadWhileParkedClosure, LocalHeap,
};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::logging::local_logger::LocalLogger;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::objects::Object;
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::external_entity_table::ExternalEntityTableSpace;
use crate::src::sandbox::js_dispatch_table::{JSDispatchEntry, JSDispatchTable};
use crate::src::utils::utils::get_current_stack_position;
use crate::src::zone::accounting_allocator::AccountingAllocator;

/// HiddenLocalFactory parallels Isolate's HiddenFactory
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HiddenLocalFactory {
    pub base: LocalFactory,
}

impl HiddenLocalFactory {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: *mut Isolate) {
        LocalFactory::construct(this as *mut LocalFactory, p1);
    }
}

/// And Isolate-like class that can be passed in to templated methods that need
/// an isolate syntactically, but are usable off-thread.
///
/// This class holds an LocalFactory, but is otherwise effectively a stub
/// implementation of an Isolate. In particular, it doesn't allow throwing
/// exceptions, and hard crashes if you try.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalIsolate {
    pub base: HiddenLocalFactory,
    pub heap: LocalHeap,
    /// TODO(leszeks): Extract out the fields of the Isolate we want and store
    /// those instead of the whole thing.
    pub isolate: *mut Isolate,
    pub logger: UniquePtrLocalLogger,
    pub thread_id: ThreadId,
    pub stack_limit: usize,
    pub bigint_processor: *mut Processor,
    pub default_locale: basic_string<i8>,
}

impl LocalIsolate {
    #[inline]
    pub unsafe fn is_main_thread(this: *const Self) -> bool { LocalHeap::is_main_thread(Self::heap_const(this)) }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut LocalHeap { &raw mut (*this).heap }

    #[inline]
    pub unsafe fn heap_const(this: *const Self) -> *const LocalHeap { &raw const (*this).heap }

    #[inline]
    pub unsafe fn fuzzer_rng(this: *const Self) -> *mut RandomNumberGenerator { Isolate::fuzzer_rng((*this).isolate) }

    #[inline]
    pub unsafe fn string_table(this: *const Self) -> *mut StringTable { Isolate::string_table((*this).isolate) }

    #[inline]
    pub unsafe fn internalized_string_access(this: *mut Self) -> *mut Mutex {
        Isolate::internalized_string_access((*this).isolate)
    }

    #[inline]
    pub unsafe fn shared_function_info_access(this: *mut Self) -> *mut Mutex {
        Isolate::shared_function_info_access((*this).isolate)
    }

    #[inline]
    pub unsafe fn ast_string_constants(this: *mut Self) -> *const AstStringConstants {
        Isolate::ast_string_constants((*this).isolate)
    }

    #[inline]
    pub unsafe fn lazy_compile_dispatcher(this: *mut Self) -> *mut LazyCompileDispatcher {
        Isolate::lazy_compile_dispatcher((*this).isolate)
    }

    #[inline]
    pub unsafe fn main_thread_logger(this: *mut Self) -> *mut V8FileLogger {
        // TODO(leszeks): This is needed for logging in ParseInfo. Figure out a way
        // to use the LocalLogger for this instead.
        Isolate::v8_file_logger((*this).isolate)
    }

    #[inline]
    pub unsafe fn is_precise_binary_code_coverage(this: *const Self) -> bool {
        Isolate::is_precise_binary_code_coverage((*this).isolate)
    }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut LocalFactory {
        // Upcast to the privately inherited base-class using c-style casts to avoid
        // undefined behavior (as static_cast cannot cast across private bases).
        this as *mut LocalFactory
    }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut AccountingAllocator { Isolate::allocator((*this).isolate) }

    #[inline]
    pub unsafe fn throw(this: *mut Self, exception: TaggedObject) { unreachable!() }

    #[inline]
    pub unsafe fn fatal_process_out_of_heap_memory(this: *mut Self, location: *const i8) -> ! { unreachable!() }

    #[inline]
    pub unsafe fn js_dispatch_table(this: *const Self) -> *mut JSDispatchTable {
        Isolate::js_dispatch_table((*this).isolate)
    }

    #[inline]
    pub unsafe fn get_and_inc_next_unique_sfi_id(this: *mut Self) -> u32 {
        Isolate::get_and_inc_next_unique_sfi_id((*this).isolate)
    }

    /// TODO(cbruni): rename this back to logger() once the V8FileLogger
    /// refactoring is completed.
    #[inline]
    pub unsafe fn v8_file_logger(this: *const Self) -> *mut LocalLogger { (*this).logger.get() }

    #[inline]
    pub unsafe fn stack_limit(this: *const Self) -> usize { (*this).stack_limit }

    #[inline]
    pub unsafe fn runtime_call_stats(this: *const Self) -> *mut RuntimeCallStats {
        std::ptr::null_mut::<RuntimeCallStats>()
    }

    #[inline]
    pub unsafe fn bigint_processor(this: *mut Self) -> *mut Processor {
        if (*this).bigint_processor.is_null() {
            Self::initialize_bigint_processor(this);
        }
        (*this).bigint_processor
    }

    #[inline]
    pub unsafe fn get_js_dispatch_table_space_for(
        this: *mut Self,
        owning_slot: usize,
    ) -> *mut ExternalEntityTableSpace<JSDispatchEntry, 536870912> {
        Isolate::get_js_dispatch_table_space_for((*this).isolate, owning_slot)
    }

    #[inline]
    pub unsafe fn as_local_isolate(this: *mut Self) -> *mut Self { this }

    /// TODO(victorgomes): Remove this when/if MacroAssembler supports LocalIsolate
    /// only constructor.
    #[inline]
    pub unsafe fn get_main_thread_isolate_unsafe(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn snapshot_blob(this: *const Self) -> *const StartupData { Isolate::snapshot_blob((*this).isolate) }

    #[inline]
    pub unsafe fn pending_message_address(this: *mut Self) -> *mut TaggedObject {
        Isolate::pending_message_address((*this).isolate)
    }

    #[inline]
    pub unsafe fn next_optimization_id(this: *mut Self) -> i32 { Isolate::next_optimization_id((*this).isolate) }

    /// See IsolateForSandbox.
    #[inline]
    pub unsafe fn for_sandbox(this: *mut Self) -> *mut Isolate { (*this).isolate }
}

impl rt::Destroy for LocalIsolate {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalIsolate) { LocalIsolate::destroy(this) }
}

impl Heap<LocalHeap> for LocalIsolate {
    #[inline(always)]
    unsafe fn heap(this: *mut Self) -> *mut LocalHeap { LocalIsolate::heap(this) }
}

impl isolate::StringTable for LocalIsolate {
    #[inline(always)]
    unsafe fn string_table(this: *const Self) -> *mut StringTable { LocalIsolate::string_table(this) }
}

impl Factory<LocalFactory> for LocalIsolate {
    #[inline(always)]
    unsafe fn factory(this: *mut Self) -> *mut LocalFactory { LocalIsolate::factory(this) }
}

impl GetAndIncNextUniqueSfiId for LocalIsolate {
    #[inline(always)]
    unsafe fn get_and_inc_next_unique_sfi_id(this: *mut Self) -> u32 {
        LocalIsolate::get_and_inc_next_unique_sfi_id(this)
    }
}

impl isolate::V8FileLogger<LocalLogger> for LocalIsolate {
    #[inline(always)]
    unsafe fn v8_file_logger(this: *const Self) -> *mut LocalLogger { LocalIsolate::v8_file_logger(this) }
}

impl BigintProcessor for LocalIsolate {
    #[inline(always)]
    unsafe fn bigint_processor(this: *mut Self) -> *mut Processor { LocalIsolate::bigint_processor(this) }
}

impl AsLocalIsolate for LocalIsolate {
    #[inline(always)]
    unsafe fn as_local_isolate(this: *mut Self) -> *mut Self { LocalIsolate::as_local_isolate(this) }
}

impl ForSandbox for LocalIsolate {
    #[inline(always)]
    unsafe fn for_sandbox(this: *mut Self) -> *mut Isolate { LocalIsolate::for_sandbox(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexGuardIfOffThread {
    pub mutex_guard: OptionalMutexGuard,
}

impl MutexGuardIfOffThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalMutexGuard::destroy(&raw mut (*this).mutex_guard); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut mutex: *mut Mutex, isolate: *mut LocalIsolate) {
        (*this).mutex_guard = OptionalMutexGuard::new();
        if !LocalIsolate::is_main_thread(isolate) {
            OptionalMutexGuard::emplace::<Mutex>(&raw mut (*this).mutex_guard, &raw mut mutex);
        }
    }
}

impl rt::Destroy for MutexGuardIfOffThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutexGuardIfOffThread) { MutexGuardIfOffThread::destroy(this) }
}

impl LocalIsolate {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn cage_base(this: *const Self) -> usize { Isolate::cage_base((*this).isolate) }

    #[inline]
    pub unsafe fn code_cage_base(this: *const Self) -> usize { Isolate::code_cage_base((*this).isolate) }

    #[inline]
    pub unsafe fn is_short_builtin_calls_enabled(this: *const Self) -> bool {
        Isolate::is_short_builtin_calls_enabled((*this).isolate)
    }

    #[inline]
    pub unsafe fn roots_table(this: *mut Self) -> *mut RootsTable { Isolate::roots_table((*this).isolate) }
}

impl isolate::RootsTable for LocalIsolate {
    #[inline(always)]
    unsafe fn roots_table(this: *mut Self) -> *mut RootsTable { LocalIsolate::roots_table(this) }
}

impl LocalIsolate {
    #[inline]
    pub unsafe fn root(this: *const Self, index: RootIndex) -> TaggedObject { Isolate::root((*this).isolate, index) }
}

impl Root for LocalIsolate {
    #[inline(always)]
    unsafe fn root(this: *const Self, index: RootIndex) -> TaggedObject { LocalIsolate::root(this, index) }
}

impl LocalIsolate {
    #[inline]
    pub unsafe fn root_handle(this: *const Self, index: RootIndex) -> Handle<Object> {
        Isolate::root_handle((*this).isolate, index)
    }

    #[inline(always)]
    pub unsafe fn execute_main_thread_while_parked<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Stack: SetMarkerAndCallback<Callback, ExecuteMainThreadWhileParkedClosure<Callback>>,
    {
        LocalHeap::execute_main_thread_while_parked::<Callback>(&raw mut (*this).heap, callback);
    }

    #[inline(always)]
    pub unsafe fn park_if_on_background_and_execute<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: Call_2,
        Stack: SetMarkerForBackgroundThreadAndCallback_2<Callback, ExecuteBackgroundThreadWhileParkedClosure<Callback>>,
    {
        if Self::is_main_thread(this) {
            <Callback as Call_2>::call(&raw const callback);
        } else {
            LocalHeap::execute_background_thread_while_parked::<Callback>(&raw mut (*this).heap, callback);
        }
    }

    /// The parameter `stack_start` is only used for stack-allocated instances,
    /// where `kind == ThreadKind::Background`.
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, kind: ThreadKind, stack_start: StackSlot) {
        HiddenLocalFactory::construct(this as *mut HiddenLocalFactory, isolate);
        LocalHeap::construct(
            &raw mut (*this).heap,
            Isolate::heap(isolate),
            kind,
            UniquePtrPersistentHandles::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            stack_start,
        );
        (*this).isolate = isolate;
        let p = rt::operator_new(size_of::<LocalLogger>()) as *mut LocalLogger;
        LocalLogger::construct(p, isolate);
        (*this).logger = UniquePtrLocalLogger::with_p(p);
        (*this).thread_id = ThreadId::current();
        (*this).stack_limit = if matches!(kind, ThreadKind::Main) {
            StackGuard::real_climit(Isolate::stack_guard(isolate))
        } else {
            get_current_stack_position().wrapping_sub((*V8_FLAGS.p()).stack_size.to_i32().wrapping_mul(KB) as usize)
        };
        (*this).bigint_processor = std::ptr::null_mut::<Processor>();
        <basic_string<i8>>::construct_copy(&raw mut (*this).default_locale, Isolate::default_locale(isolate));
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).bigint_processor.is_null() {
            Processor::destroy_2((*this).bigint_processor);
        }
        <basic_string<i8>>::destroy(&raw mut (*this).default_locale);
        UniquePtrLocalLogger::destroy_3(&raw mut (*this).logger);
        LocalHeap::destroy(&raw mut (*this).heap);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for LocalIsolate {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LocalIsolate::destroy(this) }
}

impl LocalIsolate {
    pub unsafe fn register_deserializer_started(this: *mut Self) {
        Isolate::register_deserializer_started((*this).isolate);
    }

    pub unsafe fn register_deserializer_finished(this: *mut Self) {
        Isolate::register_deserializer_finished((*this).isolate);
    }

    pub unsafe fn has_active_deserializer(this: *const Self) -> bool {
        Isolate::has_active_deserializer((*this).isolate)
    }

    pub unsafe fn get_next_script_id(this: *mut Self) -> i32 { Isolate::get_next_script_id((*this).isolate) }

    /// AsIsolate is only allowed on the main-thread. Kept out-of-line to avoid
    /// inlining the SBXCHECK into cold deserializer paths.
    #[inline(never)]
    pub unsafe fn as_isolate(this: *mut Self) -> *mut Isolate {
        sbxcheck!(Self::is_main_thread(this), c"is_main_thread()");
        (*this).isolate
    }
}

impl AsIsolate for LocalIsolate {
    #[inline(always)]
    unsafe fn as_isolate(this: *mut Self) -> *mut Isolate { LocalIsolate::as_isolate(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBigIntPlatform {
    pub base: Platform,
    pub allocator: *mut Allocator,
}

impl LocalBigIntPlatform {
    #[inline]
    pub unsafe fn interrupt_requested(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Platform::destroy(this as *mut Platform); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: Platform::new(), allocator: IsolateGroup::get_in_sandbox_allocator(IsolateGroup::current()) };
        this.base.vptr = &raw const LOCAL_BIGINT_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, count: usize) -> *mut usize {
        ((**((*this).allocator as *const *const AllocatorVtable)).allocate_uninitialized_or_crash)(
            (*this).allocator,
            count.wrapping_mul(size_of::<usize>()),
        ) as *mut usize
    }

    #[inline]
    pub unsafe fn free(this: *mut Self, ptr: *mut usize) {
        ((**((*this).allocator as *const *const AllocatorVtable)).free)((*this).allocator, ptr as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBigIntPlatformVtable {
    pub destroy: unsafe fn(*mut LocalBigIntPlatform),
    pub delete: unsafe fn(*mut LocalBigIntPlatform),
    pub allocate: unsafe fn(*mut LocalBigIntPlatform, usize) -> *mut usize,
    pub free: unsafe fn(*mut LocalBigIntPlatform, *mut usize),
    pub interrupt_requested: unsafe fn(*mut LocalBigIntPlatform) -> bool,
}

pub static LOCAL_BIGINT_PLATFORM_VTABLE: rt::Const<(rt::VTable<LocalBigIntPlatformVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LocalBigIntPlatformVtable {
            destroy: LocalBigIntPlatform::destroy,
            delete: |p0| unsafe {
                LocalBigIntPlatform::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate: LocalBigIntPlatform::allocate,
            free: LocalBigIntPlatform::free,
            interrupt_requested: LocalBigIntPlatform::interrupt_requested,
        },
    },));

impl LocalIsolate {
    /// Used for lazy initialization, based on an assumption that most
    /// LocalIsolates won't be used to parse any BigInt literals.
    pub unsafe fn initialize_bigint_processor(this: *mut Self) {
        (*this).bigint_processor = Processor::make(rt::new_at(
            rt::operator_new(size_of::<LocalBigIntPlatform>()) as *mut LocalBigIntPlatform,
            LocalBigIntPlatform::new(),
        ) as *mut Platform);
    }
}

impl StackLimitCheck {
    pub unsafe fn has_overflowed_with_local_isolate(local_isolate: *mut LocalIsolate) -> bool {
        get_current_stack_position() < LocalIsolate::stack_limit(local_isolate)
    }
}

impl LocalIsolate {
    /// WARNING: This might be out-of-sync with the main-thread.
    pub unsafe fn default_locale(this: *mut Self) -> *const basic_string<i8> {
        let res: *const basic_string<i8> = if Self::is_main_thread(this) {
            Isolate::default_locale((*this).isolate)
        } else {
            &raw const (*this).default_locale
        };
        res
    }
}

impl DefaultLocale for LocalIsolate {
    #[inline(always)]
    unsafe fn default_locale(this: *mut Self) -> *const basic_string<i8> { LocalIsolate::default_locale(this) }
}
