// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/local-isolate-inl.h, src/execution/local-isolate.cc, src/execution/local-isolate.h

use crate::include::v8_internal::KB;
use crate::include::v8_platform::{Allocator, Allocator_vtable};
use crate::include::v8_snapshot::StartupData;
use crate::lib::__memory::unique_ptr::{unique_ptr_LocalLogger, unique_ptr_PersistentHandles};
use crate::lib::__optional::optional::optional_MutexGuard;
use crate::lib::string::basic_string;
use crate::src::ast::ast_value_factory::AstStringConstants;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::platform::Stack_StackSlot;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::bigint::bigint::{Platform, Processor};
use crate::src::common::globals::{ThreadKind, thread_kind};
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::interpreter::interpreter::InterpreterCompilationJob_ExecuteJobImpl_Lambda;
use crate::src::logging::local_logger::LocalLogger;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda;
use crate::src::objects::objects::Object;
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::parsing::parser::Parser_ParseOnBackground_Lambda;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::sandbox::external_entity_table::ExternalEntityTable_Space;
use crate::src::sandbox::js_dispatch_table::{JSDispatchEntry, JSDispatchTable};
use crate::src::snapshot::snapshot::Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda;
use crate::src::utils::utils::GetCurrentStackPosition;
use crate::src::zone::accounting_allocator::AccountingAllocator;

impl LocalIsolate {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn cage_base(this: *const Self) -> usize { Isolate::cage_base((*this).isolate_) }

    #[inline]
    pub unsafe fn code_cage_base(this: *const Self) -> usize { Isolate::code_cage_base((*this).isolate_) }

    #[inline]
    pub unsafe fn is_short_builtin_calls_enabled(this: *const Self) -> bool {
        Isolate::is_short_builtin_calls_enabled((*this).isolate_)
    }

    #[inline]
    pub unsafe fn roots_table(this: *mut Self) -> *mut RootsTable { Isolate::roots_table((*this).isolate_) }

    #[inline]
    pub unsafe fn root(this: *const Self, index: RootIndex) -> Tagged_Object { Isolate::root((*this).isolate_, index) }

    #[inline]
    pub unsafe fn root_handle(this: *const Self, index: RootIndex) -> Handle<Object> {
        Isolate::root_handle((*this).isolate_, index)
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_a9cb3(
        this: *mut Self,
        callback: OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_10721(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_4908f(
        this: *mut Self,
        callback: MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_6c0a7(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_7a0b2(
        this: *mut Self,
        callback: Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_949ea(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkIfOnBackgroundAndExecute_Lambda_Lambda_58_3db7b(
        this: *mut Self,
        callback: InterpreterCompilationJob_ExecuteJobImpl_Lambda,
    ) {
        if Self::is_main_thread(this) {
            InterpreterCompilationJob_ExecuteJobImpl_Lambda::call(&raw const callback);
        } else {
            LocalHeap::internal_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_103_40fb8(
                &raw mut (*this).heap_,
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ParkIfOnBackgroundAndExecute_Lambda_Lambda_58_60b44(
        this: *mut Self,
        callback: Parser_ParseOnBackground_Lambda,
    ) {
        if Self::is_main_thread(this) {
            Parser_ParseOnBackground_Lambda::call(&raw const callback);
        } else {
            LocalHeap::internal_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_103_beddf(
                &raw mut (*this).heap_,
                callback,
            );
        }
    }

    /// The parameter `stack_start` is only used for stack-allocated instances,
    /// where `kind == ThreadKind::kBackground`.
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, kind: ThreadKind, stack_start: Stack_StackSlot) {
        HiddenLocalFactory::ctor(this as *mut HiddenLocalFactory, isolate);
        LocalHeap::ctor(
            &raw mut (*this).heap_,
            Isolate::heap(isolate),
            kind,
            unique_ptr_PersistentHandles::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            stack_start,
        );
        (*this).isolate_ = isolate;
        let p_1 = rt::operator_new(size_of::<LocalLogger>()) as *mut LocalLogger;
        LocalLogger::ctor(p_1, isolate);
        (*this).logger_ = unique_ptr_LocalLogger::new_165(p_1);
        (*this).thread_id_ = ThreadId::Current();
        (*this).stack_limit_ = if kind == thread_kind::kMain {
            StackGuard::real_climit(Isolate::stack_guard(isolate))
        } else {
            GetCurrentStackPosition().wrapping_sub((*v8_flags.p()).stack_size.to_i32().wrapping_mul(KB) as usize)
        };
        (*this).bigint_processor_ = std::ptr::null_mut::<Processor>();
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).default_locale_,
            Isolate::DefaultLocale(isolate),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).bigint_processor_.is_null() {
            Processor::Destroy((*this).bigint_processor_);
        }
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).default_locale_);
        unique_ptr_LocalLogger::__Cr_dtor_e449d(&raw mut (*this).logger_);
        LocalHeap::dtor(&raw mut (*this).heap_);
    }

    pub unsafe fn RegisterDeserializerStarted(this: *mut Self) {
        Isolate::RegisterDeserializerStarted((*this).isolate_);
    }

    pub unsafe fn RegisterDeserializerFinished(this: *mut Self) {
        Isolate::RegisterDeserializerFinished((*this).isolate_);
    }

    pub unsafe fn has_active_deserializer(this: *const Self) -> bool {
        Isolate::has_active_deserializer((*this).isolate_)
    }

    pub unsafe fn GetNextScriptId(this: *mut Self) -> i32 { Isolate::GetNextScriptId((*this).isolate_) }

    /// AsIsolate is only allowed on the main-thread. Kept out-of-line to avoid
    /// inlining the SBXCHECK into cold deserializer paths.
    #[inline(never)]
    pub unsafe fn AsIsolate(this: *mut Self) -> *mut Isolate {
        rt::check!(Self::is_main_thread(this), V8_Fatal, c"is_main_thread()");
        (*this).isolate_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBigIntPlatform {
    pub base: Platform,
    pub allocator_: *mut Allocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBigIntPlatform_vtable {
    pub destroy: unsafe fn(*mut LocalBigIntPlatform),
    pub delete: unsafe fn(*mut LocalBigIntPlatform),
    pub Allocate: unsafe fn(*mut LocalBigIntPlatform, usize) -> *mut usize,
    pub Free: unsafe fn(*mut LocalBigIntPlatform, *mut usize),
    pub InterruptRequested: unsafe fn(*mut LocalBigIntPlatform) -> bool,
}

pub static LocalBigIntPlatform_VTABLE: rt::Const<(rt::VTable<LocalBigIntPlatform_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LocalBigIntPlatform_vtable {
            destroy: LocalBigIntPlatform::dtor,
            delete: |p0| unsafe {
                LocalBigIntPlatform::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Allocate: LocalBigIntPlatform::Allocate,
            Free: LocalBigIntPlatform::Free,
            InterruptRequested: LocalBigIntPlatform::InterruptRequested,
        },
    },));

impl LocalBigIntPlatform {
    #[inline]
    pub unsafe fn InterruptRequested(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Platform::dtor(this as *mut Platform); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: Platform::new(), allocator_: IsolateGroup::GetInSandboxAllocator(IsolateGroup::current()) };
        this.base.vptr = &raw const LocalBigIntPlatform_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, count: usize) -> *mut usize {
        ((**((*this).allocator_ as *const *const Allocator_vtable)).AllocateUninitializedOrCrash)(
            (*this).allocator_,
            count.wrapping_mul(size_of::<usize>()),
        ) as *mut usize
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, ptr: *mut usize) {
        ((**((*this).allocator_ as *const *const Allocator_vtable)).Free)((*this).allocator_, ptr as *mut rt::c_void);
    }
}

impl LocalIsolate {
    /// Used for lazy initialization, based on an assumption that most
    /// LocalIsolates won't be used to parse any BigInt literals.
    pub unsafe fn InitializeBigIntProcessor(this: *mut Self) {
        (*this).bigint_processor_ = Processor::New(rt::new_at(
            rt::operator_new(size_of::<LocalBigIntPlatform>()) as *mut LocalBigIntPlatform,
            LocalBigIntPlatform::new(),
        ) as *mut Platform);
    }
}

impl StackLimitCheck {
    pub unsafe fn HasOverflowed_LocalIsolate_ptr(local_isolate: *mut LocalIsolate) -> bool {
        GetCurrentStackPosition() < LocalIsolate::stack_limit(local_isolate)
    }
}

impl LocalIsolate {
    /// WARNING: This might be out-of-sync with the main-thread.
    pub unsafe fn DefaultLocale(this: *mut Self) -> *const basic_string<i8> {
        let res: *const basic_string<i8> = if Self::is_main_thread(this) {
            Isolate::DefaultLocale((*this).isolate_)
        } else {
            &raw const (*this).default_locale_
        };
        res
    }
}

/// HiddenLocalFactory parallels Isolate's HiddenFactory
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HiddenLocalFactory {
    pub base: LocalFactory,
}

impl HiddenLocalFactory {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Isolate) { LocalFactory::ctor(this as *mut LocalFactory, p1); }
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
    pub heap_: LocalHeap,
    /// TODO(leszeks): Extract out the fields of the Isolate we want and store
    /// those instead of the whole thing.
    pub isolate_: *mut Isolate,
    pub logger_: unique_ptr_LocalLogger,
    pub thread_id_: ThreadId,
    pub stack_limit_: usize,
    pub bigint_processor_: *mut Processor,
    pub default_locale_: basic_string<i8>,
}

impl rt::Destroy for LocalIsolate {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalIsolate) { LocalIsolate::dtor(this) }
}

impl LocalIsolate {
    #[inline]
    pub unsafe fn is_main_thread(this: *const Self) -> bool { LocalHeap::is_main_thread(Self::heap_const(this)) }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut LocalHeap { &raw mut (*this).heap_ }

    #[inline]
    pub unsafe fn heap_const(this: *const Self) -> *const LocalHeap { &raw const (*this).heap_ }

    #[inline]
    pub unsafe fn fuzzer_rng(this: *const Self) -> *mut RandomNumberGenerator { Isolate::fuzzer_rng((*this).isolate_) }

    #[inline]
    pub unsafe fn string_table(this: *const Self) -> *mut StringTable { Isolate::string_table((*this).isolate_) }

    #[inline]
    pub unsafe fn internalized_string_access(this: *mut Self) -> *mut Mutex {
        Isolate::internalized_string_access((*this).isolate_)
    }

    #[inline]
    pub unsafe fn shared_function_info_access(this: *mut Self) -> *mut Mutex {
        Isolate::shared_function_info_access((*this).isolate_)
    }

    #[inline]
    pub unsafe fn ast_string_constants(this: *mut Self) -> *const AstStringConstants {
        Isolate::ast_string_constants((*this).isolate_)
    }

    #[inline]
    pub unsafe fn lazy_compile_dispatcher(this: *mut Self) -> *mut LazyCompileDispatcher {
        Isolate::lazy_compile_dispatcher((*this).isolate_)
    }

    #[inline]
    pub unsafe fn main_thread_logger(this: *mut Self) -> *mut V8FileLogger {
        // TODO(leszeks): This is needed for logging in ParseInfo. Figure out a way
        // to use the LocalLogger for this instead.
        Isolate::v8_file_logger((*this).isolate_)
    }

    #[inline]
    pub unsafe fn is_precise_binary_code_coverage(this: *const Self) -> bool {
        Isolate::is_precise_binary_code_coverage((*this).isolate_)
    }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut LocalFactory {
        // Upcast to the privately inherited base-class using c-style casts to avoid
        // undefined behavior (as static_cast cannot cast across private bases).
        this as *mut LocalFactory
    }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut AccountingAllocator { Isolate::allocator((*this).isolate_) }

    #[inline]
    pub unsafe fn Throw(this: *mut Self, exception: Tagged_Object) { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn FatalProcessOutOfHeapMemory(this: *mut Self, location: *const i8) -> ! {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn js_dispatch_table(this: *const Self) -> *mut JSDispatchTable {
        Isolate::js_dispatch_table((*this).isolate_)
    }

    #[inline]
    pub unsafe fn GetAndIncNextUniqueSfiId(this: *mut Self) -> u32 {
        Isolate::GetAndIncNextUniqueSfiId((*this).isolate_)
    }

    /// TODO(cbruni): rename this back to logger() once the V8FileLogger
    /// refactoring is completed.
    #[inline]
    pub unsafe fn v8_file_logger(this: *const Self) -> *mut LocalLogger { (*this).logger_.get() }

    #[inline]
    pub unsafe fn stack_limit(this: *const Self) -> usize { (*this).stack_limit_ }

    #[inline]
    pub unsafe fn runtime_call_stats(this: *const Self) -> *mut RuntimeCallStats {
        std::ptr::null_mut::<RuntimeCallStats>()
    }

    #[inline]
    pub unsafe fn bigint_processor(this: *mut Self) -> *mut Processor {
        if (*this).bigint_processor_.is_null() {
            Self::InitializeBigIntProcessor(this);
        }
        (*this).bigint_processor_
    }

    #[inline]
    pub unsafe fn GetJSDispatchTableSpaceFor(
        this: *mut Self,
        owning_slot: usize,
    ) -> *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912> {
        Isolate::GetJSDispatchTableSpaceFor((*this).isolate_, owning_slot)
    }

    #[inline]
    pub unsafe fn AsLocalIsolate(this: *mut Self) -> *mut Self { this }

    /// TODO(victorgomes): Remove this when/if MacroAssembler supports LocalIsolate
    /// only constructor.
    #[inline]
    pub unsafe fn GetMainThreadIsolateUnsafe(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn snapshot_blob(this: *const Self) -> *const StartupData { Isolate::snapshot_blob((*this).isolate_) }

    #[inline]
    pub unsafe fn pending_message_address(this: *mut Self) -> *mut Tagged_Object {
        Isolate::pending_message_address((*this).isolate_)
    }

    #[inline]
    pub unsafe fn NextOptimizationId(this: *mut Self) -> i32 { Isolate::NextOptimizationId((*this).isolate_) }

    /// See IsolateForSandbox.
    #[inline]
    pub unsafe fn ForSandbox(this: *mut Self) -> *mut Isolate { (*this).isolate_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexGuardIfOffThread_LocalIsolate {
    pub mutex_guard_: optional_MutexGuard,
}

impl rt::Destroy for MutexGuardIfOffThread_LocalIsolate {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutexGuardIfOffThread_LocalIsolate) { MutexGuardIfOffThread_LocalIsolate::dtor(this) }
}

impl MutexGuardIfOffThread_LocalIsolate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_MutexGuard::__Cr_dtor_02cad(&raw mut (*this).mutex_guard_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut mutex: *mut Mutex, isolate: *mut LocalIsolate) {
        (*this).mutex_guard_ = optional_MutexGuard::__Cr_new_5e35f();
        if !LocalIsolate::is_main_thread(isolate) {
            optional_MutexGuard::emplace_Mutex_ptr_ref(&raw mut (*this).mutex_guard_, &raw mut mutex);
        }
    }
}
