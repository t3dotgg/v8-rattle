// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/local-isolate-inl.h, src/execution/local-isolate.cc, src/execution/local-isolate.h

use std::ptr;
use crate::include::v8_internal::KB;
use crate::include::v8_platform::Allocator;
use crate::include::v8_snapshot::StartupData;
use crate::lib::absl::functional::function_ref::{FunctionRef, New};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::OptionalMutexGuard;
use crate::lib::string::string;
use crate::src::ast::ast_value_factory::AstStringConstants;
use crate::src::base::logging::unreachable;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::platform::StackSlot;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::bigint::bigint::{Platform, Processor};
use crate::src::common::globals::ThreadKind;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::{ExecuteMainThreadWhileParkedClosure, LocalHeap};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::interpreter::interpreter::ExecuteJobImplClosure;
use crate::src::logging::local_logger::LocalLogger;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::objects::Object;
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::TaggedObject;
use crate::src::parsing::parser::ParseOnBackgroundClosure;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::external_entity_table::ExternalEntityTableSpace;
use crate::src::sandbox::js_dispatch_table::{JSDispatchEntry, JSDispatchTable};
use crate::src::utils::utils::get_current_stack_position;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use rt::{Place as _, Ptr, Text as _};

/// HiddenLocalFactory parallels Isolate's HiddenFactory
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HiddenLocalFactory {
    pub base: LocalFactory,
}

rt::derives!(HiddenLocalFactory, base: LocalFactory);

impl HiddenLocalFactory {
    #[inline]
    pub unsafe fn construct(&self, p1: Ptr<Isolate>) { LocalFactory::construct(self, p1); }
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
    pub isolate: Ptr<Isolate>,
    pub logger: unique_ptr<LocalLogger, default_delete<LocalLogger>>,
    pub thread_id: ThreadId,
    pub stack_limit: usize,
    pub bigint_processor: Ptr<Processor>,
    pub default_locale: string,
}

rt::derives!(LocalIsolate, base: HiddenLocalFactory);

impl LocalIsolate {
    #[inline]
    pub unsafe fn is_main_thread(&self) -> bool { self.heap().is_main_thread() }

    #[inline]
    pub unsafe fn heap_mut(&self) -> Ptr<LocalHeap> { self.heap.p() }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<LocalHeap> { self.heap.p() }

    #[inline]
    pub unsafe fn fuzzer_rng(&self) -> Ptr<RandomNumberGenerator> { self.isolate.fuzzer_rng() }

    #[inline]
    pub unsafe fn string_table(&self) -> Ptr<StringTable> { self.isolate.string_table() }

    #[inline]
    pub unsafe fn internalized_string_access(&self) -> Ptr<Mutex> { self.isolate.internalized_string_access() }

    #[inline]
    pub unsafe fn shared_function_info_access(&self) -> Ptr<Mutex> { self.isolate.shared_function_info_access() }

    #[inline]
    pub unsafe fn ast_string_constants(&self) -> Ptr<AstStringConstants> { self.isolate.ast_string_constants() }

    #[inline]
    pub unsafe fn lazy_compile_dispatcher(&self) -> Ptr<LazyCompileDispatcher> {
        self.isolate.lazy_compile_dispatcher()
    }

    #[inline]
    pub unsafe fn main_thread_logger(&self) -> Ptr<V8FileLogger> {
        // TODO(leszeks): This is needed for logging in ParseInfo. Figure out a way
        // to use the LocalLogger for this instead.
        self.isolate.v8_file_logger()
    }

    #[inline]
    pub unsafe fn is_precise_binary_code_coverage(&self) -> bool { self.isolate.is_precise_binary_code_coverage() }

    #[inline]
    pub unsafe fn factory(&self) -> Ptr<LocalFactory> {
        // Upcast to the privately inherited base-class using c-style casts to avoid
        // undefined behavior (as static_cast cannot cast across private bases).
        self.p().cast()
    }

    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<AccountingAllocator> { self.isolate.allocator() }

    #[inline]
    pub unsafe fn throw(&self, exception: TaggedObject) { unreachable!() }

    #[inline]
    pub unsafe fn fatal_process_out_of_heap_memory(&self, location: Ptr<i8>) -> ! { unreachable!() }

    #[inline]
    pub unsafe fn js_dispatch_table(&self) -> Ptr<JSDispatchTable> { self.isolate.js_dispatch_table() }

    #[inline]
    pub unsafe fn get_and_inc_next_unique_sfi_id(&self) -> u32 { self.isolate.get_and_inc_next_unique_sfi_id() }

    /// TODO(cbruni): rename this back to logger() once the V8FileLogger
    /// refactoring is completed.
    #[inline]
    pub unsafe fn v8_file_logger(&self) -> Ptr<LocalLogger> { self.logger.get() }

    #[inline]
    pub unsafe fn stack_limit(&self) -> usize { self.stack_limit }

    #[inline]
    pub unsafe fn runtime_call_stats(&self) -> Ptr<RuntimeCallStats> { Ptr::null() }

    #[inline]
    pub unsafe fn bigint_processor(&self) -> Ptr<Processor> {
        if self.bigint_processor.is_null() {
            self.initialize_bigint_processor();
        }
        self.bigint_processor
    }

    #[inline]
    pub unsafe fn get_js_dispatch_table_space_for(
        &self,
        owning_slot: usize,
    ) -> Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>> {
        self.isolate.get_js_dispatch_table_space_for(owning_slot)
    }

    #[inline]
    pub unsafe fn as_local_isolate(&self) -> Ptr<Self> { self.p() }

    /// TODO(victorgomes): Remove this when/if MacroAssembler supports LocalIsolate
    /// only constructor.
    #[inline]
    pub unsafe fn get_main_thread_isolate_unsafe(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn snapshot_blob(&self) -> Ptr<StartupData> { self.isolate.snapshot_blob() }

    #[inline]
    pub unsafe fn pending_message_address(&self) -> Ptr<TaggedObject> { self.isolate.pending_message_address() }

    #[inline]
    pub unsafe fn next_optimization_id(&self) -> i32 { self.isolate.next_optimization_id() }

    /// See IsolateForSandbox.
    #[inline]
    pub unsafe fn for_sandbox(&self) -> Ptr<Isolate> { self.isolate }
}

impl rt::Destroy for LocalIsolate {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalIsolate) { LocalIsolate::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexGuardIfOffThread {
    pub mutex_guard: OptionalMutexGuard,
}

impl MutexGuardIfOffThread {
    #[inline]
    pub unsafe fn destroy(&self) { self.mutex_guard.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, mut mutex: Ptr<Mutex>, isolate: Ptr<LocalIsolate>) {
        self.m().mutex_guard = OptionalMutexGuard::new();
        rt::dcheck!(!mutex.is_null());
        rt::dcheck!(!isolate.is_null());
        if !isolate.is_main_thread() {
            self.mutex_guard.emplace_with_arg_2::<Ptr<Ptr<Mutex>>, Ptr<Mutex>>(mutex.p());
        }
    }
}

impl rt::Destroy for MutexGuardIfOffThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutexGuardIfOffThread) { MutexGuardIfOffThread::destroy(&*this) }
}

impl LocalIsolate {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn cage_base(&self) -> usize { self.isolate.cage_base() }

    #[inline]
    pub unsafe fn code_cage_base(&self) -> usize { self.isolate.code_cage_base() }

    #[inline]
    pub unsafe fn is_short_builtin_calls_enabled(&self) -> bool { self.isolate.is_short_builtin_calls_enabled() }

    #[inline]
    pub unsafe fn roots_table(&self) -> Ptr<RootsTable> { self.isolate.roots_table() }

    #[inline]
    // DCHECK(RootsTable::is_immortal_immovable(index));
    pub unsafe fn root(&self, index: RootIndex) -> TaggedObject { self.isolate.root(index) }

    #[inline]
    // DCHECK(RootsTable::is_immortal_immovable(index));
    pub unsafe fn root_handle(&self, index: RootIndex) -> Handle<Object> { self.isolate.root_handle(index) }

    #[inline(always)]
    pub unsafe fn execute_main_thread_while_parked<Callback: Copy>(&self, callback: Callback)
    where
        FunctionRef<unsafe fn(usize)>:
            New<ExecuteMainThreadWhileParkedClosure<Callback>, ExecuteMainThreadWhileParkedClosure<Callback>>,
    {
        self.heap.execute_main_thread_while_parked(callback);
    }

    #[inline(always)]
    pub unsafe fn park_if_on_background_and_execute_execute_job_impl_closure(&self, callback: ExecuteJobImplClosure) {
        if self.is_main_thread() {
            callback.call();
        } else {
            self.heap.execute_background_thread_while_parked(callback);
        }
    }

    #[inline(always)]
    pub unsafe fn park_if_on_background_and_execute_parse_on_background_closure(
        &self,
        callback: ParseOnBackgroundClosure,
    ) {
        if self.is_main_thread() {
            callback.call();
        } else {
            self.heap.execute_background_thread_while_parked(callback);
        }
    }

    /// The parameter `stack_start` is only used for stack-allocated instances,
    /// where `kind == ThreadKind::Background`.
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, kind: ThreadKind, stack_start: StackSlot) {
        HiddenLocalFactory::construct(self, isolate);
        self.heap.construct(isolate.heap_mut(), kind, unique_ptr::from_ptrrtcvoid(Ptr::null()), stack_start);
        self.m().isolate = isolate;
        let p = rt::operator_new(size_of::<LocalLogger>()).cast::<LocalLogger>();
        p.construct(isolate);
        self.m().logger = unique_ptr::<LocalLogger, default_delete<LocalLogger>>::with_ptr(p);
        self.m().thread_id = ThreadId::current();
        self.m().stack_limit = if matches!(kind, ThreadKind::Main) {
            isolate.stack_guard().real_climit()
        } else {
            get_current_stack_position().wrapping_sub(V8_FLAGS.stack_size.to_value().wrapping_mul(KB) as usize)
        };
        self.m().bigint_processor = Ptr::null();
        self.m().default_locale = string::new_copy(isolate.default_locale());
    }

    pub unsafe fn destroy(&self) {
        if !self.bigint_processor.is_null() {
            self.bigint_processor.dispose();
        }
        self.default_locale.destroy();
        self.logger.destroy_2();
        self.heap.destroy();
    }

    pub unsafe fn register_deserializer_started(&self) { self.isolate.register_deserializer_started(); }

    pub unsafe fn register_deserializer_finished(&self) { self.isolate.register_deserializer_finished(); }

    pub unsafe fn has_active_deserializer(&self) -> bool { self.isolate.has_active_deserializer() }

    pub unsafe fn get_next_script_id(&self) -> i32 { self.isolate.get_next_script_id() }

    /// as_isolate is only allowed on the main-thread. Kept out-of-line to avoid
    /// inlining the SBXCHECK into cold deserializer paths.
    #[inline(never)]
    pub unsafe fn as_isolate(&self) -> Ptr<Isolate> {
        sbxcheck!(self.is_main_thread(), c"is_main_thread()");
        rt::dcheck!(ThreadId::current().eq(self.isolate.thread_id()));
        self.isolate
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBigIntPlatform {
    pub base: Platform,
    pub allocator: Ptr<Allocator>,
}

rt::derives!(LocalBigIntPlatform, base: Platform);

impl LocalBigIntPlatform {
    #[inline]
    pub unsafe fn interrupt_requested(&self) -> bool { false }

    #[inline]
    pub unsafe fn destroy(&self) { Platform::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Platform::new(), allocator: IsolateGroup::current().get_in_sandbox_allocator() };
        this.vptr = Ptr::new(rt::table!(LOCAL_BIGINT_PLATFORM_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn allocate(&self, count: usize) -> Ptr<usize> {
        self.allocator.allocate_uninitialized_or_crash(count.wrapping_mul(size_of::<usize>())).cast()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn free(&self, ptr: Ptr<usize>) { self.allocator.free(ptr.cast()); }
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
        type_info: ptr::null(),
        slots: LocalBigIntPlatformVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate: |p0, p1| unsafe { (*p0).allocate(p1).raw() },
            free: |p0, p1| unsafe { (*p0).free(Ptr::new(p1)) },
            interrupt_requested: |p0| unsafe { (*p0).interrupt_requested() },
        },
    },));

impl LocalIsolate {
    /// Used for lazy initialization, based on an assumption that most
    /// LocalIsolates won't be used to parse any BigInt literals.
    pub unsafe fn initialize_bigint_processor(&self) {
        self.m().bigint_processor = Processor::make(
            rt::new_at(
                rt::operator_new(size_of::<LocalBigIntPlatform>()).cast::<LocalBigIntPlatform>(),
                LocalBigIntPlatform::new(),
            )
            .cast(),
        );
    }
}

impl StackLimitCheck {
    pub unsafe fn has_overflowed_with_local_isolate(local_isolate: Ptr<LocalIsolate>) -> bool {
        get_current_stack_position() < local_isolate.stack_limit()
    }
}

impl LocalIsolate {
    /// WARNING: This might be out-of-sync with the main-thread.
    pub unsafe fn default_locale(&self) -> Ptr<string> {
        let res: Ptr<string> =
            if self.is_main_thread() { self.isolate.default_locale() } else { self.default_locale.p() };
        // DCHECK(!res.empty());
        res
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/execution/local_isolate.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
