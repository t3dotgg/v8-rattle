// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2019 Andreas Rossberg
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From src/wasm/c-api.cc, src/wasm/c-api.h

use crate::builtin_definitions::builtin;
use crate::imports::{cerr, exit};
use crate::include::v8_local_handle;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::Context;
use crate::include::v8_debug::StackTrace;
use crate::include::v8_initialization::V8;
use crate::include::v8_internal::{ManagedTypeId, NULL_ADDRESS};
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::nothing;
use crate::include::v8_persistent_handle::Eternal;
use crate::include::v8_platform::Platform;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::memory::{
    DefaultDeleteArray, NewWith3Values, UniquePtrArray, allocator, default_delete, make_shared_with_3_args, shared_ptr,
    unique_ptr,
};
use crate::lib::ostream::print_str;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, unimplemented, unreachable};
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use crate::src::base::numerics::safe_conversions::checked_cast_i32_usize;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_with_size};
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationType, MAX_UINT32, MAX_UINT32_STATIC, NewJSObjectType, ShouldThrow, StoreOrigin,
};
use crate::src::common::ptr_compr::PtrComprCageAccessScope;
use crate::src::compiler::wasm_compiler::compile_c_wasm_entry;
use crate::src::execution::isolate;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::StackLimitCheck;
use crate::src::execution::messages::MessageHandler;
use crate::src::execution::stack_guard::InterruptLevel;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleFuncData, DirectHandleVector, Handle, HandleScope, Handle_2, direct_handle_tagged,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::libplatform::default_platform::{new_default_platform, new_single_threaded_default_platform};
use crate::src::objects::backing_store::GrowMode;
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{CastTraitsImpl, cast, is, sbx_cast_union, trusted_cast, try_cast_tagged_union};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::{
    is_js_receiver, is_wasm_func_ref, is_wasm_global_object_heap_object, is_wasm_memory_object_heap_object,
    is_wasm_table_object_heap_object,
};
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakMap};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::objects::{
    CastTraitsWasmCapiFunctionData, CastTraitsWasmExportedFunctionData, CastTraitsWasmImportData, Object,
    WriteBarrierMode,
};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{
    is_null_object, is_termination_exception_object, is_the_hole_object, is_wasm_null,
};
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::Union;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::printf;
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::leb_helper::LEBHelper;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, ValueKind, ValueType, WASM_EXTERN_REF, WASM_F32, WASM_F64,
    WASM_FUNC_REF, WASM_I32, WASM_I64, generic_kind,
};
use crate::src::wasm::wasm_arguments::CWasmArgumentsPacker;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{
    EXTERNAL_EXACT_FUNCTION, EXTERNAL_FUNCTION, EXTERNAL_GLOBAL, EXTERNAL_MEMORY, EXTERNAL_TABLE, EXTERNAL_TAG,
    ImportExportKindCode, WASM_PAGE_SIZE,
};
use crate::src::wasm::wasm_engine::{get_wasm_engine, max_table_init_entries};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::SPEC_MAX_MEMORY32_PAGES;
use crate::src::wasm::wasm_module::{AddressType, WasmModule, WireBytesRef, get_wasm_function_offset};
use crate::src::wasm::wasm_objects::{
    WasmCapiFunction, WasmCapiFunctionData, WasmDispatchTable, WasmExportedFunction, WasmExportedFunctionData,
    WasmExternalFunction, WasmFuncRef, WasmGlobalObject, WasmImportData, WasmInstanceObject, WasmInternalFunction,
    WasmMemoryObject, WasmModuleObject, WasmNull, WasmTableObject, WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_serialization::{WasmSerializer, deserialize_native_module};
use crate::third_party::wasm_api::wasm::{
    Config, Engine, ExportType, Extern, ExternKind, ExternType, Foreign, Frame, Func, FuncType, Global, GlobalType,
    ImportType, Instance, Limits, Memory, MemoryType, Module, Mutability, Name, Ref, Shared, Store, Table, TableType,
    Trap, Val, ValKind, ValType, WasmValTUnion, destroyer, is_ref, make_own, vec, wasm_byte_vec_t,
    wasm_exporttype_vec_t, wasm_extern_vec_t, wasm_externtype_vec_t, wasm_frame_vec_t, wasm_functype_vec_t,
    wasm_globaltype_vec_t, wasm_importtype_vec_t, wasm_limits_t, wasm_memorytype_vec_t, wasm_tabletype_vec_t,
    wasm_val_t, wasm_val_vec_t, wasm_valtype_vec_t,
};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::make_shared_with_2_args;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::small_vector::NewWithObject;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_wasm_instance_object};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreImpl {
    pub create_params: CreateParams,
    pub isolate: Ptr<Isolate>,
    pub context: Eternal<Context>,
    pub host_info_map: Handle_2<JSWeakMap>,
}

impl StoreImpl {
    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn i_isolate(&self) -> Ptr<isolate::Isolate> { self.isolate.cast() }

    #[inline]
    pub unsafe fn context(&self) -> Local<Context> { self.context.get(self.isolate) }

    #[inline]
    pub unsafe fn construct(&self) {
        self.create_params.construct();
        self.m().isolate = Ptr::null();
        self.m().context = Eternal::<Context>::new();
        self.m().host_info_map = Handle_2::<JSWeakMap>::new();
    }
}

pub unsafe fn read_leb_u64(pos: Ptr<Ptr<i8>>) -> usize {
    let mut n: usize = 0;
    let mut shift: usize = 0;
    let mut b: i8 = 0;
    loop {
        b = **pos;
        *pos.m() = (*pos).add(1);
        n = n.wrapping_add(((b & 0x7f) as i32).wrapping_shl(shift as u32) as usize);
        shift = shift.wrapping_add(7);
        if (b as i32 & 0x80) == 0 {
            break;
        }
    }
    n
}

pub unsafe fn v8_value_type_to_wasm_canonical_value_type(v8_valtype: CanonicalValueType) -> ValKind {
    match v8_valtype.kind() {
        ValueKind::I32 => ValKind::I32,
        ValueKind::I64 => ValKind::I64,
        ValueKind::F32 => ValKind::F32,
        ValueKind::F64 => ValKind::F64,
        ValueKind::Ref | ValueKind::RefNull => match v8_valtype.generic_kind() {
            generic_kind::FUNC => ValKind::FUNCREF,
            generic_kind::EXTERN => ValKind::EXTERNREF,
            _ => unreachable!(),
        },
        _ => unreachable!(),
    }
}

pub unsafe fn v8_value_type_to_wasm_value_type(v8_valtype: ValueType) -> ValKind {
    match v8_valtype.kind() {
        ValueKind::I32 => ValKind::I32,
        ValueKind::I64 => ValKind::I64,
        ValueKind::F32 => ValKind::F32,
        ValueKind::F64 => ValKind::F64,
        ValueKind::Ref | ValueKind::RefNull => match v8_valtype.generic_kind() {
            generic_kind::FUNC => ValKind::FUNCREF,
            generic_kind::EXTERN => ValKind::EXTERNREF,
            _ => unreachable!(),
        },
        _ => unreachable!(),
    }
}

pub unsafe fn wasm_val_kind_to_v8(kind: ValKind) -> ValueType {
    match kind {
        ValKind::I32 => WASM_I32.to_value_type(),
        ValKind::I64 => WASM_I64.to_value_type(),
        ValKind::F32 => WASM_F32.to_value_type(),
        ValKind::F64 => WASM_F64.to_value_type(),
        ValKind::FUNCREF => WASM_FUNC_REF.to_value_type(),
        ValKind::EXTERNREF => WASM_EXTERN_REF.to_value_type(),
    }
}

pub unsafe fn get_name_from_wire_bytes(ret: Ptr<Name>, ref_: WireBytesRef, wire_bytes: Vector<u8>) {
    // DCHECK_LE(ref.offset(), wire_bytes.size());
    // DCHECK_LE(ref.end_offset(), wire_bytes.size());
    if ref_.length() == 0 {
        Name::make(ret);
        return;
    }
    Name::make_uninitialized(ret, ref_.length() as usize);
    let _name = rt::guard(ret);
    rt::memcpy(
        ret.get_mut().cast::<rt::c_void>(),
        wire_bytes.begin().offset(ref_.offset() as isize).cast::<rt::c_void>(),
        ref_.length() as usize,
    );
    core::mem::forget(_name);
}

pub unsafe fn function_sig_to_func_type(sig: Ptr<FunctionSig>) -> unique_ptr<FuncType, destroyer> {
    let param_count = sig.parameter_count();
    rt::object!(mut params = vec::<unique_ptr<ValType, destroyer>>::make_uninitialized(param_count));
    for i in 0..param_count {
        rt::scoped!(unique_ptr<ValType, destroyer>, t = ValType::make(v8_value_type_to_wasm_value_type(sig.get_param(i))));
        params.index_mut(i).assign_move::<(), (), ()>(t.p());
    }
    let return_count = sig.return_count();
    rt::object!(mut results = vec::<unique_ptr<ValType, destroyer>>::make_uninitialized(return_count));
    for i in 0..return_count {
        rt::scoped!(unique_ptr<ValType, destroyer>, t = ValType::make(v8_value_type_to_wasm_value_type(sig.get_return(i))));
        results.index_mut(i).assign_move::<(), (), ()>(t.p());
    }
    FuncType::make(params.p(), results.p())
}

pub unsafe fn get_import_export_type(
    module: Ptr<WasmModule>,
    kind: ImportExportKindCode,
    index: u32,
) -> unique_ptr<ExternType, destroyer> {
    match kind {
        EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => {
            return unique_ptr::<ExternType, destroyer>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(function_sig_to_func_type(module.functions.index(index as usize).sig)).0,
            ));
        }
        EXTERNAL_TABLE => {
            let table = module.tables.index(index as usize);
            rt::scoped!(unique_ptr<ValType, destroyer>, elem = ValType::make(v8_value_type_to_wasm_value_type(table.type_)));
            let limits = Limits::new(
                table.initial_size,
                if table.has_maximum_size { checked_cast_i32_usize(table.maximum_size) } else { -1i32 } as u32,
            );
            return unique_ptr::<ExternType, destroyer>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(TableType::make(elem.p(), limits)).0,
            ));
        }
        EXTERNAL_MEMORY => {
            let memory = module.memories.index(index as usize);
            let limits = Limits::new(
                memory.initial_pages,
                if memory.has_maximum_pages { checked_cast_i32_usize(memory.maximum_pages) } else { -1i32 } as u32,
            );
            return unique_ptr::<ExternType, destroyer>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(MemoryType::make(limits)).0,
            ));
        }
        EXTERNAL_GLOBAL => {
            let global = module.globals.index(index as usize);
            rt::scoped!(unique_ptr<ValType, destroyer>, content = ValType::make(v8_value_type_to_wasm_value_type(global.type_)));
            let mutability: Mutability = if global.mutability { Mutability::VAR } else { Mutability::CONST };
            return unique_ptr::<ExternType, destroyer>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(GlobalType::make(content.p(), mutability)).0,
            ));
        }
        EXTERNAL_TAG => {
            unreachable!();
        }
        _ => {}
    }
    unreachable!()
}

pub unsafe fn wasm_unimplemented(s: Ptr<i8>) -> ! {
    print_str(print_str(print_str(cerr.p(), c"Wasm API: ".p()), s), c" not supported yet!\n".p());
    exit(1)
}

pub unsafe fn ignore(p1: MaybeHandle<Object>) {}

pub unsafe fn impl_mut<C: Copy, T: Copy>(x: Ptr<C>) -> Ptr<T> { x.cast() }

pub unsafe fn impl_<C: Copy, T: Copy>(x: Ptr<C>) -> Ptr<T> { x.cast() }

pub unsafe fn seal_mut<C: Copy, T: Copy>(x: Ptr<T>) -> Ptr<C> { x.cast() }

pub unsafe fn seal<C: Copy, T: Copy>(x: Ptr<T>) -> Ptr<C> { x.cast() }

//
// Runtime Environment

// Configuration

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConfigImpl {
    pub _empty: u8,
}

impl Config {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, ConfigImpl>(self.p());
        if !p.is_null() {
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn make() -> unique_ptr<Self, destroyer> {
        unique_ptr::with_ptr(seal_mut::<Self, ConfigImpl>(rt::operator_new_nothrow(size_of::<ConfigImpl>()).cast()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EngineImpl {
    pub platform: unique_ptr<Platform, default_delete<Platform>>,
}

impl EngineImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { platform: unique_ptr::new() };
        *ENGINE_IMPL_CREATED.p().m() = true;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        V8::dispose();
        V8::dispose_platform();
        self.platform.destroy::<(), (), (), ()>();
    }
}

pub static ENGINE_IMPL_CREATED: rt::Global<bool> = rt::Global::new(false);

impl Engine {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, EngineImpl>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn make(config: Ptr<unique_ptr<Config, destroyer>>) -> unique_ptr<Self, destroyer> {
        let engine = rt::operator_new_nothrow(size_of::<EngineImpl>()).cast::<EngineImpl>();
        if !engine.is_null() {
            *engine.m() = EngineImpl::new();
        }
        if engine.is_null() {
            return unique_ptr::new();
        }
        engine.platform.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(if V8_FLAGS.single_threaded.to_value() {
                new_single_threaded_default_platform(
                    IdleTaskSupport::Disabled,
                    InProcessStackDumping::Disabled,
                    unique_ptr::new(),
                )
            } else {
                new_default_platform(
                    V8_FLAGS.wasm_capi_thread_pool_size.to_value(),
                    IdleTaskSupport::Disabled,
                    InProcessStackDumping::Disabled,
                    unique_ptr::new(),
                    PriorityMode::DontApply,
                )
            })
            .0,
        ));
        V8::initialize_platform(engine.platform.get());
        V8::initialize();
        if V8_FLAGS.prof.to_value() {
            printf(c"--prof is currently unreliable for V8's Wasm-C-API due to fast-c-calls.\n".p(), rt::va!());
        }
        make_own(seal_mut::<Self, _>(engine))
    }
}

/// This should be called somewhat regularly, especially on potentially hot
/// sections of pure C++ execution. To achieve that, we call it on API entry
/// points that heap-allocate but don't call into generated code.
/// For example, finalization of incremental marking is relying on it.
pub unsafe fn check_and_handle_interrupts(isolate: Ptr<isolate::Isolate>) {
    let check = StackLimitCheck::new(isolate);
    if check.interrupt_requested(InterruptLevel::AnyEffect) {
        isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect);
    }
}

impl StoreImpl {
    // Stores

    pub unsafe fn dispose(&self) {
        if !self.p().is_null() {
            self.destroy();
            rt::operator_delete(self.p().cast::<rt::c_void>());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
            self.context().exit();
        }
        self.isolate.dispose();
        if !self.create_params.array_buffer_allocator.is_null() {
            self.create_params.array_buffer_allocator.delete();
        }
        self.create_params.destroy();
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedData {
    pub info: Ptr<rt::c_void>,
    pub finalizer: Option<unsafe fn(*mut rt::c_void)>,
}

impl ManagedData {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::WasmManagedData;

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(info: Ptr<rt::c_void>, finalizer: Option<unsafe fn(*mut rt::c_void)>) -> Self {
        Self { info, finalizer }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.finalizer.is_some() {
            rt::known(self.finalizer)(self.info.raw());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ManagedData as NewWithObject<Ptr<rt::c_void>, Option<unsafe fn(*mut rt::c_void)>>: new(info: Ptr<rt::c_void>, finalizer: Option<unsafe fn(*mut rt::c_void)>) -> Self = Self::new);

impl StoreImpl {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_host_info(
        &self,
        object: DirectHandle<Object, Handle<Object>>,
        info: Ptr<rt::c_void>,
        finalizer: Option<unsafe fn(*mut rt::c_void)>,
    ) {
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate()));
        let _scope = rt::scoped(HandleScope::new(self.i_isolate()));
        // Ideally we would specify the total size kept alive by {info} here,
        // but all we get from the embedder is a {void*}, so our best estimate
        // is the size of the metadata.
        let estimated_size: usize = size_of::<ManagedData>();
        let wrapper =
            DirectHandle::<Object, Handle<Object>>::from_handle_managed_data(CppGCManaged::<ManagedData>::create(
                self.i_isolate(),
                estimated_size,
                make_shared_with_2_args::<_, _, _, _, Option<unsafe fn(*mut rt::c_void)>>(info, finalizer),
                AllocationType::Young,
            ));
        let hash = Object::get_or_create_hash(object.deref_object(), self.i_isolate()).value();
        JSWeakCollection::set(
            <DirectHandle<JSWeakCollection>>::from_handle_js_weak_map(self.host_info_map),
            object,
            wrapper,
            hash,
        );
    }

    pub unsafe fn get_host_info(
        &self,
        key: DirectHandle<Object, Handle<Object>>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> Ptr<rt::c_void> {
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate()));
        let raw =
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(self.host_info_map.table()).lookup(key);
        if is_the_hole_object(raw) {
            return Ptr::null();
        }
        (*cast::<CppGCManaged<ManagedData>, Object, _, Tagged<CppGCManaged<ManagedData>>>(raw).arrow())
            .raw::<{ TypeIdForManaged::<ManagedData>::VALUE as u32 }>(*no_gc)
            .info
    }
}

impl Store {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, StoreImpl>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn make(p1: Ptr<Engine>) -> unique_ptr<Self, destroyer> {
        let p = rt::operator_new_nothrow(size_of::<StoreImpl>()).cast::<StoreImpl>();
        if !p.is_null() {
            *p.m() = rt::zeroed!(StoreImpl);
            p.construct();
        }
        rt::scoped!(unique_ptr<StoreImpl, destroyer>, store = make_own(p));
        if !store.to_bool() {
            return unique_ptr::new();
        }
        // Create isolate.
        store.m().create_params.array_buffer_allocator = ArrayBufferAllocator::new_default_allocator();
        let isolate = Isolate::make(store.create_params.p());
        if isolate.is_null() {
            return unique_ptr::new();
        }
        store.m().isolate = isolate;
        isolate.set_data(0, store.get().cast());
        // We intentionally do not call isolate->enter() here, because that would
        // prevent embedders from using stores with overlapping but non-nested
        // lifetimes. The consequence is that Isolate::Current() is dysfunctional
        // and hence must not be called by anything reachable via this file.

        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
            // Create context.
            let context = Context::make(
                isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            if context.base.is_empty() {
                return unique_ptr::new();
            }
            context.enter(); // The Exit() call is in ~StoreImpl.
            {
                rt::local!(t = Eternal::<Context>::construct(isolate, context));
                store.m().context = *t;
            }
            // Create weak map for Refs with host info.
            let i_isolate = isolate.cast::<isolate::Isolate>();
            store.m().host_info_map = i_isolate.global_handles().create(i_isolate.factory().new_js_weak_map().deref());
        }
        // We want stack traces for traps.
        let stack_limit: i32 = 10;
        isolate.set_capture_stack_trace_for_uncaught_exceptions(true, stack_limit, StackTrace::OVERVIEW);
        make_own(seal_mut::<Self, _>(store.release()))
    }
}

//
// Type Representations

// Value Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValTypeImpl {
    pub kind: ValKind,
}

impl ValTypeImpl {
    #[inline]
    pub unsafe fn new(kind: ValKind) -> Self { Self { kind } }
}

pub static VALTYPE_I32: rt::Global<Ptr<ValTypeImpl>> = rt::Global::zeroed();

pub unsafe fn start_valtype_i32() {
    *VALTYPE_I32.p().m() =
        rt::new_at(rt::operator_new(size_of::<ValTypeImpl>()).cast::<ValTypeImpl>(), ValTypeImpl::new(ValKind::I32));
}

pub static VALTYPE_I64: rt::Global<Ptr<ValTypeImpl>> = rt::Global::zeroed();

pub unsafe fn start_valtype_i64() {
    *VALTYPE_I64.p().m() =
        rt::new_at(rt::operator_new(size_of::<ValTypeImpl>()).cast::<ValTypeImpl>(), ValTypeImpl::new(ValKind::I64));
}

pub static VALTYPE_F32: rt::Global<Ptr<ValTypeImpl>> = rt::Global::zeroed();

pub unsafe fn start_valtype_f32() {
    *VALTYPE_F32.p().m() =
        rt::new_at(rt::operator_new(size_of::<ValTypeImpl>()).cast::<ValTypeImpl>(), ValTypeImpl::new(ValKind::F32));
}

pub static VALTYPE_F64: rt::Global<Ptr<ValTypeImpl>> = rt::Global::zeroed();

pub unsafe fn start_valtype_f64() {
    *VALTYPE_F64.p().m() =
        rt::new_at(rt::operator_new(size_of::<ValTypeImpl>()).cast::<ValTypeImpl>(), ValTypeImpl::new(ValKind::F64));
}

pub static VALTYPE_EXTERNREF: rt::Global<Ptr<ValTypeImpl>> = rt::Global::zeroed();

pub unsafe fn start_valtype_externref() {
    *VALTYPE_EXTERNREF.p().m() = rt::new_at(
        rt::operator_new(size_of::<ValTypeImpl>()).cast::<ValTypeImpl>(),
        ValTypeImpl::new(ValKind::EXTERNREF),
    );
}

pub static VALTYPE_FUNCREF: rt::Global<Ptr<ValTypeImpl>> = rt::Global::zeroed();

pub unsafe fn start_valtype_funcref() {
    *VALTYPE_FUNCREF.p().m() = rt::new_at(
        rt::operator_new(size_of::<ValTypeImpl>()).cast::<ValTypeImpl>(),
        ValTypeImpl::new(ValKind::FUNCREF),
    );
}

impl ValType {
    pub unsafe fn destroy(&self) {}

    pub unsafe fn make(k: ValKind) -> unique_ptr<Self, destroyer> {
        let valtype: Ptr<ValTypeImpl> = match k {
            ValKind::I32 => *VALTYPE_I32.p(),
            ValKind::I64 => *VALTYPE_I64.p(),
            ValKind::F32 => *VALTYPE_F32.p(),
            ValKind::F64 => *VALTYPE_F64.p(),
            ValKind::EXTERNREF => *VALTYPE_EXTERNREF.p(),
            ValKind::FUNCREF => *VALTYPE_FUNCREF.p(),
        };
        unique_ptr::with_ptr(seal_mut::<Self, _>(valtype))
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> { Self::make(self.kind()) }

    pub unsafe fn kind(&self) -> ValKind { impl_::<_, ValTypeImpl>(self.p()).kind }
}

// Extern Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternTypeImpl {
    pub vptr: Ptr<rt::Table>,
    pub kind: ExternKind,
}

impl ExternTypeImpl {
    #[inline]
    pub unsafe fn new(kind: ExternKind) -> Self { Self { vptr: Ptr::new(rt::table!(EXTERN_TYPE_IMPL_VTABLE)), kind } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExternTypeImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternTypeImplVtable {
    pub destroy: unsafe fn(*mut ExternTypeImpl),
    pub delete: unsafe fn(*mut ExternTypeImpl),
}

pub static EXTERN_TYPE_IMPL_VTABLE: rt::Const<(rt::VTable<ExternTypeImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExternTypeImplVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

impl ExternType {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, ExternTypeImpl>(self.p());
        if !p.is_null() {
            p.delete();
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        match self.kind() {
            ExternKind::FUNC => {
                unique_ptr::<Self, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(self.func().copy()).0))
            }
            ExternKind::GLOBAL => {
                unique_ptr::<Self, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(self.global().copy()).0))
            }
            ExternKind::TABLE => {
                unique_ptr::<Self, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(self.table().copy()).0))
            }
            ExternKind::MEMORY => {
                unique_ptr::<Self, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(self.memory().copy()).0))
            }
        }
    }

    pub unsafe fn kind(&self) -> ExternKind { impl_::<_, ExternTypeImpl>(self.p()).kind }
}

// Function Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncTypeImpl {
    pub base: ExternTypeImpl,
    pub params: vec<unique_ptr<ValType, destroyer>>,
    pub results: vec<unique_ptr<ValType, destroyer>>,
}

rt::derives!(FuncTypeImpl, base: ExternTypeImpl);

impl FuncTypeImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<FuncTypeImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FUNC_TYPE_IMPL_VTABLE));
        self.results.destroy();
        self.params.destroy();
        ExternTypeImpl::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        params: Ptr<vec<unique_ptr<ValType, destroyer>>>,
        results: Ptr<vec<unique_ptr<ValType, destroyer>>>,
    ) -> Self {
        let mut this = Self {
            base: ExternTypeImpl::new(ExternKind::FUNC),
            params: vec::new_move(params),
            results: vec::new_move(results),
        };
        this.vptr = Ptr::new(rt::table!(FUNC_TYPE_IMPL_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncTypeImplVtable {
    pub destroy: unsafe fn(*mut FuncTypeImpl),
    pub delete: unsafe fn(*mut FuncTypeImpl),
}

pub static FUNC_TYPE_IMPL_VTABLE: rt::Const<(rt::VTable<FuncTypeImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncTypeImplVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

impl FuncType {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, FuncTypeImpl>(self.p());
        if !p.is_null() {
            p.delete();
        }
    }

    pub unsafe fn make(
        params: Ptr<vec<unique_ptr<ValType, destroyer>>>,
        results: Ptr<vec<unique_ptr<ValType, destroyer>>>,
    ) -> unique_ptr<Self, destroyer> {
        if params.to_bool() && results.to_bool() {
            let p = rt::operator_new_nothrow(size_of::<FuncTypeImpl>()).cast::<FuncTypeImpl>();
            if !p.is_null() {
                *p.m() = FuncTypeImpl::new(params, results);
            }
            unique_ptr::<Self, destroyer>::with_ptr(seal_mut::<Self, _>(p))
        } else {
            unique_ptr::<Self, destroyer>::new()
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        rt::object!(vec<unique_ptr<ValType, destroyer>>, t = self.params().deep_copy());
        rt::object!(vec<unique_ptr<ValType, destroyer>>, t_2 = self.results().deep_copy());
        Self::make(t, t_2)
    }

    pub unsafe fn params(&self) -> Ptr<vec<unique_ptr<ValType, destroyer>>> {
        impl_::<_, FuncTypeImpl>(self.p()).params.p()
    }

    pub unsafe fn results(&self) -> Ptr<vec<unique_ptr<ValType, destroyer>>> {
        impl_::<_, FuncTypeImpl>(self.p()).results.p()
    }
}

impl ExternType {
    pub unsafe fn func_mut(&self) -> Ptr<FuncType> {
        if matches!(self.kind(), ExternKind::FUNC) {
            seal_mut::<FuncType, FuncTypeImpl>(impl_mut::<_, ExternTypeImpl>(self.p()).cast())
        } else {
            Ptr::null()
        }
    }

    pub unsafe fn func(&self) -> Ptr<FuncType> {
        if matches!(self.kind(), ExternKind::FUNC) {
            seal::<FuncType, FuncTypeImpl>(impl_::<_, ExternTypeImpl>(self.p()).cast())
        } else {
            Ptr::null()
        }
    }
}

// Global Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalTypeImpl {
    pub base: ExternTypeImpl,
    pub content: unique_ptr<ValType, destroyer>,
    pub mutability: Mutability,
}

rt::derives!(GlobalTypeImpl, base: ExternTypeImpl);

impl GlobalTypeImpl {
    #[inline]
    pub unsafe fn new(content: Ptr<unique_ptr<ValType, destroyer>>, mutability: Mutability) -> Self {
        let mut this =
            Self { base: ExternTypeImpl::new(ExternKind::GLOBAL), content: unique_ptr::new_move(content), mutability };
        this.vptr = Ptr::new(rt::table!(GLOBAL_TYPE_IMPL_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<GlobalTypeImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(GLOBAL_TYPE_IMPL_VTABLE));
        self.content.destroy::<(), (), (), ()>();
        ExternTypeImpl::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalTypeImplVtable {
    pub destroy: unsafe fn(*mut GlobalTypeImpl),
    pub delete: unsafe fn(*mut GlobalTypeImpl),
}

pub static GLOBAL_TYPE_IMPL_VTABLE: rt::Const<(rt::VTable<GlobalTypeImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GlobalTypeImplVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

impl GlobalType {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, GlobalTypeImpl>(self.p());
        if !p.is_null() {
            p.delete();
        }
    }

    pub unsafe fn make(
        content: Ptr<unique_ptr<ValType, destroyer>>,
        mutability: Mutability,
    ) -> unique_ptr<Self, destroyer> {
        if content.to_bool() {
            let p = rt::operator_new_nothrow(size_of::<GlobalTypeImpl>()).cast::<GlobalTypeImpl>();
            if !p.is_null() {
                *p.m() = GlobalTypeImpl::new(content, mutability);
            }
            unique_ptr::<Self, destroyer>::with_ptr(seal_mut::<Self, _>(p))
        } else {
            unique_ptr::<Self, destroyer>::new()
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        Self::make(Ptr::to(&mut rt::scoped(self.content().copy()).0), self.mutability())
    }

    pub unsafe fn content(&self) -> Ptr<ValType> { impl_::<_, GlobalTypeImpl>(self.p()).content.get() }

    pub unsafe fn mutability(&self) -> Mutability { impl_::<_, GlobalTypeImpl>(self.p()).mutability }
}

impl ExternType {
    pub unsafe fn global_mut(&self) -> Ptr<GlobalType> {
        if matches!(self.kind(), ExternKind::GLOBAL) {
            seal_mut::<GlobalType, GlobalTypeImpl>(impl_mut::<_, ExternTypeImpl>(self.p()).cast())
        } else {
            Ptr::null()
        }
    }

    pub unsafe fn global(&self) -> Ptr<GlobalType> {
        if matches!(self.kind(), ExternKind::GLOBAL) {
            seal::<GlobalType, GlobalTypeImpl>(impl_::<_, ExternTypeImpl>(self.p()).cast())
        } else {
            Ptr::null()
        }
    }
}

// Table Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableTypeImpl {
    pub base: ExternTypeImpl,
    pub element: unique_ptr<ValType, destroyer>,
    pub limits: Limits,
}

rt::derives!(TableTypeImpl, base: ExternTypeImpl);

impl TableTypeImpl {
    #[inline]
    pub unsafe fn new(element: Ptr<unique_ptr<ValType, destroyer>>, limits: Limits) -> Self {
        let mut this =
            Self { base: ExternTypeImpl::new(ExternKind::TABLE), element: unique_ptr::new_move(element), limits };
        this.vptr = Ptr::new(rt::table!(TABLE_TYPE_IMPL_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TableTypeImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TABLE_TYPE_IMPL_VTABLE));
        self.element.destroy::<(), (), (), ()>();
        ExternTypeImpl::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableTypeImplVtable {
    pub destroy: unsafe fn(*mut TableTypeImpl),
    pub delete: unsafe fn(*mut TableTypeImpl),
}

pub static TABLE_TYPE_IMPL_VTABLE: rt::Const<(rt::VTable<TableTypeImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TableTypeImplVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

impl TableType {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, TableTypeImpl>(self.p());
        if !p.is_null() {
            p.delete();
        }
    }

    pub unsafe fn make(element: Ptr<unique_ptr<ValType, destroyer>>, limits: Limits) -> unique_ptr<Self, destroyer> {
        if element.to_bool() {
            let p = rt::operator_new_nothrow(size_of::<TableTypeImpl>()).cast::<TableTypeImpl>();
            if !p.is_null() {
                *p.m() = TableTypeImpl::new(element, limits);
            }
            unique_ptr::<Self, destroyer>::with_ptr(seal_mut::<Self, _>(p))
        } else {
            unique_ptr::<Self, destroyer>::new()
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        Self::make(Ptr::to(&mut rt::scoped(self.element().copy()).0), *self.limits())
    }

    pub unsafe fn element(&self) -> Ptr<ValType> { impl_::<_, TableTypeImpl>(self.p()).element.get() }

    pub unsafe fn limits(&self) -> Ptr<Limits> { impl_::<_, TableTypeImpl>(self.p()).limits.p() }
}

impl ExternType {
    pub unsafe fn table_mut(&self) -> Ptr<TableType> {
        if matches!(self.kind(), ExternKind::TABLE) {
            seal_mut::<TableType, TableTypeImpl>(impl_mut::<_, ExternTypeImpl>(self.p()).cast())
        } else {
            Ptr::null()
        }
    }

    pub unsafe fn table(&self) -> Ptr<TableType> {
        if matches!(self.kind(), ExternKind::TABLE) {
            seal::<TableType, TableTypeImpl>(impl_::<_, ExternTypeImpl>(self.p()).cast())
        } else {
            Ptr::null()
        }
    }
}

// Memory Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryTypeImpl {
    pub vptr: Ptr<rt::Table>,
    pub kind: ExternKind,
    pub limits: Limits,
}

impl MemoryTypeImpl {
    #[inline]
    pub unsafe fn new(limits: Limits) -> Self {
        let mut this = Self { vptr: Ptr::null(), kind: ExternKind::FUNC, limits: rt::room!(Limits) };
        *this.p().cast::<ExternTypeImpl>().m() = ExternTypeImpl::new(ExternKind::MEMORY);
        this.vptr = Ptr::new(rt::table!(MEMORY_TYPE_IMPL_VTABLE));
        this.limits = limits;
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MemoryTypeImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ExternTypeImpl::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryTypeImplVtable {
    pub destroy: unsafe fn(*mut MemoryTypeImpl),
    pub delete: unsafe fn(*mut MemoryTypeImpl),
}

pub static MEMORY_TYPE_IMPL_VTABLE: rt::Const<(rt::VTable<MemoryTypeImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MemoryTypeImplVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::derives!(MemoryTypeImpl as ExternTypeImpl);

impl MemoryType {
    pub unsafe fn make(limits: Limits) -> unique_ptr<Self, destroyer> {
        let p = rt::operator_new_nothrow(size_of::<MemoryTypeImpl>()).cast::<MemoryTypeImpl>();
        if !p.is_null() {
            *p.m() = MemoryTypeImpl::new(limits);
        }
        unique_ptr::with_ptr(seal_mut::<Self, _>(p))
    }

    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, MemoryTypeImpl>(self.p());
        if !p.is_null() {
            p.delete();
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> { Self::make(*self.limits()) }

    pub unsafe fn limits(&self) -> Ptr<Limits> { impl_::<_, MemoryTypeImpl>(self.p()).limits.p() }
}

impl ExternType {
    pub unsafe fn memory_mut(&self) -> Ptr<MemoryType> {
        if matches!(self.kind(), ExternKind::MEMORY) {
            seal_mut::<MemoryType, MemoryTypeImpl>(impl_mut::<_, ExternTypeImpl>(self.p()).cast())
        } else {
            Ptr::null()
        }
    }

    pub unsafe fn memory(&self) -> Ptr<MemoryType> {
        if matches!(self.kind(), ExternKind::MEMORY) {
            seal::<MemoryType, MemoryTypeImpl>(impl_::<_, ExternTypeImpl>(self.p()).cast())
        } else {
            Ptr::null()
        }
    }
}

// Import Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportTypeImpl {
    pub module: Name,
    pub name: Name,
    pub type_: unique_ptr<ExternType, destroyer>,
}

impl ImportTypeImpl {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.type_.destroy::<(), (), (), ()>();
        self.name.destroy();
        self.module.destroy();
    }

    #[inline]
    pub unsafe fn new(module: Ptr<Name>, name: Ptr<Name>, type_: Ptr<unique_ptr<ExternType, destroyer>>) -> Self {
        Self { module: Name::new_move(module), name: Name::new_move(name), type_: unique_ptr::new_move(type_) }
    }
}

impl ImportType {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, ImportTypeImpl>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn make(
        module: Ptr<Name>,
        name: Ptr<Name>,
        type_: Ptr<unique_ptr<ExternType, destroyer>>,
    ) -> unique_ptr<Self, destroyer> {
        if module.to_bool() && name.to_bool() && type_.to_bool() {
            let p = rt::operator_new_nothrow(size_of::<ImportTypeImpl>()).cast::<ImportTypeImpl>();
            if !p.is_null() {
                *p.m() = ImportTypeImpl::new(module, name, type_);
            }
            unique_ptr::<Self, destroyer>::with_ptr(seal_mut::<Self, _>(p))
        } else {
            unique_ptr::<Self, destroyer>::new()
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        rt::object!(Name, t = self.module().copy());
        rt::object!(Name, t_2 = self.name().copy());
        rt::scoped!(unique_ptr<ExternType, destroyer>, t_3 = self.type_().copy());
        Self::make(t, t_2, t_3.p())
    }

    pub unsafe fn module(&self) -> Ptr<Name> { impl_::<_, ImportTypeImpl>(self.p()).module.p() }

    pub unsafe fn name(&self) -> Ptr<Name> { impl_::<_, ImportTypeImpl>(self.p()).name.p() }

    pub unsafe fn type_(&self) -> Ptr<ExternType> { impl_::<_, ImportTypeImpl>(self.p()).type_.get() }
}

// Export Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExportTypeImpl {
    pub name: Name,
    pub type_: unique_ptr<ExternType, destroyer>,
}

impl ExportTypeImpl {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.type_.destroy::<(), (), (), ()>();
        self.name.destroy();
    }

    #[inline]
    pub unsafe fn new(name: Ptr<Name>, type_: Ptr<unique_ptr<ExternType, destroyer>>) -> Self {
        Self { name: Name::new_move(name), type_: unique_ptr::new_move(type_) }
    }
}

impl ExportType {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, ExportTypeImpl>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn make(name: Ptr<Name>, type_: Ptr<unique_ptr<ExternType, destroyer>>) -> unique_ptr<Self, destroyer> {
        if name.to_bool() && type_.to_bool() {
            let p = rt::operator_new_nothrow(size_of::<ExportTypeImpl>()).cast::<ExportTypeImpl>();
            if !p.is_null() {
                *p.m() = ExportTypeImpl::new(name, type_);
            }
            unique_ptr::<Self, destroyer>::with_ptr(seal_mut::<Self, _>(p))
        } else {
            unique_ptr::<Self, destroyer>::new()
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        rt::object!(Name, t = self.name().copy());
        rt::scoped!(unique_ptr<ExternType, destroyer>, t_2 = self.type_().copy());
        Self::make(t, t_2.p())
    }

    pub unsafe fn name(&self) -> Ptr<Name> { impl_::<_, ExportTypeImpl>(self.p()).name.p() }

    pub unsafe fn type_(&self) -> Ptr<ExternType> { impl_::<_, ExportTypeImpl>(self.p()).type_.get() }
}

pub unsafe fn vec_to_string(isolate: Ptr<isolate::Isolate>, chars: Ptr<Name>) -> DirectHandle<String> {
    let mut length = chars.size();
    // Some, but not all, {chars} vectors we get here are null-terminated,
    // so let's be robust to that.
    if length > 0 && *chars.index_2(length - 1) == 0 {
        length -= 1;
    }
    DirectHandle::from_handle(
        isolate
            .factory()
            .new_string_from_utf8(string_view::with_value(chars.get(), length), AllocationType::Young)
            .to_handle_checked(),
    )
}

// References

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefImpl<Ref, JSType> {
    pub val: Handle_2<JSReceiver>,
    pub store: Ptr<StoreImpl>,
    pub _of: PhantomData<(Ref, JSType)>,
}

impl<Ref: Copy> RefImpl<Ref, JSReceiver> {
    #[inline]
    pub unsafe fn make_js_receiver(store: Ptr<StoreImpl>, obj: DirectHandle<JSReceiver>) -> unique_ptr<Ref, destroyer> {
        let self_ = rt::operator_new_nothrow(size_of::<Self>()).cast::<Self>();
        if !self_.is_null() {
            *self_.m() = Self::new();
        }
        if self_.is_null() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        self_.m().store = store;
        let _isolate_scope = rt::scoped(IsolateScope::new(store.isolate()));
        self_.m().val = store.i_isolate().global_handles().create(obj.deref());
        make_own(seal_mut::<Ref, _>(self_))
    }

    #[inline]
    pub unsafe fn copy_2(&self) -> unique_ptr<Ref, destroyer> {
        let _isolate_scope = rt::scoped(IsolateScope::new(self.store().isolate()));
        Self::make_js_receiver(self.store(), self.v8_object())
    }
}

impl<Ref: Copy, JSType: Copy> RefImpl<Ref, JSType> {
    #[inline]
    pub unsafe fn make(store: Ptr<StoreImpl>, obj: DirectHandle<JSType>) -> unique_ptr<Ref, destroyer> {
        let self_ = rt::operator_new_nothrow(size_of::<Self>()).cast::<Self>();
        if !self_.is_null() {
            *self_.m() = Self::new();
        }
        if self_.is_null() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        self_.m().store = store;
        let _isolate_scope = rt::scoped(IsolateScope::new(store.isolate()));
        self_.m().val = Handle_2::<JSReceiver>::from_handle(store.i_isolate().global_handles().create(obj.deref()));
        make_own(seal_mut::<Ref, _>(self_))
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandles::destroy_with_location(self.location()); }

    #[inline]
    pub unsafe fn copy(&self) -> unique_ptr<Ref, destroyer> {
        let _isolate_scope = rt::scoped(IsolateScope::new(self.store().isolate()));
        Self::make(self.store(), self.v8_object())
    }

    #[inline]
    pub unsafe fn store(&self) -> Ptr<StoreImpl> { self.store }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<isolate::Isolate> { self.store().i_isolate() }

    #[inline]
    pub unsafe fn v8_object(&self) -> DirectHandle<JSType> {
        DirectHandle::from_handle(cast::<JSType, JSReceiver, _, Handle_2<JSType>>(self.val))
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { val: Handle_2::new(), store: Ptr::null(), _of: PhantomData } }

    #[inline]
    pub unsafe fn location(&self) -> Ptr<usize> { Ptr::new(self.val.base.address() as *mut usize) }
}

impl RefImpl<Ref, JSReceiver> {
    #[inline]
    pub unsafe fn get_host_info(&self) -> Ptr<rt::c_void> {
        let _isolate_scope = rt::scoped(IsolateScope::new(self.store().isolate()));
        let no_gc = DisallowGarbageCollection::new();
        self.store().get_host_info(DirectHandle::from_direct_handle_js_receiver(self.v8_object()), no_gc.p())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_host_info(&self, info: Ptr<rt::c_void>, finalizer: Option<unsafe fn(*mut rt::c_void)>) {
        let _isolate_scope = rt::scoped(IsolateScope::new(self.store().isolate()));
        self.store().set_host_info(DirectHandle::from_direct_handle_js_receiver(self.v8_object()), info, finalizer);
    }
}

impl Ref {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, RefImpl<Self, JSReceiver>>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).copy_2()
    }

    pub unsafe fn same(&self, that: Ptr<Self>) -> bool {
        let isolate = impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        Object::same_value(
            TaggedObject::from_tagged_impl(
                impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).v8_object().deref().base.base,
            ),
            TaggedObject::from_tagged_impl(impl_::<_, RefImpl<Self, JSReceiver>>(that).v8_object().deref().base.base),
        )
    }

    pub unsafe fn get_host_info(&self) -> Ptr<rt::c_void> {
        impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).get_host_info()
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_host_info(&self, info: Ptr<rt::c_void>, finalizer: Option<unsafe fn(*mut rt::c_void)>) {
        impl_mut::<_, RefImpl<Self, JSReceiver>>(self.p()).set_host_info(info, finalizer);
    }
}

//
// Runtime Objects

// Frames

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameImpl {
    pub instance: unique_ptr<Instance, destroyer>,
    pub func_index: u32,
    pub func_offset: usize,
    pub module_offset: usize,
}

impl FrameImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.instance.destroy::<(), (), (), ()>(); }

    #[inline]
    pub unsafe fn new(
        instance: Ptr<unique_ptr<Instance, destroyer>>,
        func_index: u32,
        func_offset: usize,
        module_offset: usize,
    ) -> Self {
        Self { instance: unique_ptr::new_move(instance), func_index, func_offset, module_offset }
    }
}

impl Frame {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, FrameImpl>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        let self_ = impl_::<_, FrameImpl>(self.p());
        let p = rt::operator_new_nothrow(size_of::<FrameImpl>()).cast::<FrameImpl>();
        rt::temp!(t, unique_ptr<Instance, destroyer>);
        if !p.is_null() {
            *t.p().m() = self_.instance.copy();
            *p.m() = FrameImpl::new(t.live(), self_.func_index, self_.func_offset, self_.module_offset);
        }
        unique_ptr::with_ptr(seal_mut::<Self, _>(p))
    }

    pub unsafe fn instance(&self) -> Ptr<Instance> { impl_::<_, FrameImpl>(self.p()).instance.get() }

    pub unsafe fn func_index(&self) -> u32 { impl_::<_, FrameImpl>(self.p()).func_index }

    pub unsafe fn func_offset(&self) -> usize { impl_::<_, FrameImpl>(self.p()).func_offset }

    pub unsafe fn module_offset(&self) -> usize { impl_::<_, FrameImpl>(self.p()).module_offset }
}

impl Trap {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, RefImpl<Self, JSReceiver>>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).copy_2()
    }

    pub unsafe fn make(store_abs: Ptr<Store>, message: Ptr<Name>) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<_, StoreImpl>(store_abs);
        let isolate = store.i_isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(store.isolate()));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let string = vec_to_string(isolate, message);
        let exception = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_error_js_function_string(
            DirectHandle::from_handle(isolate.error_function()),
            string,
            DirectHandle::new(),
        ));
        JSObject::add_property(
            isolate,
            exception,
            DirectHandle::from_handle_symbol(isolate.factory().wasm_uncatchable_symbol()),
            DirectHandle::from_handle_true(isolate.factory().true_value()),
            NONE,
        );
        RefImpl::make_js_receiver(store, DirectHandle::from_direct_handle_js_object(exception))
    }

    pub unsafe fn message(&self, ret: Ptr<Name>) {
        let isolate = impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let message = <DirectHandle<JSMessageObject>>::from_handle(isolate.create_message(
            DirectHandle::from_direct_handle_js_receiver(impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).v8_object()),
            Ptr::null(),
        ));
        let mut result = MessageHandler::get_message(
            isolate,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_message_object(message),
        );
        result = String::flatten_isolate_string_direct_handle(isolate, result, AllocationType::Young);
        let mut length: usize = 0;
        rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, utf8 = result.to_c_string(length.p()));
        Name::adopt(ret, length, utf8.release());
    }
}

pub unsafe fn create_frame_from_internal(
    frames: DirectHandle<FixedArray>,
    index: u32,
    isolate: Ptr<isolate::Isolate>,
    store: Ptr<StoreImpl>,
) -> unique_ptr<Frame, destroyer> {
    let frame = <DirectHandle<CallSiteInfo>>::with_object(
        cast::<CallSiteInfo, Object, _, Tagged<CallSiteInfo>>(frames.get(index)),
        isolate,
    );
    let instance = <DirectHandle<WasmInstanceObject>>::with_object(frame.get_wasm_instance(), isolate);
    let func_index = frame.get_wasm_function_index();
    let module_offset = CallSiteInfo::get_source_position(frame) as usize;
    let module = instance.trusted_data(IsolateForSandbox::from_isolate(isolate)).module();
    let func_offset = module_offset.wrapping_sub(get_wasm_function_offset(module, func_index) as usize);
    let p = rt::operator_new_nothrow(size_of::<FrameImpl>()).cast::<FrameImpl>();
    rt::temp!(t, unique_ptr<Instance, destroyer>);
    if !p.is_null() {
        *t.p().m() = get_instance(store, instance);
        *p.m() = FrameImpl::new(t.live(), func_index, func_offset, module_offset);
    }
    unique_ptr::with_ptr(seal_mut::<Frame, _>(p))
}

impl Trap {
    /// may be null
    pub unsafe fn origin(&self) -> unique_ptr<Frame, destroyer> {
        let isolate = impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).isolate();
        PtrComprCageAccessScope::new(impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).isolate());
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let frames = <DirectHandle<FixedArray>>::from_handle(
            isolate.get_simple_stack_trace(impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).v8_object()),
        );
        if *Ptr::to(&mut frames.ulength()).value_move() == 0 {
            return unique_ptr::new();
        }
        create_frame_from_internal(frames, 0, isolate, impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).store())
    }

    /// may be empty, origin first
    pub unsafe fn trace(&self, ret: Ptr<vec<unique_ptr<Frame, destroyer>>>) {
        let isolate = impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let frames = <DirectHandle<FixedArray>>::from_handle(
            isolate.get_simple_stack_trace(impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).v8_object()),
        );
        let num_frames = *Ptr::to(&mut frames.ulength()).value_move();
        // {num_frames} can be 0; the code below can handle that case.
        vec::make_uninitialized(ret, num_frames as usize);
        let _result = rt::guard(ret);
        for i in 0..num_frames {
            rt::scoped!(unique_ptr<Frame, destroyer>, t = create_frame_from_internal(frames, i, isolate, impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).store()));
            ret.index_mut(i as usize).assign_move::<(), (), ()>(t.p());
        }
        core::mem::forget(_result);
    }
}

impl Foreign {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, RefImpl<Self, JSReceiver>>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).copy_2()
    }

    pub unsafe fn make(store_abs: Ptr<Store>) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<_, StoreImpl>(store_abs);
        let _isolate_scope = rt::scoped(IsolateScope::new(store.isolate()));
        let isolate = store.i_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let obj = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        RefImpl::make_js_receiver(store, DirectHandle::from_direct_handle_js_object(obj))
    }
}

impl Module {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, RefImpl<Self, WasmModuleObject>>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        impl_::<_, RefImpl<Self, WasmModuleObject>>(self.p()).copy()
    }

    pub unsafe fn validate(store_abs: Ptr<Store>, binary: Ptr<Name>) -> bool {
        let isolate = impl_mut::<_, StoreImpl>(store_abs).i_isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let bytes = vector_of_with_size::<u8>(binary.get().cast(), binary.size());
        let features = WasmEnabledFeatures::from_isolate(isolate);
        rt::scoped!(CompileTimeImports, imports = CompileTimeImports::new());
        rt::temp!(t, CompileTimeImports);
        get_wasm_engine().sync_validate(
            isolate,
            features,
            {
                t.p().construct_move(imports.p());
                t.live()
            },
            bytes,
        )
    }

    pub unsafe fn make(store_abs: Ptr<Store>, binary: Ptr<Name>) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<_, StoreImpl>(store_abs);
        let isolate = store.i_isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(store.isolate()));
        let _scope = rt::scoped(HandleScope::new(isolate));
        check_and_handle_interrupts(isolate);
        rt::local!(bytes, UniqueArray<u8>);
        {
            rt::object!(UniqueArray<u8>, t = unique_copy_of_with_size::<u8>(binary.get().cast(), binary.size()));
            bytes.construct_2(t);
        }
        let _bytes = rt::guard(bytes);
        let features = WasmEnabledFeatures::from_isolate(isolate);
        rt::scoped!(CompileTimeImports, imports = CompileTimeImports::new());
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"ignored".p()));
        let mut module = <DirectHandle<WasmModuleObject>>::new();
        if {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8>);
            !get_wasm_engine()
                .sync_compile(
                    isolate,
                    features,
                    {
                        t.p().construct_move(imports.p());
                        t.live()
                    },
                    thrower.p(),
                    {
                        t_2.p().construct(bytes);
                        t_2.live()
                    },
                    string_view::new(),
                    MaybeDirectHandle::new(),
                )
                .to_handle(module.p())
        } {
            thrower.reset(); // The API provides no way to expose the error.
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        RefImpl::make(store, module)
    }

    pub unsafe fn imports(&self, ret: Ptr<vec<unique_ptr<ImportType, destroyer>>>) {
        let isolate = impl_::<_, RefImpl<Self, WasmModuleObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = impl_::<_, RefImpl<Self, WasmModuleObject>>(self.p()).v8_object().native_module()
        );
        let module = native_module.arrow_mut().module();
        let wire_bytes = native_module.arrow_mut().wire_bytes();
        let import_table = module.import_table.p();
        let size = import_table.size();
        vec::make_uninitialized(ret, size);
        let _imports = rt::guard(ret);
        let mut i: u32 = 0;
        while (i as usize) < size {
            {
                let imp = import_table.index(i as usize);
                rt::object!(Name, module_name = get_name_from_wire_bytes(imp.module_name, wire_bytes));
                rt::object!(Name, name = get_name_from_wire_bytes(imp.field_name, wire_bytes));
                rt::scoped!(unique_ptr<ExternType, destroyer>, type_ = get_import_export_type(module, imp.kind, imp.index));
                rt::scoped!(unique_ptr<ImportType, destroyer>, t = ImportType::make(module_name, name, type_.p()));
                ret.index_mut(i as usize).assign_move::<(), (), ()>(t.p());
            }
            i = i.wrapping_add(1);
        }
        core::mem::forget(_imports);
    }
}

pub unsafe fn exports_impl(
    ret: Ptr<vec<unique_ptr<ExportType, destroyer>>>,
    module_obj: DirectHandle<WasmModuleObject>,
) {
    rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_obj.native_module());
    let module = native_module.arrow_mut().module();
    let wire_bytes = native_module.arrow_mut().wire_bytes();
    let export_table = module.export_table.p();
    let size = export_table.size();
    vec::make_uninitialized(ret, size);
    let _exports = rt::guard(ret);
    let mut i: u32 = 0;
    while (i as usize) < size {
        {
            let exp = export_table.index(i as usize);
            rt::object!(Name, name = get_name_from_wire_bytes(exp.name, wire_bytes));
            rt::scoped!(unique_ptr<ExternType, destroyer>, type_ = get_import_export_type(module, exp.kind, exp.index));
            rt::scoped!(unique_ptr<ExportType, destroyer>, t = ExportType::make(name, type_.p()));
            ret.index_mut(i as usize).assign_move::<(), (), ()>(t.p());
        }
        i = i.wrapping_add(1);
    }
    core::mem::forget(_exports);
}

impl Module {
    pub unsafe fn exports(&self, ret: Ptr<vec<unique_ptr<ExportType, destroyer>>>) {
        let isolate = impl_::<_, RefImpl<Self, WasmModuleObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        exports_impl(ret, impl_::<_, RefImpl<Self, WasmModuleObject>>(self.p()).v8_object());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn serialize(&self, ret: Ptr<Name>) {
        let isolate = impl_::<_, RefImpl<Self, WasmModuleObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = impl_::<_, RefImpl<Self, WasmModuleObject>>(self.p()).v8_object().native_module()
        );
        native_module.arrow_mut().compilation_state().tier_up_all_functions();
        let wire_bytes = native_module.arrow_mut().wire_bytes();
        let binary_size = wire_bytes.size();
        rt::object!(serializer = WasmSerializer::construct(native_module.raw()));
        let serial_size = serializer.get_serialized_native_module_size();
        let size_size = LEBHelper::sizeof_u64v(binary_size);
        Name::make_uninitialized(ret, size_size.wrapping_add(binary_size).wrapping_add(serial_size));
        let _buffer = rt::guard(ret);
        let mut ptr = ret.get_mut();
        LEBHelper::write_u64v(ptr.p().cast(), binary_size);
        rt::memcpy(ptr.cast::<rt::c_void>(), wire_bytes.begin().cast::<rt::c_void>(), binary_size);
        ptr = ptr.add(binary_size);
        if !serializer.serialize_native_module(Vector::with_data(ptr.cast(), serial_size)) {
            // Serialization fails if no TurboFan code is present. This may happen
            // because the module does not have any functions, or because another thread
            // modifies the {NativeModule} concurrently. In this case, the serialized
            // module just contains the wire bytes.
            {
                rt::object!(t = Name::make_uninitialized(size_size.wrapping_add(binary_size)));
                ret.assign_move(t);
            }
            let mut pointer = ret.get_mut();
            LEBHelper::write_u64v(pointer.p().cast(), binary_size);
            rt::memcpy(pointer.cast::<rt::c_void>(), wire_bytes.begin().cast::<rt::c_void>(), binary_size);
        }
        core::mem::forget(_buffer);
    }

    pub unsafe fn deserialize(store_abs: Ptr<Store>, serialized: Ptr<Name>) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<_, StoreImpl>(store_abs);
        let isolate = store.i_isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(store.isolate()));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut ptr = serialized.get();
        let binary_size = read_leb_u64(ptr.p());
        let size_size: isize = rt::ptr_diff(ptr, serialized.get());
        let serial_size = serialized.size().wrapping_sub(size_size as usize).wrapping_sub(binary_size);
        rt::local!(wire_bytes, UniqueArray<u8>);
        {
            rt::object!(UniqueArray<u8>, t = unique_copy_of_with_size::<u8>(ptr.cast(), binary_size));
            wire_bytes.construct_2(t);
        }
        let _wire_bytes = rt::guard(wire_bytes);
        let mut module_obj = <DirectHandle<WasmModuleObject>>::new();
        if serial_size > 0 {
            // The C-API does not allow passing compile imports.
            // We thus use an empty `CompileTimeImports` object, analogous to module
            // creation.
            rt::scoped!(CompileTimeImports, compile_imports = CompileTimeImports::new());
            let features = WasmEnabledFeatures::from_isolate(isolate);
            if !deserialize_native_module(
                isolate,
                features,
                Vector::with_data(ptr.add(binary_size).cast(), serial_size),
                wire_bytes,
                compile_imports.p(),
                string_view::new(),
            )
            .to_handle(module_obj.p())
            {
                // We were given a serialized module, but failed to deserialize. Report
                // this as an error.
                return unique_ptr::from_ptrrtcvoid(Ptr::null());
            }
        } else {
            // No serialized module was given. This is fine, just create a module from
            // scratch.
            rt::object!(mut binary = Name::make_uninitialized(binary_size));
            rt::memcpy(binary.get_mut().cast::<rt::c_void>(), ptr.cast::<rt::c_void>(), binary_size);
            return Self::make(store_abs, binary.p());
        }
        RefImpl::make(store, module_obj)
    }
}

impl Shared {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, Name>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }
}

impl Module {
    pub unsafe fn share(&self) -> unique_ptr<Shared, destroyer> {
        let p = rt::operator_new(size_of::<Name>()).cast::<Name>();
        self.serialize(p);
        let shared = seal_mut::<Shared, _>(p);
        make_own(shared)
    }

    pub unsafe fn obtain(store: Ptr<Store>, shared: Ptr<Shared>) -> unique_ptr<Self, destroyer> {
        Self::deserialize(store, impl_::<_, Name>(shared))
    }
}

impl Extern {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, RefImpl<Self, JSReceiver>>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).copy_2()
    }

    pub unsafe fn kind(&self) -> ExternKind {
        let isolate = impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let obj = impl_::<_, RefImpl<Self, JSReceiver>>(self.p()).v8_object();
        if WasmExternalFunction::is_wasm_external_function(TaggedObject::from_tagged_impl(obj.deref().base.base)) {
            return ExternKind::FUNC;
        }
        if is_wasm_global_object_heap_object(obj.deref().base) {
            return ExternKind::GLOBAL;
        }
        if is_wasm_table_object_heap_object(obj.deref().base) {
            return ExternKind::TABLE;
        }
        if is_wasm_memory_object_heap_object(obj.deref().base) {
            return ExternKind::MEMORY;
        }
        unreachable!()
    }

    pub unsafe fn type_(&self) -> unique_ptr<ExternType, destroyer> {
        match self.kind() {
            ExternKind::FUNC => {
                unique_ptr::<ExternType, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(self.func().type_()).0))
            }
            ExternKind::GLOBAL => {
                unique_ptr::<ExternType, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(self.global().type_()).0))
            }
            ExternKind::TABLE => {
                unique_ptr::<ExternType, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(self.table().type_()).0))
            }
            ExternKind::MEMORY => {
                unique_ptr::<ExternType, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(self.memory().type_()).0))
            }
        }
    }

    pub unsafe fn func_mut(&self) -> Ptr<Func> {
        if matches!(self.kind(), ExternKind::FUNC) { self.p().cast() } else { Ptr::null() }
    }

    pub unsafe fn global_mut(&self) -> Ptr<Global> {
        if matches!(self.kind(), ExternKind::GLOBAL) { self.p().cast() } else { Ptr::null() }
    }

    pub unsafe fn table_mut(&self) -> Ptr<Table> {
        if matches!(self.kind(), ExternKind::TABLE) { self.p().cast() } else { Ptr::null() }
    }

    pub unsafe fn memory_mut(&self) -> Ptr<Memory> {
        if matches!(self.kind(), ExternKind::MEMORY) { self.p().cast() } else { Ptr::null() }
    }

    pub unsafe fn func(&self) -> Ptr<Func> {
        if matches!(self.kind(), ExternKind::FUNC) { self.p().cast() } else { Ptr::null() }
    }

    pub unsafe fn global(&self) -> Ptr<Global> {
        if matches!(self.kind(), ExternKind::GLOBAL) { self.p().cast() } else { Ptr::null() }
    }

    pub unsafe fn table(&self) -> Ptr<Table> {
        if matches!(self.kind(), ExternKind::TABLE) { self.p().cast() } else { Ptr::null() }
    }

    pub unsafe fn memory(&self) -> Ptr<Memory> {
        if matches!(self.kind(), ExternKind::MEMORY) { self.p().cast() } else { Ptr::null() }
    }
}

pub unsafe fn extern_to_v8(ex: Ptr<Extern>) -> DirectHandle<JSReceiver> {
    impl_::<_, RefImpl<Extern, JSReceiver>>(ex).v8_object()
}

impl Func {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, RefImpl<Self, JSFunction>>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> { impl_::<_, RefImpl<Self, JSFunction>>(self.p()).copy() }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncData {
    pub store: Ptr<Store>,
    pub type_: unique_ptr<FuncType, destroyer>,
    pub kind: FuncDataKind,
    pub callback: Option<unsafe fn(*const vec<Val>, *mut vec<Val>) -> unique_ptr<Trap, destroyer>>,
    pub finalizer: Option<unsafe fn(*mut rt::c_void)>,
    pub env: Ptr<rt::c_void>,
}

#[cfg(not(feature = "libv8.so"))]
impl FuncData {
    #[inline(always)]
    pub unsafe fn callback_with_env(
        &self,
    ) -> Ptr<Option<unsafe fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> unique_ptr<Trap, destroyer>>> {
        Ptr::new(
            &raw const self.callback
                as *mut Option<
                    unsafe fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> unique_ptr<Trap, destroyer>,
                >,
        )
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FuncDataKind {
    Callback,
    CallbackWithEnv,
}

impl FuncData {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::WasmFuncData;

    #[inline]
    pub unsafe fn new(store: Ptr<Store>, type_: Ptr<FuncType>, kind: FuncDataKind) -> Self {
        Self { store, type_: type_.copy(), kind, callback: None, finalizer: None, env: Ptr::null() }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.finalizer.is_some() {
            rt::known(self.finalizer)(self.env.raw());
        }
        self.type_.destroy::<(), (), (), ()>();
    }
}

rt::forward!(FuncData as NewWith3Values<Ptr<Store>, Ptr<FuncType>, FuncDataKind>: new(store: Ptr<Store>, type_: Ptr<FuncType>, kind: FuncDataKind) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureHelper {
    pub _empty: u8,
}

impl SignatureHelper {
    #[inline]
    pub unsafe fn canonicalize(type_: Ptr<FuncType>) -> CanonicalTypeIndex {
        rt::scoped!(vector<ValueType, allocator<ValueType>>, types = vector::<ValueType, allocator<ValueType>>::new());
        types.reserve(type_.results().size().wrapping_add(type_.params().size()));
        // TODO(jkummerow): Consider making vec<> range-based for-iterable.
        let mut i: usize = 0;
        while i < type_.results().size() {
            types.push_back_move(wasm_val_kind_to_v8(type_.results().index(i).kind()));
            i += 1;
        }
        let mut i: usize = 0;
        while i < type_.params().size() {
            types.push_back_move(wasm_val_kind_to_v8(type_.params().index(i).kind()));
            i += 1;
        }
        let mut non_canonical_sig = FunctionSig::new(type_.results().size(), type_.params().size(), types.data_mut());
        get_type_canonicalizer().add_recursive_group(non_canonical_sig.p())
    }

    #[inline]
    pub unsafe fn from_v8_sig(sig: Ptr<CanonicalSig>) -> unique_ptr<FuncType, destroyer> {
        let result_arity = sig.return_count() as i32;
        let param_arity = sig.parameter_count() as i32;
        rt::object!(mut results = vec::<unique_ptr<ValType, destroyer>>::make_uninitialized(result_arity as usize));
        rt::object!(mut params = vec::<unique_ptr<ValType, destroyer>>::make_uninitialized(param_arity as usize));
        for i in 0..result_arity {
            rt::scoped!(unique_ptr<ValType, destroyer>, t = ValType::make(v8_value_type_to_wasm_canonical_value_type(sig.get_return(i as usize))));
            results.index_mut(i as usize).assign_move::<(), (), ()>(t.p());
        }
        for i in 0..param_arity {
            rt::scoped!(unique_ptr<ValType, destroyer>, t = ValType::make(v8_value_type_to_wasm_canonical_value_type(sig.get_param(i as usize))));
            params.index_mut(i as usize).assign_move::<(), (), ()>(t.p());
        }
        FuncType::make(params.p(), results.p())
    }

    #[inline]
    pub unsafe fn get_sig(function: DirectHandle<JSFunction>) -> Ptr<CanonicalSig> {
        cast::<WasmCapiFunction, JSFunction, _, Tagged<WasmCapiFunction>>(function.deref()).sig()
    }
}

pub unsafe fn make_func(store_abs: Ptr<Store>, mut data: shared_ptr<FuncData>) -> unique_ptr<Func, destroyer> {
    let _data = rt::guard(data.p());
    let store = impl_mut::<_, StoreImpl>(store_abs);
    let isolate = store.i_isolate();
    let _isolate_scope = rt::scoped(IsolateScope::new(store.isolate()));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    check_and_handle_interrupts(isolate);
    let embedder_data = DirectHandleFuncData::from_handle(CppGCManaged::<FuncData>::create(
        isolate,
        size_of::<FuncData>(),
        shared_ptr::new_copy(data),
        AllocationType::Young,
    ));
    let sig_index = SignatureHelper::canonicalize(data.type_.get());
    let sig = get_type_canonicalizer().lookup_function_signature(sig_index);
    let function = WasmCapiFunction::make(
        isolate,
        rt::fn_address(FuncData::v8_callback as unsafe fn(usize, usize) -> usize),
        <DirectHandle<CppGCManagedBase>>::from_direct_handle_func_data(embedder_data),
        sig,
    );
    trusted_cast::<WasmImportData, Union<WasmTrustedInstanceData, WasmImportData>, _, Tagged<WasmImportData>>(
        function.shared().wasm_capi_function_data().internal().implicit_arg(),
    )
    .set_callable(TaggedUnion::from_tagged(function.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    let mut func = RefImpl::<Func, JSFunction>::make(
        store,
        <DirectHandle<JSFunction>>::from_direct_handle_wasm_capi_function(function),
    );
    let _func = rt::guard(func.p());
    core::mem::forget(_func);
    func
}

impl Func {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make(
        store: Ptr<Store>,
        type_: Ptr<FuncType>,
        callback: Option<unsafe fn(*const vec<Val>, *mut vec<Val>) -> unique_ptr<Trap, destroyer>>,
    ) -> unique_ptr<Self, destroyer> {
        rt::scoped!(
            shared_ptr<FuncData>,
            data = make_shared_with_3_args::<FuncData, _, _, _, _, _>(store, type_, FuncDataKind::Callback)
        );
        data.m().callback = callback;
        make_func(store, shared_ptr::new_copy(data))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_with_env(
        store: Ptr<Store>,
        type_: Ptr<FuncType>,
        callback: Option<unsafe fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> unique_ptr<Trap, destroyer>>,
        env: Ptr<rt::c_void>,
        finalizer: Option<unsafe fn(*mut rt::c_void)>,
    ) -> unique_ptr<Self, destroyer> {
        rt::scoped!(
            shared_ptr<FuncData>,
            data = make_shared_with_3_args::<FuncData, _, _, _, _, _>(store, type_, FuncDataKind::CallbackWithEnv)
        );
        *data.callback_with_env().m() = callback;
        data.m().env = env;
        data.m().finalizer = finalizer;
        make_func(store, shared_ptr::new_copy(data))
    }

    pub unsafe fn type_(&self) -> unique_ptr<FuncType, destroyer> {
        let isolate = impl_::<_, RefImpl<Self, JSFunction>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let func = impl_::<_, RefImpl<Self, JSFunction>>(self.p()).v8_object();
        if WasmCapiFunction::is_wasm_capi_function(TaggedObject::from_tagged_impl(func.deref().base.base)) {
            return SignatureHelper::from_v8_sig(SignatureHelper::get_sig(func));
        }
        // DCHECK(i::WasmExportedFunction::is_wasm_exported_function(*func));
        let function = cast::<WasmExportedFunction, JSFunction, _, DirectHandle<WasmExportedFunction>>(func);
        let data = function.shared().wasm_exported_function_data();
        function_sig_to_func_type(data.instance_data().module().functions.index(data.function_index() as usize).sig)
    }

    pub unsafe fn param_arity(&self) -> usize {
        let isolate = impl_::<_, RefImpl<Self, JSFunction>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let func = impl_::<_, RefImpl<Self, JSFunction>>(self.p()).v8_object();
        if WasmCapiFunction::is_wasm_capi_function(TaggedObject::from_tagged_impl(func.deref().base.base)) {
            return SignatureHelper::get_sig(func).parameter_count();
        }
        // DCHECK(i::WasmExportedFunction::is_wasm_exported_function(*func));
        let function = cast::<WasmExportedFunction, JSFunction, _, DirectHandle<WasmExportedFunction>>(func);
        let data = function.shared().wasm_exported_function_data();
        let sig = data.instance_data().module().functions.index(data.function_index() as usize).sig;
        sig.parameter_count()
    }

    pub unsafe fn result_arity(&self) -> usize {
        let isolate = impl_::<_, RefImpl<Self, JSFunction>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let func = impl_::<_, RefImpl<Self, JSFunction>>(self.p()).v8_object();
        if WasmCapiFunction::is_wasm_capi_function(TaggedObject::from_tagged_impl(func.deref().base.base)) {
            return SignatureHelper::get_sig(func).return_count();
        }
        // DCHECK(i::WasmExportedFunction::is_wasm_exported_function(*func));
        let function = cast::<WasmExportedFunction, JSFunction, _, DirectHandle<WasmExportedFunction>>(func);
        let data = function.shared().wasm_exported_function_data();
        let sig = data.instance_data().module().functions.index(data.function_index() as usize).sig;
        sig.return_count()
    }
}

pub unsafe fn v8_ref_value_to_wasm(
    store: Ptr<StoreImpl>,
    mut value: DirectHandle<Object, Handle<Object>>,
) -> unique_ptr<Ref, destroyer> {
    if is_null_object(value.deref_object()) || is_wasm_null(value.deref_object()) {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    if is_wasm_func_ref(value.deref_object()) {
        let isolate = store.i_isolate();
        value = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_function(
            WasmInternalFunction::get_or_create_external(direct_handle_tagged(
                cast::<WasmFuncRef, Object, _, Tagged<WasmFuncRef>>(value.deref_object())
                    .internal(IsolateForSandbox::from_isolate(isolate)),
                isolate,
            )),
        );
    }
    RefImpl::make_js_receiver(store, cast::<JSReceiver, Object, _, _>(value))
}

pub unsafe fn wasm_ref_to_wasm_value(
    isolate: Ptr<isolate::Isolate>,
    ref_: Ptr<Ref>,
    use_wasm_null: bool,
) -> TaggedObject {
    if ref_.is_null() {
        return if use_wasm_null {
            cast::<Object, WasmNull, _, TaggedObject>(isolate.factory().wasm_null().deref())
        } else {
            cast::<Object, Null, _, TaggedObject>(isolate.factory().null_value().deref())
        };
    }
    let obj = impl_::<_, RefImpl<Ref, JSReceiver>>(ref_).v8_object().deref();
    if use_wasm_null {
        check!(
            WasmExternalFunction::is_wasm_external_function(TaggedObject::from_tagged_impl(obj.base.base)),
            c"i::WasmExternalFunction::IsWasmExternalFunction(obj)"
        );
        return TaggedObject::from_tagged_impl(
            cast::<WasmExternalFunction, JSReceiver, _, Tagged<WasmExternalFunction>>(obj).func_ref().base.base,
        );
    }
    TaggedObject::from_tagged_impl(obj.base.base)
}

pub unsafe fn prepare_function_data(
    isolate: Ptr<isolate::Isolate>,
    function_data: DirectHandle<WasmExportedFunctionData>,
    sig: Ptr<CanonicalSig>,
) {
    // If the data is already populated, return immediately.
    // TODO(saelo): We need to use full pointer comparison here while not all Code
    // objects have migrated into trusted space.
    if !function_data
        .c_wrapper_code(IsolateForSandbox::from_isolate(isolate))
        .base
        .base
        .safe_equals(isolate.builtins().code_handle(builtin::Illegal).deref().base.base)
    {
        return;
    }
    // Compile wrapper code.
    let wrapper_code = <DirectHandle<Code>>::from_handle(compile_c_wasm_entry(isolate, sig));
    function_data.set_c_wrapper_code(wrapper_code.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    // Compute packed args size.
    function_data.set_packed_args_size(CWasmArgumentsPacker::total_size(sig));
}

pub unsafe fn push_args(
    sig: Ptr<CanonicalSig>,
    args: Ptr<vec<Val>>,
    packer: Ptr<CWasmArgumentsPacker>,
    store: Ptr<StoreImpl>,
) {
    let mut i: usize = 0;
    while i < sig.parameter_count() {
        let type_ = sig.get_param(i);
        match type_.kind() {
            ValueKind::I32 => {
                packer.push(args.index(i).i32());
            }
            ValueKind::I64 => {
                packer.push(args.index(i).i64());
            }
            ValueKind::F32 => {
                packer.push(args.index(i).f32());
            }
            ValueKind::F64 => {
                packer.push(args.index(i).f64());
            }
            ValueKind::Ref | ValueKind::RefNull => {
                // TODO(14034): Make sure this works for all heap types.
                packer
                    .push(wasm_ref_to_wasm_value(store.i_isolate(), args.index(i).ref_(), type_.use_wasm_null()).ptr());
            }
            ValueKind::S128 => {
                // TODO(14034): Implement.
                unimplemented!();
            }
            ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                unreachable!();
            }
        }
        i += 1;
    }
}

pub unsafe fn pop_args(
    sig: Ptr<CanonicalSig>,
    results: Ptr<vec<Val>>,
    packer: Ptr<CWasmArgumentsPacker>,
    store: Ptr<StoreImpl>,
) {
    packer.reset();
    let isolate = store.i_isolate();
    rt::scoped!(DirectHandleVector<Object, Handle<Object>>, ref_values = DirectHandleVector::<Object, Handle<Object>>::new(isolate));
    let mut i: usize = 0;
    while i < sig.return_count() {
        let type_ = sig.get_return(i);
        match type_.kind() {
            ValueKind::I32 => {
                rt::scoped!(Val, t = Val::with_i32(packer.pop::<i32>()));
                results.index_mut(i).assign_move(t.p());
            }
            ValueKind::I64 => {
                rt::scoped!(Val, t = Val::with_isize(packer.pop::<isize>()));
                results.index_mut(i).assign_move(t.p());
            }
            ValueKind::F32 => {
                rt::scoped!(Val, t = Val::with_f32(packer.pop::<f32>()));
                results.index_mut(i).assign_move(t.p());
            }
            ValueKind::F64 => {
                rt::scoped!(Val, t = Val::with_f64(packer.pop::<f64>()));
                results.index_mut(i).assign_move(t.p());
            }
            ValueKind::Ref | ValueKind::RefNull => {
                let raw = packer.pop::<usize>();
                ref_values.emplace_back(TaggedObject::with_usize(raw), isolate);
            }
            ValueKind::S128 => {
                // TODO(14034): Implement.
                unimplemented!();
            }
            ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                unreachable!();
            }
        }
        i += 1;
    }
    if ref_values.empty() {
        return;
    }
    let mut ref_index: usize = 0;
    let mut i: usize = 0;
    while i < sig.return_count() {
        if sig.get_return(i).is_ref() {
            // TODO(14034): Make sure this works for all heap types.
            {
                rt::scoped!(unique_ptr<Ref, destroyer>, t = v8_ref_value_to_wasm(store, *ref_values.index_mut(ref_index)));
                rt::scoped!(Val, t_2 = Val::with_ref(t.p()));
                results.index_mut(i).assign_move(t_2.p());
            }
            ref_index = ref_index.wrapping_add(1);
        }
        i += 1;
    }
    // DCHECK_EQ(ref_index, ref_values.size());
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn call_wasm_capi_function(
    data: Tagged<WasmCapiFunctionData>,
    args: Ptr<vec<Val>>,
    results: Ptr<vec<Val>>,
) -> unique_ptr<Trap, destroyer> {
    rt::scoped!(
        CppGCManagedPtr<FuncData>,
        func_data =
            cast::<CppGCManaged<FuncData>, CppGCManagedBase, _, Tagged<CppGCManaged<FuncData>>>(data.embedder_data())
                .ptr::<{ TypeIdForManaged::<FuncData>::VALUE as u32 }>()
    );
    if matches!(func_data.arrow_mut().kind, FuncDataKind::Callback) {
        return rt::known(func_data.arrow_mut().callback)(args.raw(), results.raw());
    }
    // DCHECK(func_data->kind == FuncData::CallbackWithEnv);
    rt::known(*func_data.arrow_mut().callback_with_env())(func_data.arrow_mut().env.raw(), args.raw(), results.raw())
}

pub unsafe fn get_proper_exception(
    isolate: Ptr<isolate::Isolate>,
    maybe_exception: DirectHandle<Object, Handle<Object>>,
) -> DirectHandle<JSReceiver> {
    if is_js_receiver(maybe_exception.deref_object()) {
        return cast::<JSReceiver, Object, _, _>(maybe_exception);
    }
    if is_termination_exception_object(maybe_exception.deref_object()) {
        let mut string = <DirectHandle<String>>::from_handle(
            isolate.factory().new_string_from_ascii_checked(c"TerminationException".p(), AllocationType::Young),
        );
        return DirectHandle::from_handle_js_object(isolate.factory().new_error_js_function_string(
            DirectHandle::from_handle(isolate.error_function()),
            string,
            DirectHandle::new(),
        ));
    }
    let maybe_string = Object::to_string_object_direct_handle(isolate, maybe_exception);
    let mut string = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().empty_string());
    if !maybe_string.to_handle(string.p()) {
        // If converting the {maybe_exception} to string threw another exception,
        // just give up and leave {string} as the empty string.
        isolate.clear_exception();
    }
    // {new_error} cannot fail when its input is a plain String, so we always
    // get an Error object here.
    DirectHandle::from_handle(cast::<JSReceiver, JSObject, _, Handle_2<JSReceiver>>(
        isolate.factory().new_error_js_function_string(
            DirectHandle::from_handle(isolate.error_function()),
            string,
            DirectHandle::new(),
        ),
    ))
}

impl Func {
    pub unsafe fn call(&self, args: Ptr<vec<Val>>, results: Ptr<vec<Val>>) -> unique_ptr<Trap, destroyer> {
        let func = impl_::<_, RefImpl<Self, JSFunction>>(self.p());
        let store = func.store();
        let isolate = store.i_isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(store.isolate()));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let raw_function_data = func.v8_object().shared().get_trusted_data(IsolateForSandbox::from_isolate(isolate));
        // WasmCapiFunctions can be called directly.
        let mut data = <Tagged<WasmCapiFunctionData>>::new();
        if try_cast_tagged_union::<WasmCapiFunctionData, _, _, _, CastTraitsWasmCapiFunctionData, _>(
            raw_function_data,
            data.p(),
        ) {
            return call_wasm_capi_function(data, args, results);
        }
        let function_data = <DirectHandle<WasmExportedFunctionData>>::with_object(
            sbx_cast_union::<WasmExportedFunctionData, _, _, _, CastTraitsWasmExportedFunctionData>(raw_function_data),
            isolate,
        );
        let instance_data =
            <DirectHandle<WasmTrustedInstanceData>>::with_object(function_data.instance_data(), isolate);
        let function_index = function_data.function_index();
        let module = instance_data.module();
        // Caching {sig} would reduce overhead substantially.
        let sig = get_type_canonicalizer().lookup_function_signature(
            module.canonical_sig_id(module.functions.index(function_index as usize).sig_index),
        );
        prepare_function_data(isolate, function_data, sig);
        let wrapper_code = <DirectHandle<Code>>::with_object(
            function_data.c_wrapper_code(IsolateForSandbox::from_isolate(isolate)),
            isolate,
        );
        let call_target = function_data.internal().call_target();
        rt::object!(packer = CWasmArgumentsPacker::construct(function_data.packed_args_size() as usize));
        push_args(sig, args, packer, store);
        let object_ref: DirectHandle<Object, Handle<Object>>;
        if function_index < module.num_imported_functions as i32 {
            object_ref = direct_handle_tagged::<Object, _, Handle<Object>>(
                instance_data.dispatch_table_for_imports().implicit_arg(function_index),
                isolate,
            );
            if is::<
                Object,
                _,
                CastTraitsImpl<WasmImportData>,
                CastTraitsWasmImportData,
                (),
                _,
                CastTraitsWasmImportData,
                (),
                _,
                _,
                _,
                _,
            >(object_ref.deref_object())
            {
                let import_data =
                    trusted_cast::<WasmImportData, Object, _, Tagged<WasmImportData>>(object_ref.deref_object());
                let jsfunc =
                    cast::<JSFunction, Union<JSReceiver, Undefined>, _, Tagged<JSFunction>>(import_data.callable());
                let mut data = jsfunc.shared().get_trusted_data(IsolateForSandbox::from_isolate(isolate));
                let mut trusted_data = <Tagged<WasmCapiFunctionData>>::new();
                if try_cast_tagged_union::<WasmCapiFunctionData, _, _, _, CastTraitsWasmCapiFunctionData, _>(
                    data,
                    trusted_data.p(),
                ) {
                    return call_wasm_capi_function(trusted_data, args, results);
                }
                // TODO(jkummerow): Imported and then re-exported JavaScript functions
                // are not supported yet. If we support C-API + JavaScript, we'll need
                // to call those here.
                unimplemented!();
            } else {
                // A WasmFunction from another module.
                rt::dcheck!(is_wasm_instance_object(object_ref.deref_object()));
            }
        } else {
            // TODO(42204563): Avoid crashing if the instance object is not available.
            check!(instance_data.has_instance_object(), c"instance_data->has_instance_object()");
            object_ref = DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_instance_object(
                direct_handle_tagged(instance_data.instance_object(), isolate),
            );
        }
        Execution::call_wasm(isolate, wrapper_code, call_target, object_ref, packer.argv());
        if isolate.has_exception() {
            let exception = DirectHandle::<Object, Handle<Object>>::with_object_object(isolate.exception(), isolate);
            isolate.clear_exception();
            return RefImpl::make_js_receiver(store, get_proper_exception(isolate, exception));
        }
        pop_args(sig, results, packer, store);
        unique_ptr::from_ptrrtcvoid(Ptr::null())
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FuncData {
    pub unsafe fn v8_callback(host_data_foreign: usize, argv: usize) -> usize {
        rt::scoped!(
            CppGCManagedPtr<Self>,
            self_ = cast::<CppGCManaged<Self>, Object, _, Tagged<CppGCManaged<Self>>>(TaggedObject::with_usize(
                host_data_foreign
            ))
            .ptr::<{ TypeIdForManaged::<Self>::VALUE as u32 }>()
        );
        let store = impl_mut::<_, StoreImpl>(self_.arrow_mut().store);
        let isolate = store.i_isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(store.isolate()));
        let _scope = rt::scoped(HandleScope::new(isolate));
        isolate.set_context(Tagged::from_tagged(Utils::open_direct_handle_context(store.context().deref()).deref()));
        let param_types = self_.arrow_mut().type_.params();
        let result_types = self_.arrow_mut().type_.results();
        let num_param_types = param_types.size() as i32;
        let num_result_types = result_types.size() as i32;
        rt::object!(mut params = vec::<Val>::make_uninitialized(num_param_types as usize));
        rt::object!(mut results = vec::<Val>::make_uninitialized(num_result_types as usize));
        rt::scoped!(DirectHandleVector<Object, Handle<Object>>, ref_params = DirectHandleVector::<Object, Handle<Object>>::new(isolate));
        let mut p = argv;
        for i in 0..num_param_types {
            match param_types.index(i as usize).kind() {
                ValKind::I32 => {
                    {
                        rt::scoped!(Val, t = Val::with_i32(read_unaligned_value::<i32>(p)));
                        params.index_mut(i as usize).assign_move(t.p());
                    }
                    p = p.wrapping_add(4);
                }
                ValKind::I64 => {
                    {
                        rt::scoped!(Val, t = Val::with_isize(read_unaligned_value::<isize>(p)));
                        params.index_mut(i as usize).assign_move(t.p());
                    }
                    p = p.wrapping_add(8);
                }
                ValKind::F32 => {
                    {
                        rt::scoped!(Val, t = Val::with_f32(read_unaligned_value::<f32>(p)));
                        params.index_mut(i as usize).assign_move(t.p());
                    }
                    p = p.wrapping_add(4);
                }
                ValKind::F64 => {
                    {
                        rt::scoped!(Val, t = Val::with_f64(read_unaligned_value::<f64>(p)));
                        params.index_mut(i as usize).assign_move(t.p());
                    }
                    p = p.wrapping_add(8);
                }
                ValKind::EXTERNREF | ValKind::FUNCREF => {
                    let raw = read_unaligned_value::<usize>(p);
                    p = p.wrapping_add(size_of::<usize>());
                    ref_params.emplace_back(TaggedObject::with_usize(raw), isolate);
                }
            }
        }
        if !ref_params.empty() {
            let mut ref_index: usize = 0;
            for i in 0..num_param_types {
                if param_types.index(i as usize).is_ref() {
                    {
                        rt::scoped!(unique_ptr<Ref, destroyer>, t = v8_ref_value_to_wasm(store, *ref_params.index_mut(ref_index)));
                        rt::scoped!(Val, t_2 = Val::with_ref(t.p()));
                        params.index_mut(i as usize).assign_move(t_2.p());
                    }
                    ref_index = ref_index.wrapping_add(1);
                }
            }
            // DCHECK_EQ(ref_index, ref_params.size());
        }
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = unique_ptr::<Trap, destroyer>::new());
        if matches!(self_.arrow_mut().kind, FuncDataKind::CallbackWithEnv) {
            trap.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(rt::known(*self_.arrow_mut().callback_with_env())(
                    self_.arrow_mut().env.raw(),
                    params.p().raw(),
                    results.p().raw(),
                ))
                .0,
            ));
        } else {
            trap.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(rt::known(self_.arrow_mut().callback)(params.p().raw(), results.p().raw())).0,
            ));
        }
        if trap.to_bool() {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    impl_mut::<_, RefImpl<Trap, JSReceiver>>(trap.get()).v8_object().deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            let ex = isolate.exception();
            isolate.clear_exception();
            return ex.ptr();
        }
        let mut p = argv;
        for i in 0..num_result_types {
            match result_types.index(i as usize).kind() {
                ValKind::I32 => {
                    write_unaligned_value(p, results.index_mut(i as usize).i32());
                    p = p.wrapping_add(4);
                }
                ValKind::I64 => {
                    write_unaligned_value(p, results.index_mut(i as usize).i64());
                    p = p.wrapping_add(8);
                }
                ValKind::F32 => {
                    write_unaligned_value(p, results.index_mut(i as usize).f32());
                    p = p.wrapping_add(4);
                }
                ValKind::F64 => {
                    write_unaligned_value(p, results.index_mut(i as usize).f64());
                    p = p.wrapping_add(8);
                }
                ValKind::EXTERNREF | ValKind::FUNCREF => {
                    let use_wasm_null = matches!(result_types.index(i as usize).kind(), ValKind::FUNCREF);
                    write_unaligned_value(
                        p,
                        wasm_ref_to_wasm_value(isolate, results.index_mut(i as usize).ref_(), use_wasm_null).ptr(),
                    );
                    p = p.wrapping_add(size_of::<usize>());
                }
            }
        }
        NULL_ADDRESS
    }
}

impl Global {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, RefImpl<Self, WasmGlobalObject>>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        impl_::<_, RefImpl<Self, WasmGlobalObject>>(self.p()).copy()
    }

    pub unsafe fn make(store_abs: Ptr<Store>, type_: Ptr<GlobalType>, val: Ptr<Val>) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<_, StoreImpl>(store_abs);
        let _isolate_scope = rt::scoped(IsolateScope::new(store.isolate()));
        let isolate = store.i_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        check_and_handle_interrupts(isolate);
        rt::dcheck!(type_.content().kind() == val.kind() || (type_.content().is_ref() && val.is_ref()));
        let i_type = wasm_val_kind_to_v8(type_.content().kind());
        let is_mutable = matches!(type_.mutability(), Mutability::VAR);
        let offset: i32 = 0;
        let obj = WasmGlobalObject::make(
            isolate,
            DirectHandle::new(),
            MaybeDirectHandle::new(),
            i_type,
            offset,
            is_mutable,
            MaybeDirectHandle::new(),
        )
        .to_handle_checked();
        let mut global = RefImpl::<Self, WasmGlobalObject>::make(store, obj);
        let _global = rt::guard(global.p());
        global.set(val);
        core::mem::forget(_global);
        global
    }

    pub unsafe fn type_(&self) -> unique_ptr<GlobalType, destroyer> {
        let v8_global = impl_::<_, RefImpl<Self, WasmGlobalObject>>(self.p()).v8_object();
        let kind = v8_value_type_to_wasm_value_type(v8_global.unsafe_type());
        let mutability: Mutability = if v8_global.is_mutable() != 0 { Mutability::VAR } else { Mutability::CONST };
        GlobalType::make(Ptr::to(&mut rt::scoped(ValType::make(kind)).0), mutability)
    }

    pub unsafe fn get(&self, ret: Ptr<Val>) {
        let isolate = impl_::<_, RefImpl<Self, WasmGlobalObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let v8_global = impl_::<_, RefImpl<Self, WasmGlobalObject>>(self.p()).v8_object();
        match v8_global.unsafe_type().kind() {
            ValueKind::I32 => {
                *ret.m() = Val::with_i32(v8_global.get_i32());
            }
            ValueKind::I64 => {
                *ret.m() = Val::with_isize(v8_global.get_i64());
            }
            ValueKind::F32 => {
                *ret.m() = Val::with_f32(v8_global.get_f32());
            }
            ValueKind::F64 => {
                *ret.m() = Val::with_f64(v8_global.get_f64());
            }
            ValueKind::Ref | ValueKind::RefNull => {
                // TODO(14034): Handle types other than funcref and externref if needed.
                let store = impl_::<_, RefImpl<Self, WasmGlobalObject>>(self.p()).store();
                let _scope = rt::scoped(HandleScope::new(store.i_isolate()));
                *ret.m() =
                    { Val::with_ref(Ptr::to(&mut rt::scoped(v8_ref_value_to_wasm(store, v8_global.get_ref())).0)) };
            }
            ValueKind::S128 => {
                // TODO(14034): Implement these.
                unimplemented!();
            }
            ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                unreachable!();
            }
        }
    }

    pub unsafe fn set(&self, val: Ptr<Val>) {
        let _isolate_scope =
            rt::scoped(IsolateScope::new(impl_mut::<_, RefImpl<Self, WasmGlobalObject>>(self.p()).store().isolate()));
        let v8_global = impl_mut::<_, RefImpl<Self, WasmGlobalObject>>(self.p()).v8_object();
        match val.kind() {
            ValKind::I32 => {
                v8_global.set_i32(val.i32());
            }
            ValKind::I64 => {
                v8_global.set_i64(val.i64());
            }
            ValKind::F32 => {
                v8_global.set_f32(val.f32());
            }
            ValKind::F64 => {
                v8_global.set_f64(val.f64());
            }
            ValKind::EXTERNREF | ValKind::FUNCREF => {
                let isolate = impl_mut::<_, RefImpl<Self, WasmGlobalObject>>(self.p()).store().i_isolate();
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                let internal = DirectHandle::<Object, Handle<Object>>::with_object_object(
                    wasm_ref_to_wasm_value(isolate, val.ref_(), v8_global.unsafe_type().use_wasm_null()),
                    isolate,
                );
                v8_global.set_ref(internal);
            }
        }
    }
}

impl Table {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, RefImpl<Self, WasmTableObject>>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        impl_::<_, RefImpl<Self, WasmTableObject>>(self.p()).copy()
    }

    pub unsafe fn make(store_abs: Ptr<Store>, type_: Ptr<TableType>, ref_: Ptr<Ref>) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<_, StoreImpl>(store_abs);
        let isolate = store.i_isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(store.isolate()));
        let _scope = rt::scoped(HandleScope::new(isolate));
        check_and_handle_interrupts(isolate);
        // Get "element".
        let i_type: ValueType;
        let canonical_type: CanonicalValueType;
        match type_.element().kind() {
            ValKind::FUNCREF => {
                i_type = WASM_FUNC_REF.to_value_type();
                canonical_type = WASM_FUNC_REF.to_canonical_value_type();
            }
            ValKind::EXTERNREF => {
                // See Engine::make().
                i_type = WASM_EXTERN_REF.to_value_type();
                canonical_type = WASM_EXTERN_REF.to_canonical_value_type();
            }
            _ => {
                unreachable!();
            }
        }
        let limits = type_.limits();
        let minimum = limits.min;
        if minimum > max_table_init_entries() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let maximum = limits.max;
        let mut has_maximum = false;
        if maximum != Limits::new(0, u32::MAX).max {
            has_maximum = true;
            if maximum < minimum {
                return unique_ptr::from_ptrrtcvoid(Ptr::null());
            }
            if maximum > max_table_init_entries() {
                return unique_ptr::from_ptrrtcvoid(Ptr::null());
            }
        }
        let initial_value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            wasm_ref_to_wasm_value(isolate, ref_, i_type.use_wasm_null()),
            isolate,
        );
        let table_obj = WasmTableObject::make(
            isolate,
            DirectHandle::new(),
            i_type,
            canonical_type,
            minimum,
            has_maximum,
            maximum as usize,
            initial_value,
            AddressType::I32,
            Ptr::null(),
            MaybeDirectHandle::new(),
        );
        RefImpl::make(store, table_obj)
    }

    pub unsafe fn type_(&self) -> unique_ptr<TableType, destroyer> {
        let table = impl_::<_, RefImpl<Self, WasmTableObject>>(self.p()).v8_object();
        let min = table.current_length() as u32;
        // Note: The C-API is not updated for memory64 yet; limits use uint32_t. Thus
        // truncate the actual declared maximum to kMaxUint32.
        let max = (MAX_UINT32 as usize)
            .min(Ptr::to(&mut table.maximum_length_u64()).value_or_move_u32(MAX_UINT32_STATIC.p()))
            as u32;
        let mut kind = ValKind::I32;
        match table.unsafe_type().raw_bit_field() {
            5189 => {
                kind = ValKind::FUNCREF;
            }
            6149 => {
                kind = ValKind::EXTERNREF;
            }
            _ => {
                unreachable!();
            }
        }
        TableType::make(Ptr::to(&mut rt::scoped(ValType::make(kind)).0), Limits::new(min, max))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get(&self, index: u32) -> unique_ptr<Ref, destroyer> {
        let isolate = impl_::<_, RefImpl<Self, WasmTableObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let table = impl_::<_, RefImpl<Self, WasmTableObject>>(self.p()).v8_object();
        if index >= table.current_length() as u32 {
            return unique_ptr::new();
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let result = WasmTableObject::get(isolate, table, index);
        v8_ref_value_to_wasm(impl_::<_, RefImpl<Self, WasmTableObject>>(self.p()).store(), result)
    }

    pub unsafe fn set(&self, index: u32, ref_: Ptr<Ref>) -> bool {
        let isolate = impl_mut::<_, RefImpl<Self, WasmTableObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let table = impl_mut::<_, RefImpl<Self, WasmTableObject>>(self.p()).v8_object();
        if index >= table.current_length() as u32 {
            return false;
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let obj_as_wasm = DirectHandle::<Object, Handle<Object>>::with_object_object(
            wasm_ref_to_wasm_value(isolate, ref_, table.unsafe_type().use_wasm_null()),
            isolate,
        );
        let dispatch_table = <DirectHandle<WasmDispatchTable>>::with_object(
            table.trusted_dispatch_table(IsolateForSandbox::from_isolate(isolate)),
            isolate,
        );
        WasmTableObject::set(isolate, table, dispatch_table, index, obj_as_wasm);
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn size(&self) -> u32 {
        let isolate = impl_::<_, RefImpl<Self, WasmTableObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        impl_::<_, RefImpl<Self, WasmTableObject>>(self.p()).v8_object().current_length() as u32
    }

    pub unsafe fn grow(&self, delta: u32, ref_: Ptr<Ref>) -> bool {
        let isolate = impl_mut::<_, RefImpl<Self, WasmTableObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let table = impl_mut::<_, RefImpl<Self, WasmTableObject>>(self.p()).v8_object();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let obj_as_wasm = DirectHandle::<Object, Handle<Object>>::with_object_object(
            wasm_ref_to_wasm_value(isolate, ref_, table.unsafe_type().use_wasm_null()),
            isolate,
        );
        let dispatch_table = <DirectHandle<WasmDispatchTable>>::with_object(
            table.trusted_dispatch_table(IsolateForSandbox::from_isolate(isolate)),
            isolate,
        );
        let result = WasmTableObject::grow(isolate, table, dispatch_table, delta, obj_as_wasm);
        result >= 0
    }
}

impl Memory {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, RefImpl<Self, WasmMemoryObject>>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        impl_::<_, RefImpl<Self, WasmMemoryObject>>(self.p()).copy()
    }

    pub unsafe fn make(store_abs: Ptr<Store>, type_: Ptr<MemoryType>) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<_, StoreImpl>(store_abs);
        let isolate = store.i_isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(store.isolate()));
        let _scope = rt::scoped(HandleScope::new(isolate));
        check_and_handle_interrupts(isolate);
        let limits = type_.limits();
        let minimum = limits.min;
        // The max_mem_pages limit is only spec'ed for JS embeddings, so we'll
        // directly use the maximum pages limit here.
        if minimum as usize > SPEC_MAX_MEMORY32_PAGES {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let maximum = limits.max;
        if maximum != Limits::new(0, u32::MAX).max {
            if maximum < minimum {
                return unique_ptr::from_ptrrtcvoid(Ptr::null());
            }
            if maximum as usize > SPEC_MAX_MEMORY32_PAGES {
                return unique_ptr::from_ptrrtcvoid(Ptr::null());
            }
        }
        // TODO(wasm+): Support shared memory and memory64.
        let shared = SharedFlag::new(false);
        let address_type = AddressType::I32;
        let mut memory_obj = <DirectHandle<WasmMemoryObject>>::new();
        if !WasmMemoryObject::make_i32(
            isolate,
            minimum as i32,
            maximum as i32,
            shared,
            address_type,
            MaybeDirectHandle::new(),
        )
        .to_handle(memory_obj.p())
        {
            return unique_ptr::new();
        }
        RefImpl::make(store, memory_obj)
    }

    pub unsafe fn type_(&self) -> unique_ptr<MemoryType, destroyer> {
        let isolate = impl_::<_, RefImpl<Self, WasmMemoryObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let memory = impl_::<_, RefImpl<Self, WasmMemoryObject>>(self.p()).v8_object();
        let min = (Ptr::to(&mut rt::scoped(memory.backing_store()).0).arrow_mut().byte_length(MEMORY_ORDER_RELAXED)
            / WASM_PAGE_SIZE) as u32;
        let max: u32 = if memory.has_maximum_pages() { memory.maximum_pages() as u32 } else { 0xFFFFFFFF };
        MemoryType::make(Limits::new(min, max))
    }

    pub unsafe fn data(&self) -> Ptr<i8> {
        let isolate = impl_::<_, RefImpl<Self, WasmMemoryObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        Ptr::to(&mut rt::scoped(impl_::<_, RefImpl<Self, WasmMemoryObject>>(self.p()).v8_object().backing_store()).0)
            .arrow_mut()
            .buffer_start()
            .cast()
    }

    pub unsafe fn data_size(&self) -> usize {
        let isolate = impl_::<_, RefImpl<Self, WasmMemoryObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        Ptr::to(&mut rt::scoped(impl_::<_, RefImpl<Self, WasmMemoryObject>>(self.p()).v8_object().backing_store()).0)
            .arrow_mut()
            .byte_length(MEMORY_ORDER_RELAXED)
    }

    pub unsafe fn size(&self) -> u32 {
        let isolate = impl_::<_, RefImpl<Self, WasmMemoryObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        (Ptr::to(&mut rt::scoped(impl_::<_, RefImpl<Self, WasmMemoryObject>>(self.p()).v8_object().backing_store()).0)
            .arrow_mut()
            .byte_length(MEMORY_ORDER_RELAXED)
            / WASM_PAGE_SIZE) as u32
    }

    pub unsafe fn grow(&self, delta: u32) -> bool {
        let isolate = impl_mut::<_, RefImpl<Self, WasmMemoryObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let memory = impl_mut::<_, RefImpl<Self, WasmMemoryObject>>(self.p()).v8_object();
        let old = WasmMemoryObject::grow(isolate, memory, delta, GrowMode::GrowBy);
        old != -1
    }
}

impl Instance {
    pub unsafe fn destroy(&self) {
        let p = impl_mut::<_, RefImpl<Self, WasmInstanceObject>>(self.p());
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }

    pub unsafe fn copy(&self) -> unique_ptr<Self, destroyer> {
        impl_::<_, RefImpl<Self, WasmInstanceObject>>(self.p()).copy()
    }

    pub unsafe fn make(
        store_abs: Ptr<Store>,
        module_abs: Ptr<Module>,
        imports: Ptr<vec<Ptr<Extern>>>,
        trap: Ptr<unique_ptr<Trap, destroyer>>,
    ) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<_, StoreImpl>(store_abs);
        let module = impl_::<_, RefImpl<Module, WasmModuleObject>>(module_abs);
        let isolate = store.i_isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(store.isolate()));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        check_and_handle_interrupts(isolate);
        if !trap.is_null() {
            trap.assign_ptrrtcvoid(Ptr::null());
        }
        rt::object!(vec<unique_ptr<ImportType, destroyer>>, import_types = module_abs.imports());
        let imports_obj = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut i: usize = 0;
        while i < import_types.size() {
            {
                let type_ = import_types.index_mut(i).get();
                let module_str = vec_to_string(isolate, type_.module());
                let name_str = vec_to_string(isolate, type_.name());
                rt::local!(
                    module_it = LookupIterator::construct(
                        isolate,
                        DirectHandle::from_direct_handle_js_object(imports_obj),
                        DirectHandle::from_direct_handle(module_str),
                        LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                    )
                );
                let module_obj: DirectHandle<JSObject>;
                if JSReceiver::has_property(module_it).to_checked() {
                    module_obj =
                        <DirectHandle<JSObject>>::from_handle(cast::<JSObject, Object, _, Handle_2<JSObject>>(
                            Object::get_property(module_it, false).to_handle_checked_2(),
                        ));
                } else {
                    module_obj = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
                        DirectHandle::from_handle(isolate.object_function()),
                        AllocationType::Young,
                        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                    ));
                    ignore(Object::set_property_isolate(
                        isolate,
                        DirectHandle::from_direct_handle_js_object(imports_obj),
                        DirectHandle::from_direct_handle(module_str),
                        DirectHandle::from_direct_handle_js_object(module_obj),
                        StoreOrigin::MaybeKeyed,
                        nothing::<ShouldThrow>(),
                    ));
                }
                ignore(Object::set_property_isolate(
                    isolate,
                    DirectHandle::from_direct_handle_js_object(module_obj),
                    DirectHandle::from_direct_handle(name_str),
                    DirectHandle::from_direct_handle_js_receiver(
                        impl_mut::<_, RefImpl<Extern, JSReceiver>>(*imports.index_2(i)).v8_object(),
                    ),
                    StoreOrigin::MaybeKeyed,
                    nothing::<ShouldThrow>(),
                ));
            }
            i += 1;
        }
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"instantiation".p()));
        let instance_obj = get_wasm_engine().sync_instantiate(
            isolate,
            thrower.p(),
            module.v8_object(),
            MaybeDirectHandle::from_direct_handle_js_object(imports_obj),
            MaybeDirectHandle::new(),
        );
        if !trap.is_null() {
            if thrower.error() {
                trap.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(RefImpl::<Trap, JSReceiver>::make_js_receiver(
                        store,
                        get_proper_exception(isolate, DirectHandle::from_direct_handle_js_object(thrower.reify())),
                    ))
                    .0,
                ));
                rt::dcheck!(!thrower.error()); // reify() called Reset().
                rt::dcheck!(!isolate.has_exception()); // Hasn't been thrown yet.
                return unique_ptr::new();
            } else if isolate.has_exception() {
                let maybe_exception =
                    DirectHandle::<Object, Handle<Object>>::with_object_object(isolate.exception(), isolate);
                trap.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(RefImpl::<Trap, JSReceiver>::make_js_receiver(
                        store,
                        get_proper_exception(isolate, maybe_exception),
                    ))
                    .0,
                ));
                isolate.clear_exception();
                return unique_ptr::new();
            }
        } else if instance_obj.is_null() {
            // If no {trap} output is specified, silently swallow all errors.
            thrower.reset();
            isolate.clear_exception();
            return unique_ptr::new();
        }
        RefImpl::make(store, instance_obj.to_handle_checked())
    }
}

pub unsafe fn get_instance(
    store: Ptr<StoreImpl>,
    instance: DirectHandle<WasmInstanceObject>,
) -> unique_ptr<Instance, destroyer> {
    RefImpl::make(store, instance)
}

impl Instance {
    pub unsafe fn exports(&self, ret: Ptr<vec<unique_ptr<Extern, destroyer>>>) {
        let instance = impl_::<_, RefImpl<Self, WasmInstanceObject>>(self.p());
        let store = instance.store();
        let isolate = store.i_isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(store.isolate()));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        check_and_handle_interrupts(isolate);
        let instance_obj = instance.v8_object();
        let module_obj = <DirectHandle<WasmModuleObject>>::with_object(instance_obj.module_object(), isolate);
        let exports_obj = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSObject, _, Tagged<JSObject>>(instance_obj.exports_object()),
            isolate,
        );
        rt::object!(vec<unique_ptr<ExportType, destroyer>>, export_types = exports_impl(module_obj));
        rt::object!(mut exports = vec::<unique_ptr<Extern, destroyer>>::make_uninitialized(export_types.size()));
        if !exports.to_bool() {
            vec::<unique_ptr<Extern, destroyer>>::invalid(ret);
            return;
        }
        let mut i: usize = 0;
        while i < export_types.size() {
            let name = export_types.index_mut(i).name();
            let name_str = vec_to_string(isolate, name);
            let obj = DirectHandle::<Object, Handle<Object>>::from_handle(
                Object::get_property_isolate(
                    isolate,
                    DirectHandle::from_direct_handle_js_object(exports_obj),
                    DirectHandle::from_direct_handle(name_str),
                )
                .to_handle_checked_2(),
            );
            let type_ = export_types.index_mut(i).type_();
            match type_.kind() {
                ExternKind::FUNC => {
                    rt::dcheck!(WasmExternalFunction::is_wasm_external_function(obj.deref_object()));
                    rt::scoped!(unique_ptr<Func, destroyer>, t = RefImpl::<Func, JSFunction>::make(store, <DirectHandle<JSFunction>>::from_direct_handle_wasm_external_function(cast::<WasmExternalFunction, Object, _, _>(obj))));
                    exports.index_mut(i).assign(t.p());
                }
                ExternKind::GLOBAL => {
                    rt::scoped!(unique_ptr<Global, destroyer>, t = RefImpl::<Global, WasmGlobalObject>::make(store, cast::<WasmGlobalObject, Object, _, DirectHandle<WasmGlobalObject>>(obj)));
                    exports.index_mut(i).assign(t.p());
                }
                ExternKind::TABLE => {
                    rt::scoped!(unique_ptr<Table, destroyer>, t = RefImpl::<Table, WasmTableObject>::make(store, cast::<WasmTableObject, Object, _, DirectHandle<WasmTableObject>>(obj)));
                    exports.index_mut(i).assign(t.p());
                }
                ExternKind::MEMORY => {
                    rt::scoped!(unique_ptr<Memory, destroyer>, t = RefImpl::<Memory, WasmMemoryObject>::make(store, cast::<WasmMemoryObject, Object, _, DirectHandle<WasmMemoryObject>>(obj)));
                    exports.index_mut(i).assign(t.p());
                }
            }
            i += 1;
        }
        *ret.m() = vec::new_move(exports.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct borrowed_vec {
    pub it: Name,
}

impl borrowed_vec {
    #[inline]
    pub unsafe fn new(v: Ptr<Name>) -> Self { Self { it: Name::new_move(v) } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.it.release();
        self.it.destroy();
    }
}

impl rt::Destroy for borrowed_vec {
    #[inline(always)]
    unsafe fn destroy(this: *mut borrowed_vec) { borrowed_vec::destroy(&*this) }
}

// Byte vectors

#[inline]
pub unsafe fn adopt_byte_vec(ret: Ptr<Name>, v: Ptr<wasm_byte_vec_t>) {
    // Byte vectors

    Name::adopt(ret, v.size, reveal_byte_vec(v.data));
}

#[inline]
pub unsafe fn borrow_byte_vec(ret: Ptr<borrowed_vec>, v: Ptr<wasm_byte_vec_t>) {
    // Byte vectors

    *ret.m() = {
        rt::object!(t = Name::adopt(v.size, reveal_byte_vec(v.data)));
        borrowed_vec::new(t)
    };
}

#[inline]
pub unsafe fn hide_byte_vec_name(v: Ptr<Name>) -> Ptr<wasm_byte_vec_t> {
    // Byte vectors

    v.cast()
}

#[inline]
pub unsafe fn hide_byte_vec(v: Ptr<i8>) -> Ptr<i8> {
    // Byte vectors

    v
}

#[inline]
pub unsafe fn release_byte_vec(v: Ptr<Name>) -> wasm_byte_vec_t {
    // Byte vectors

    let v2 = wasm_byte_vec_t { size: v.size(), data: hide_byte_vec(v.release()) };
    v2
}

#[inline]
pub unsafe fn reveal_byte_vec(v: Ptr<i8>) -> Ptr<i8> {
    // Byte vectors

    v
}

#[unsafe(export_name = "wasm_byte_vec_copy")]
pub unsafe extern "C" fn wasm_byte_vec_copy_c(p0: *mut wasm_byte_vec_t, p1: *const wasm_byte_vec_t) {
    wasm_byte_vec_copy(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_byte_vec_copy(out: Ptr<wasm_byte_vec_t>, v: Ptr<wasm_byte_vec_t>) {
    // Byte vectors

    wasm_byte_vec_new(out, v.size, v.data);
}

#[unsafe(export_name = "wasm_byte_vec_delete")]
pub unsafe extern "C" fn wasm_byte_vec_delete_c(p0: *mut wasm_byte_vec_t) { wasm_byte_vec_delete(Ptr::new(p0)) }

pub unsafe fn wasm_byte_vec_delete(v: Ptr<wasm_byte_vec_t>) {
    // Byte vectors

    rt::object!(Name, t = adopt_byte_vec(v));
}

#[unsafe(export_name = "wasm_byte_vec_new")]
pub unsafe extern "C" fn wasm_byte_vec_new_c(p0: *mut wasm_byte_vec_t, p1: usize, p2: *const i8) {
    wasm_byte_vec_new(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe fn wasm_byte_vec_new(out: Ptr<wasm_byte_vec_t>, size: usize, data: Ptr<i8>) {
    // Byte vectors

    rt::object!(mut v2 = Name::make_uninitialized(size));
    if v2.size() != 0 {
        rt::memcpy(v2.get_mut().cast::<rt::c_void>(), data.cast::<rt::c_void>(), size * size_of::<i8>());
    }
    *out.m() = release_byte_vec(v2.p());
}

#[unsafe(export_name = "wasm_byte_vec_new_empty")]
pub unsafe extern "C" fn wasm_byte_vec_new_empty_c(p0: *mut wasm_byte_vec_t) { wasm_byte_vec_new_empty(Ptr::new(p0)) }

pub unsafe fn wasm_byte_vec_new_empty(out: Ptr<wasm_byte_vec_t>) {
    // Byte vectors

    wasm_byte_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_byte_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_byte_vec_new_uninitialized_c(p0: *mut wasm_byte_vec_t, p1: usize) {
    wasm_byte_vec_new_uninitialized(Ptr::new(p0), p1)
}

pub unsafe fn wasm_byte_vec_new_uninitialized(out: Ptr<wasm_byte_vec_t>, size: usize) {
    // Byte vectors

    rt::object!(t = Name::make_uninitialized(size));
    *out.m() = release_byte_vec(t);
}

// Byte vectors
const _: () = assert!(size_of::<wasm_byte_vec_t>() == size_of::<Name>(), "C/C++ incompatibility");

//
// Runtime Environment

// Configuration

#[inline]
pub unsafe fn adopt_config(x: Ptr<wasm_config_t>) -> unique_ptr<Config, destroyer> {
    //
    // Runtime Environment

    // Configuration

    unique_ptr::<Config, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_own(x)).0))
}

#[inline]
pub unsafe fn hide_config(x: Ptr<Config>) -> Ptr<wasm_config_t> {
    //
    // Runtime Environment

    // Configuration

    x.cast()
}

#[inline]
pub unsafe fn release_config(x: Ptr<unique_ptr<Config, destroyer>>) -> Ptr<wasm_config_t> {
    //
    // Runtime Environment

    // Configuration

    hide_config(x.release())
}

#[unsafe(export_name = "wasm_config_delete")]
pub unsafe extern "C" fn wasm_config_delete_c(p0: *mut wasm_config_t) { wasm_config_delete(Ptr::new(p0)) }

pub unsafe fn wasm_config_delete(x: Ptr<wasm_config_t>) {
    //
    // Runtime Environment

    // Configuration

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_config_t {
    pub _empty: u8,
}

rt::derives!(wasm_config_t as Config);

#[unsafe(export_name = "wasm_config_new")]
pub unsafe extern "C" fn wasm_config_new_c() -> *mut wasm_config_t { wasm_config_new().raw() }

pub unsafe fn wasm_config_new() -> Ptr<wasm_config_t> { release_config(Ptr::to(&mut rt::scoped(Config::make()).0)) }

// Engine

#[inline]
pub unsafe fn hide_engine(x: Ptr<Engine>) -> Ptr<wasm_engine_t> {
    // Engine

    x.cast()
}

#[inline]
pub unsafe fn release_engine(x: Ptr<unique_ptr<Engine, destroyer>>) -> Ptr<wasm_engine_t> {
    // Engine

    hide_engine(x.release())
}

#[unsafe(export_name = "wasm_engine_delete")]
pub unsafe extern "C" fn wasm_engine_delete_c(p0: *mut wasm_engine_t) { wasm_engine_delete(Ptr::new(p0)) }

pub unsafe fn wasm_engine_delete(x: Ptr<wasm_engine_t>) {
    // Engine

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_engine_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_engine_new")]
pub unsafe extern "C" fn wasm_engine_new_c() -> *mut wasm_engine_t { wasm_engine_new().raw() }

pub unsafe fn wasm_engine_new() -> Ptr<wasm_engine_t> {
    release_engine(Ptr::to(&mut rt::scoped(Engine::make(Ptr::to(&mut rt::scoped(Config::make()).0))).0))
}

#[unsafe(export_name = "wasm_engine_new_with_config")]
pub unsafe extern "C" fn wasm_engine_new_with_config_c(p0: *mut wasm_config_t) -> *mut wasm_engine_t {
    wasm_engine_new_with_config(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_engine_new_with_config(config: Ptr<wasm_config_t>) -> Ptr<wasm_engine_t> {
    release_engine(Ptr::to(&mut rt::scoped(Engine::make(Ptr::to(&mut rt::scoped(adopt_config(config)).0))).0))
}

// Stores

#[inline]
pub unsafe fn hide_store(x: Ptr<Store>) -> Ptr<wasm_store_t> {
    // Stores

    x.cast()
}

#[inline]
pub unsafe fn release_store(x: Ptr<unique_ptr<Store, destroyer>>) -> Ptr<wasm_store_t> {
    // Stores

    hide_store(x.release())
}

#[unsafe(export_name = "wasm_store_delete")]
pub unsafe extern "C" fn wasm_store_delete_c(p0: *mut wasm_store_t) { wasm_store_delete(Ptr::new(p0)) }

pub unsafe fn wasm_store_delete(x: Ptr<wasm_store_t>) {
    // Stores

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_store_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_store_new")]
pub unsafe extern "C" fn wasm_store_new_c(p0: *mut wasm_engine_t) -> *mut wasm_store_t {
    wasm_store_new(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_store_new(engine: Ptr<wasm_engine_t>) -> Ptr<wasm_store_t> {
    release_store(Ptr::to(&mut rt::scoped(Store::make(engine.cast())).0))
}

#[inline]
pub unsafe fn hide_mutability(mutability: Mutability) -> u8 { mutability as u8 }

#[inline]
pub unsafe fn reveal_mutability(mutability: u8) -> Mutability { Mutability::from_raw(mutability) }

#[inline]
pub unsafe fn hide_limits(limits: Ptr<Limits>) -> Ptr<wasm_limits_t> { limits.cast() }

#[inline]
pub unsafe fn reveal_limits(limits: wasm_limits_t) -> Limits { Limits::new(limits.min, limits.max) }

#[inline]
pub unsafe fn hide_valkind(kind: ValKind) -> u8 { kind as u8 }

#[inline]
pub unsafe fn reveal_valkind(kind: u8) -> ValKind { ValKind::from_raw(kind) }

#[inline]
pub unsafe fn hide_externkind(kind: ExternKind) -> u8 { kind as u8 }

// Value Types

#[inline]
pub unsafe fn adopt_valtype(x: Ptr<wasm_valtype_t>) -> unique_ptr<ValType, destroyer> {
    // Value Types

    unique_ptr::<ValType, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_own(x)).0))
}

#[inline]
pub unsafe fn adopt_valtype_vec(ret: Ptr<vec<unique_ptr<ValType, destroyer>>>, v: Ptr<wasm_valtype_vec_t>) {
    // Value Types

    vec::adopt(ret, v.size, reveal_valtype_vec(v.data));
}

#[inline]
pub unsafe fn hide_valtype(x: Ptr<ValType>) -> Ptr<wasm_valtype_t> {
    // Value Types

    x.cast()
}

#[inline]
pub unsafe fn hide_valtype_mut(x: Ptr<ValType>) -> Ptr<wasm_valtype_t> {
    // Value Types

    x.cast()
}

#[inline]
pub unsafe fn hide_valtype_vec_vec(v: Ptr<vec<unique_ptr<ValType, destroyer>>>) -> Ptr<wasm_valtype_vec_t> {
    // Value Types

    v.cast()
}

#[inline]
pub unsafe fn hide_valtype_vec(v: Ptr<unique_ptr<ValType, destroyer>>) -> Ptr<Ptr<wasm_valtype_t>> {
    // Value Types

    v.cast()
}

#[inline]
pub unsafe fn release_valtype(x: Ptr<unique_ptr<ValType, destroyer>>) -> Ptr<wasm_valtype_t> {
    // Value Types

    hide_valtype_mut(x.release())
}

#[inline]
pub unsafe fn release_valtype_vec(v: Ptr<vec<unique_ptr<ValType, destroyer>>>) -> wasm_valtype_vec_t {
    // Value Types

    let v2 = wasm_valtype_vec_t { size: v.size(), data: hide_valtype_vec(v.release()) };
    v2
}

#[inline]
pub unsafe fn reveal_valtype_vec(v: Ptr<Ptr<wasm_valtype_t>>) -> Ptr<unique_ptr<ValType, destroyer>> {
    // Value Types

    v.cast()
}

#[unsafe(export_name = "wasm_valtype_copy")]
pub unsafe extern "C" fn wasm_valtype_copy_c(p0: *const wasm_valtype_t) -> *mut wasm_valtype_t {
    wasm_valtype_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_valtype_copy(t: Ptr<wasm_valtype_t>) -> Ptr<wasm_valtype_t> {
    // Value Types

    release_valtype(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_valtype_delete")]
pub unsafe extern "C" fn wasm_valtype_delete_c(p0: *mut wasm_valtype_t) { wasm_valtype_delete(Ptr::new(p0)) }

pub unsafe fn wasm_valtype_delete(x: Ptr<wasm_valtype_t>) {
    // Value Types

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_valtype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_valtype_vec_copy")]
pub unsafe extern "C" fn wasm_valtype_vec_copy_c(p0: *mut wasm_valtype_vec_t, p1: *const wasm_valtype_vec_t) {
    wasm_valtype_vec_copy(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_valtype_vec_copy(out: Ptr<wasm_valtype_vec_t>, v: Ptr<wasm_valtype_vec_t>) {
    // Value Types

    rt::object!(mut v2 = vec::<unique_ptr<ValType, destroyer>>::make_uninitialized(v.size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<ValType, destroyer>, t = adopt_valtype(wasm_valtype_copy(*v.data.add(i))));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_valtype_vec(v2.p());
}

#[unsafe(export_name = "wasm_valtype_vec_delete")]
pub unsafe extern "C" fn wasm_valtype_vec_delete_c(p0: *mut wasm_valtype_vec_t) {
    wasm_valtype_vec_delete(Ptr::new(p0))
}

pub unsafe fn wasm_valtype_vec_delete(v: Ptr<wasm_valtype_vec_t>) {
    // Value Types

    rt::object!(vec<unique_ptr<ValType, destroyer>>, t = adopt_valtype_vec(v));
}

#[unsafe(export_name = "wasm_valtype_vec_new")]
pub unsafe extern "C" fn wasm_valtype_vec_new_c(
    p0: *mut wasm_valtype_vec_t,
    p1: usize,
    p2: *const Ptr<wasm_valtype_t>,
) {
    wasm_valtype_vec_new(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe fn wasm_valtype_vec_new(out: Ptr<wasm_valtype_vec_t>, size: usize, data: Ptr<Ptr<wasm_valtype_t>>) {
    // Value Types

    rt::object!(mut v2 = vec::<unique_ptr<ValType, destroyer>>::make_uninitialized(size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<ValType, destroyer>, t = adopt_valtype(*data.add(i)));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_valtype_vec(v2.p());
}

#[unsafe(export_name = "wasm_valtype_vec_new_empty")]
pub unsafe extern "C" fn wasm_valtype_vec_new_empty_c(p0: *mut wasm_valtype_vec_t) {
    wasm_valtype_vec_new_empty(Ptr::new(p0))
}

pub unsafe fn wasm_valtype_vec_new_empty(out: Ptr<wasm_valtype_vec_t>) {
    // Value Types

    wasm_valtype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_valtype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_valtype_vec_new_uninitialized_c(p0: *mut wasm_valtype_vec_t, p1: usize) {
    wasm_valtype_vec_new_uninitialized(Ptr::new(p0), p1)
}

pub unsafe fn wasm_valtype_vec_new_uninitialized(out: Ptr<wasm_valtype_vec_t>, size: usize) {
    // Value Types

    rt::object!(t = vec::<unique_ptr<ValType, destroyer>>::make_uninitialized(size));
    *out.m() = release_valtype_vec(t);
}

rt::derives!(wasm_valtype_t as ValType);

#[unsafe(export_name = "wasm_valtype_new")]
pub unsafe extern "C" fn wasm_valtype_new_c(p0: u8) -> *mut wasm_valtype_t { wasm_valtype_new(p0).raw() }

pub unsafe fn wasm_valtype_new(k: u8) -> Ptr<wasm_valtype_t> {
    release_valtype(Ptr::to(&mut rt::scoped(ValType::make(reveal_valkind(k))).0))
}

#[unsafe(export_name = "wasm_valtype_kind")]
pub unsafe extern "C" fn wasm_valtype_kind_c(p0: *const wasm_valtype_t) -> u8 { wasm_valtype_kind(Ptr::new(p0)) }

pub unsafe fn wasm_valtype_kind(t: Ptr<wasm_valtype_t>) -> u8 { hide_valkind(t.kind()) }

// Function Types

#[inline]
pub unsafe fn adopt_functype(x: Ptr<wasm_functype_t>) -> unique_ptr<FuncType, destroyer> {
    // Function Types

    unique_ptr::<FuncType, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_own(x)).0))
}

#[inline]
pub unsafe fn adopt_functype_vec(ret: Ptr<vec<unique_ptr<FuncType, destroyer>>>, v: Ptr<wasm_functype_vec_t>) {
    // Function Types

    vec::adopt(ret, v.size, reveal_functype_vec(v.data));
}

#[inline]
pub unsafe fn hide_functype(x: Ptr<FuncType>) -> Ptr<wasm_functype_t> {
    // Function Types

    x.cast()
}

#[inline]
pub unsafe fn hide_functype_mut(x: Ptr<FuncType>) -> Ptr<wasm_functype_t> {
    // Function Types

    x.cast()
}

#[inline]
pub unsafe fn hide_functype_vec(v: Ptr<unique_ptr<FuncType, destroyer>>) -> Ptr<Ptr<wasm_functype_t>> {
    // Function Types

    v.cast()
}

#[inline]
pub unsafe fn release_functype(x: Ptr<unique_ptr<FuncType, destroyer>>) -> Ptr<wasm_functype_t> {
    // Function Types

    hide_functype_mut(x.release())
}

#[inline]
pub unsafe fn release_functype_vec(v: Ptr<vec<unique_ptr<FuncType, destroyer>>>) -> wasm_functype_vec_t {
    // Function Types

    let v2 = wasm_functype_vec_t { size: v.size(), data: hide_functype_vec(v.release()) };
    v2
}

#[inline]
pub unsafe fn reveal_functype_vec(v: Ptr<Ptr<wasm_functype_t>>) -> Ptr<unique_ptr<FuncType, destroyer>> {
    // Function Types

    v.cast()
}

#[unsafe(export_name = "wasm_functype_copy")]
pub unsafe extern "C" fn wasm_functype_copy_c(p0: *const wasm_functype_t) -> *mut wasm_functype_t {
    wasm_functype_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_functype_copy(t: Ptr<wasm_functype_t>) -> Ptr<wasm_functype_t> {
    // Function Types

    release_functype(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_functype_delete")]
pub unsafe extern "C" fn wasm_functype_delete_c(p0: *mut wasm_functype_t) { wasm_functype_delete(Ptr::new(p0)) }

pub unsafe fn wasm_functype_delete(x: Ptr<wasm_functype_t>) {
    // Function Types

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_functype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_functype_vec_copy")]
pub unsafe extern "C" fn wasm_functype_vec_copy_c(p0: *mut wasm_functype_vec_t, p1: *const wasm_functype_vec_t) {
    wasm_functype_vec_copy(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_functype_vec_copy(out: Ptr<wasm_functype_vec_t>, v: Ptr<wasm_functype_vec_t>) {
    // Function Types

    rt::object!(mut v2 = vec::<unique_ptr<FuncType, destroyer>>::make_uninitialized(v.size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<FuncType, destroyer>, t = adopt_functype(wasm_functype_copy(*v.data.add(i))));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_functype_vec(v2.p());
}

#[unsafe(export_name = "wasm_functype_vec_delete")]
pub unsafe extern "C" fn wasm_functype_vec_delete_c(p0: *mut wasm_functype_vec_t) {
    wasm_functype_vec_delete(Ptr::new(p0))
}

pub unsafe fn wasm_functype_vec_delete(v: Ptr<wasm_functype_vec_t>) {
    // Function Types

    rt::object!(vec<unique_ptr<FuncType, destroyer>>, t = adopt_functype_vec(v));
}

#[unsafe(export_name = "wasm_functype_vec_new")]
pub unsafe extern "C" fn wasm_functype_vec_new_c(
    p0: *mut wasm_functype_vec_t,
    p1: usize,
    p2: *const Ptr<wasm_functype_t>,
) {
    wasm_functype_vec_new(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe fn wasm_functype_vec_new(out: Ptr<wasm_functype_vec_t>, size: usize, data: Ptr<Ptr<wasm_functype_t>>) {
    // Function Types

    rt::object!(mut v2 = vec::<unique_ptr<FuncType, destroyer>>::make_uninitialized(size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<FuncType, destroyer>, t = adopt_functype(*data.add(i)));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_functype_vec(v2.p());
}

#[unsafe(export_name = "wasm_functype_vec_new_empty")]
pub unsafe extern "C" fn wasm_functype_vec_new_empty_c(p0: *mut wasm_functype_vec_t) {
    wasm_functype_vec_new_empty(Ptr::new(p0))
}

pub unsafe fn wasm_functype_vec_new_empty(out: Ptr<wasm_functype_vec_t>) {
    // Function Types

    wasm_functype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_functype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_functype_vec_new_uninitialized_c(p0: *mut wasm_functype_vec_t, p1: usize) {
    wasm_functype_vec_new_uninitialized(Ptr::new(p0), p1)
}

pub unsafe fn wasm_functype_vec_new_uninitialized(out: Ptr<wasm_functype_vec_t>, size: usize) {
    // Function Types

    rt::object!(t = vec::<unique_ptr<FuncType, destroyer>>::make_uninitialized(size));
    *out.m() = release_functype_vec(t);
}

rt::derives!(wasm_functype_t as FuncType);

#[unsafe(export_name = "wasm_functype_new")]
pub unsafe extern "C" fn wasm_functype_new_c(
    p0: *mut wasm_valtype_vec_t,
    p1: *mut wasm_valtype_vec_t,
) -> *mut wasm_functype_t {
    wasm_functype_new(Ptr::new(p0), Ptr::new(p1)).raw()
}

pub unsafe fn wasm_functype_new(
    params: Ptr<wasm_valtype_vec_t>,
    results: Ptr<wasm_valtype_vec_t>,
) -> Ptr<wasm_functype_t> {
    rt::object!(vec<unique_ptr<ValType, destroyer>>, t = adopt_valtype_vec(params));
    rt::object!(vec<unique_ptr<ValType, destroyer>>, t_2 = adopt_valtype_vec(results));
    rt::scoped!(unique_ptr<FuncType, destroyer>, t_3 = FuncType::make(t, t_2));
    release_functype(t_3.p())
}

#[unsafe(export_name = "wasm_functype_params")]
pub unsafe extern "C" fn wasm_functype_params_c(p0: *const wasm_functype_t) -> *const wasm_valtype_vec_t {
    wasm_functype_params(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_functype_params(ft: Ptr<wasm_functype_t>) -> Ptr<wasm_valtype_vec_t> {
    hide_valtype_vec_vec(ft.params())
}

#[unsafe(export_name = "wasm_functype_results")]
pub unsafe extern "C" fn wasm_functype_results_c(p0: *const wasm_functype_t) -> *const wasm_valtype_vec_t {
    wasm_functype_results(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_functype_results(ft: Ptr<wasm_functype_t>) -> Ptr<wasm_valtype_vec_t> {
    hide_valtype_vec_vec(ft.results())
}

// Global Types

#[inline]
pub unsafe fn adopt_globaltype(x: Ptr<wasm_globaltype_t>) -> unique_ptr<GlobalType, destroyer> {
    // Global Types

    unique_ptr::<GlobalType, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_own(x)).0))
}

#[inline]
pub unsafe fn adopt_globaltype_vec(ret: Ptr<vec<unique_ptr<GlobalType, destroyer>>>, v: Ptr<wasm_globaltype_vec_t>) {
    // Global Types

    vec::adopt(ret, v.size, reveal_globaltype_vec(v.data));
}

#[inline]
pub unsafe fn hide_globaltype(x: Ptr<GlobalType>) -> Ptr<wasm_globaltype_t> {
    // Global Types

    x.cast()
}

#[inline]
pub unsafe fn hide_globaltype_mut(x: Ptr<GlobalType>) -> Ptr<wasm_globaltype_t> {
    // Global Types

    x.cast()
}

#[inline]
pub unsafe fn hide_globaltype_vec(v: Ptr<unique_ptr<GlobalType, destroyer>>) -> Ptr<Ptr<wasm_globaltype_t>> {
    // Global Types

    v.cast()
}

#[inline]
pub unsafe fn release_globaltype(x: Ptr<unique_ptr<GlobalType, destroyer>>) -> Ptr<wasm_globaltype_t> {
    // Global Types

    hide_globaltype_mut(x.release())
}

#[inline]
pub unsafe fn release_globaltype_vec(v: Ptr<vec<unique_ptr<GlobalType, destroyer>>>) -> wasm_globaltype_vec_t {
    // Global Types

    let v2 = wasm_globaltype_vec_t { size: v.size(), data: hide_globaltype_vec(v.release()) };
    v2
}

#[inline]
pub unsafe fn reveal_globaltype_vec(v: Ptr<Ptr<wasm_globaltype_t>>) -> Ptr<unique_ptr<GlobalType, destroyer>> {
    // Global Types

    v.cast()
}

#[unsafe(export_name = "wasm_globaltype_copy")]
pub unsafe extern "C" fn wasm_globaltype_copy_c(p0: *const wasm_globaltype_t) -> *mut wasm_globaltype_t {
    wasm_globaltype_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_globaltype_copy(t: Ptr<wasm_globaltype_t>) -> Ptr<wasm_globaltype_t> {
    // Global Types

    release_globaltype(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_globaltype_delete")]
pub unsafe extern "C" fn wasm_globaltype_delete_c(p0: *mut wasm_globaltype_t) { wasm_globaltype_delete(Ptr::new(p0)) }

pub unsafe fn wasm_globaltype_delete(x: Ptr<wasm_globaltype_t>) {
    // Global Types

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_globaltype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_globaltype_vec_copy")]
pub unsafe extern "C" fn wasm_globaltype_vec_copy_c(p0: *mut wasm_globaltype_vec_t, p1: *const wasm_globaltype_vec_t) {
    wasm_globaltype_vec_copy(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_globaltype_vec_copy(out: Ptr<wasm_globaltype_vec_t>, v: Ptr<wasm_globaltype_vec_t>) {
    // Global Types

    rt::object!(mut v2 = vec::<unique_ptr<GlobalType, destroyer>>::make_uninitialized(v.size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<GlobalType, destroyer>, t = adopt_globaltype(wasm_globaltype_copy(*v.data.add(i))));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_globaltype_vec(v2.p());
}

#[unsafe(export_name = "wasm_globaltype_vec_delete")]
pub unsafe extern "C" fn wasm_globaltype_vec_delete_c(p0: *mut wasm_globaltype_vec_t) {
    wasm_globaltype_vec_delete(Ptr::new(p0))
}

pub unsafe fn wasm_globaltype_vec_delete(v: Ptr<wasm_globaltype_vec_t>) {
    // Global Types

    rt::object!(vec<unique_ptr<GlobalType, destroyer>>, t = adopt_globaltype_vec(v));
}

#[unsafe(export_name = "wasm_globaltype_vec_new")]
pub unsafe extern "C" fn wasm_globaltype_vec_new_c(
    p0: *mut wasm_globaltype_vec_t,
    p1: usize,
    p2: *const Ptr<wasm_globaltype_t>,
) {
    wasm_globaltype_vec_new(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe fn wasm_globaltype_vec_new(out: Ptr<wasm_globaltype_vec_t>, size: usize, data: Ptr<Ptr<wasm_globaltype_t>>) {
    // Global Types

    rt::object!(mut v2 = vec::<unique_ptr<GlobalType, destroyer>>::make_uninitialized(size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<GlobalType, destroyer>, t = adopt_globaltype(*data.add(i)));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_globaltype_vec(v2.p());
}

#[unsafe(export_name = "wasm_globaltype_vec_new_empty")]
pub unsafe extern "C" fn wasm_globaltype_vec_new_empty_c(p0: *mut wasm_globaltype_vec_t) {
    wasm_globaltype_vec_new_empty(Ptr::new(p0))
}

pub unsafe fn wasm_globaltype_vec_new_empty(out: Ptr<wasm_globaltype_vec_t>) {
    // Global Types

    wasm_globaltype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_globaltype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_globaltype_vec_new_uninitialized_c(p0: *mut wasm_globaltype_vec_t, p1: usize) {
    wasm_globaltype_vec_new_uninitialized(Ptr::new(p0), p1)
}

pub unsafe fn wasm_globaltype_vec_new_uninitialized(out: Ptr<wasm_globaltype_vec_t>, size: usize) {
    // Global Types

    rt::object!(t = vec::<unique_ptr<GlobalType, destroyer>>::make_uninitialized(size));
    *out.m() = release_globaltype_vec(t);
}

rt::derives!(wasm_globaltype_t as GlobalType);

#[unsafe(export_name = "wasm_globaltype_new")]
pub unsafe extern "C" fn wasm_globaltype_new_c(p0: *mut wasm_valtype_t, p1: u8) -> *mut wasm_globaltype_t {
    wasm_globaltype_new(Ptr::new(p0), p1).raw()
}

pub unsafe fn wasm_globaltype_new(content: Ptr<wasm_valtype_t>, mutability: u8) -> Ptr<wasm_globaltype_t> {
    release_globaltype(Ptr::to(
        &mut rt::scoped(GlobalType::make(
            Ptr::to(&mut rt::scoped(adopt_valtype(content)).0),
            reveal_mutability(mutability),
        ))
        .0,
    ))
}

#[unsafe(export_name = "wasm_globaltype_content")]
pub unsafe extern "C" fn wasm_globaltype_content_c(p0: *const wasm_globaltype_t) -> *const wasm_valtype_t {
    wasm_globaltype_content(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_globaltype_content(gt: Ptr<wasm_globaltype_t>) -> Ptr<wasm_valtype_t> { hide_valtype(gt.content()) }

#[unsafe(export_name = "wasm_globaltype_mutability")]
pub unsafe extern "C" fn wasm_globaltype_mutability_c(p0: *const wasm_globaltype_t) -> u8 {
    wasm_globaltype_mutability(Ptr::new(p0))
}

pub unsafe fn wasm_globaltype_mutability(gt: Ptr<wasm_globaltype_t>) -> u8 { hide_mutability(gt.mutability()) }

// Table Types

#[inline]
pub unsafe fn adopt_tabletype(x: Ptr<wasm_tabletype_t>) -> unique_ptr<TableType, destroyer> {
    // Table Types

    unique_ptr::<TableType, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_own(x)).0))
}

#[inline]
pub unsafe fn adopt_tabletype_vec(ret: Ptr<vec<unique_ptr<TableType, destroyer>>>, v: Ptr<wasm_tabletype_vec_t>) {
    // Table Types

    vec::adopt(ret, v.size, reveal_tabletype_vec(v.data));
}

#[inline]
pub unsafe fn hide_tabletype(x: Ptr<TableType>) -> Ptr<wasm_tabletype_t> {
    // Table Types

    x.cast()
}

#[inline]
pub unsafe fn hide_tabletype_mut(x: Ptr<TableType>) -> Ptr<wasm_tabletype_t> {
    // Table Types

    x.cast()
}

#[inline]
pub unsafe fn hide_tabletype_vec(v: Ptr<unique_ptr<TableType, destroyer>>) -> Ptr<Ptr<wasm_tabletype_t>> {
    // Table Types

    v.cast()
}

#[inline]
pub unsafe fn release_tabletype(x: Ptr<unique_ptr<TableType, destroyer>>) -> Ptr<wasm_tabletype_t> {
    // Table Types

    hide_tabletype_mut(x.release())
}

#[inline]
pub unsafe fn release_tabletype_vec(v: Ptr<vec<unique_ptr<TableType, destroyer>>>) -> wasm_tabletype_vec_t {
    // Table Types

    let v2 = wasm_tabletype_vec_t { size: v.size(), data: hide_tabletype_vec(v.release()) };
    v2
}

#[inline]
pub unsafe fn reveal_tabletype_vec(v: Ptr<Ptr<wasm_tabletype_t>>) -> Ptr<unique_ptr<TableType, destroyer>> {
    // Table Types

    v.cast()
}

#[unsafe(export_name = "wasm_tabletype_copy")]
pub unsafe extern "C" fn wasm_tabletype_copy_c(p0: *const wasm_tabletype_t) -> *mut wasm_tabletype_t {
    wasm_tabletype_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_tabletype_copy(t: Ptr<wasm_tabletype_t>) -> Ptr<wasm_tabletype_t> {
    // Table Types

    release_tabletype(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_tabletype_delete")]
pub unsafe extern "C" fn wasm_tabletype_delete_c(p0: *mut wasm_tabletype_t) { wasm_tabletype_delete(Ptr::new(p0)) }

pub unsafe fn wasm_tabletype_delete(x: Ptr<wasm_tabletype_t>) {
    // Table Types

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_tabletype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_tabletype_vec_copy")]
pub unsafe extern "C" fn wasm_tabletype_vec_copy_c(p0: *mut wasm_tabletype_vec_t, p1: *const wasm_tabletype_vec_t) {
    wasm_tabletype_vec_copy(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_tabletype_vec_copy(out: Ptr<wasm_tabletype_vec_t>, v: Ptr<wasm_tabletype_vec_t>) {
    // Table Types

    rt::object!(mut v2 = vec::<unique_ptr<TableType, destroyer>>::make_uninitialized(v.size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<TableType, destroyer>, t = adopt_tabletype(wasm_tabletype_copy(*v.data.add(i))));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_tabletype_vec(v2.p());
}

#[unsafe(export_name = "wasm_tabletype_vec_delete")]
pub unsafe extern "C" fn wasm_tabletype_vec_delete_c(p0: *mut wasm_tabletype_vec_t) {
    wasm_tabletype_vec_delete(Ptr::new(p0))
}

pub unsafe fn wasm_tabletype_vec_delete(v: Ptr<wasm_tabletype_vec_t>) {
    // Table Types

    rt::object!(vec<unique_ptr<TableType, destroyer>>, t = adopt_tabletype_vec(v));
}

#[unsafe(export_name = "wasm_tabletype_vec_new")]
pub unsafe extern "C" fn wasm_tabletype_vec_new_c(
    p0: *mut wasm_tabletype_vec_t,
    p1: usize,
    p2: *const Ptr<wasm_tabletype_t>,
) {
    wasm_tabletype_vec_new(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe fn wasm_tabletype_vec_new(out: Ptr<wasm_tabletype_vec_t>, size: usize, data: Ptr<Ptr<wasm_tabletype_t>>) {
    // Table Types

    rt::object!(mut v2 = vec::<unique_ptr<TableType, destroyer>>::make_uninitialized(size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<TableType, destroyer>, t = adopt_tabletype(*data.add(i)));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_tabletype_vec(v2.p());
}

#[unsafe(export_name = "wasm_tabletype_vec_new_empty")]
pub unsafe extern "C" fn wasm_tabletype_vec_new_empty_c(p0: *mut wasm_tabletype_vec_t) {
    wasm_tabletype_vec_new_empty(Ptr::new(p0))
}

pub unsafe fn wasm_tabletype_vec_new_empty(out: Ptr<wasm_tabletype_vec_t>) {
    // Table Types

    wasm_tabletype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_tabletype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_tabletype_vec_new_uninitialized_c(p0: *mut wasm_tabletype_vec_t, p1: usize) {
    wasm_tabletype_vec_new_uninitialized(Ptr::new(p0), p1)
}

pub unsafe fn wasm_tabletype_vec_new_uninitialized(out: Ptr<wasm_tabletype_vec_t>, size: usize) {
    // Table Types

    rt::object!(t = vec::<unique_ptr<TableType, destroyer>>::make_uninitialized(size));
    *out.m() = release_tabletype_vec(t);
}

rt::derives!(wasm_tabletype_t as TableType);

#[unsafe(export_name = "wasm_tabletype_new")]
pub unsafe extern "C" fn wasm_tabletype_new_c(
    p0: *mut wasm_valtype_t,
    p1: *const wasm_limits_t,
) -> *mut wasm_tabletype_t {
    wasm_tabletype_new(Ptr::new(p0), Ptr::new(p1)).raw()
}

pub unsafe fn wasm_tabletype_new(element: Ptr<wasm_valtype_t>, limits: Ptr<wasm_limits_t>) -> Ptr<wasm_tabletype_t> {
    release_tabletype(Ptr::to(
        &mut rt::scoped(TableType::make(Ptr::to(&mut rt::scoped(adopt_valtype(element)).0), reveal_limits(*limits))).0,
    ))
}

#[unsafe(export_name = "wasm_tabletype_element")]
pub unsafe extern "C" fn wasm_tabletype_element_c(p0: *const wasm_tabletype_t) -> *const wasm_valtype_t {
    wasm_tabletype_element(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_tabletype_element(tt: Ptr<wasm_tabletype_t>) -> Ptr<wasm_valtype_t> { hide_valtype(tt.element()) }

#[unsafe(export_name = "wasm_tabletype_limits")]
pub unsafe extern "C" fn wasm_tabletype_limits_c(p0: *const wasm_tabletype_t) -> *const wasm_limits_t {
    wasm_tabletype_limits(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_tabletype_limits(tt: Ptr<wasm_tabletype_t>) -> Ptr<wasm_limits_t> { hide_limits(tt.limits()) }

// Memory Types

#[inline]
pub unsafe fn adopt_memorytype(x: Ptr<wasm_memorytype_t>) -> unique_ptr<MemoryType, destroyer> {
    // Memory Types

    unique_ptr::<MemoryType, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_own(x)).0))
}

#[inline]
pub unsafe fn adopt_memorytype_vec(ret: Ptr<vec<unique_ptr<MemoryType, destroyer>>>, v: Ptr<wasm_memorytype_vec_t>) {
    // Memory Types

    vec::adopt(ret, v.size, reveal_memorytype_vec(v.data));
}

#[inline]
pub unsafe fn hide_memorytype(x: Ptr<MemoryType>) -> Ptr<wasm_memorytype_t> {
    // Memory Types

    x.cast()
}

#[inline]
pub unsafe fn hide_memorytype_mut(x: Ptr<MemoryType>) -> Ptr<wasm_memorytype_t> {
    // Memory Types

    x.cast()
}

#[inline]
pub unsafe fn hide_memorytype_vec(v: Ptr<unique_ptr<MemoryType, destroyer>>) -> Ptr<Ptr<wasm_memorytype_t>> {
    // Memory Types

    v.cast()
}

#[inline]
pub unsafe fn release_memorytype(x: Ptr<unique_ptr<MemoryType, destroyer>>) -> Ptr<wasm_memorytype_t> {
    // Memory Types

    hide_memorytype_mut(x.release())
}

#[inline]
pub unsafe fn release_memorytype_vec(v: Ptr<vec<unique_ptr<MemoryType, destroyer>>>) -> wasm_memorytype_vec_t {
    // Memory Types

    let v2 = wasm_memorytype_vec_t { size: v.size(), data: hide_memorytype_vec(v.release()) };
    v2
}

#[inline]
pub unsafe fn reveal_memorytype_vec(v: Ptr<Ptr<wasm_memorytype_t>>) -> Ptr<unique_ptr<MemoryType, destroyer>> {
    // Memory Types

    v.cast()
}

#[unsafe(export_name = "wasm_memorytype_copy")]
pub unsafe extern "C" fn wasm_memorytype_copy_c(p0: *const wasm_memorytype_t) -> *mut wasm_memorytype_t {
    wasm_memorytype_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_memorytype_copy(t: Ptr<wasm_memorytype_t>) -> Ptr<wasm_memorytype_t> {
    // Memory Types

    release_memorytype(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_memorytype_delete")]
pub unsafe extern "C" fn wasm_memorytype_delete_c(p0: *mut wasm_memorytype_t) { wasm_memorytype_delete(Ptr::new(p0)) }

pub unsafe fn wasm_memorytype_delete(x: Ptr<wasm_memorytype_t>) {
    // Memory Types

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_memorytype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_memorytype_vec_copy")]
pub unsafe extern "C" fn wasm_memorytype_vec_copy_c(p0: *mut wasm_memorytype_vec_t, p1: *const wasm_memorytype_vec_t) {
    wasm_memorytype_vec_copy(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_memorytype_vec_copy(out: Ptr<wasm_memorytype_vec_t>, v: Ptr<wasm_memorytype_vec_t>) {
    // Memory Types

    rt::object!(mut v2 = vec::<unique_ptr<MemoryType, destroyer>>::make_uninitialized(v.size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<MemoryType, destroyer>, t = adopt_memorytype(wasm_memorytype_copy(*v.data.add(i))));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_memorytype_vec(v2.p());
}

#[unsafe(export_name = "wasm_memorytype_vec_delete")]
pub unsafe extern "C" fn wasm_memorytype_vec_delete_c(p0: *mut wasm_memorytype_vec_t) {
    wasm_memorytype_vec_delete(Ptr::new(p0))
}

pub unsafe fn wasm_memorytype_vec_delete(v: Ptr<wasm_memorytype_vec_t>) {
    // Memory Types

    rt::object!(vec<unique_ptr<MemoryType, destroyer>>, t = adopt_memorytype_vec(v));
}

#[unsafe(export_name = "wasm_memorytype_vec_new")]
pub unsafe extern "C" fn wasm_memorytype_vec_new_c(
    p0: *mut wasm_memorytype_vec_t,
    p1: usize,
    p2: *const Ptr<wasm_memorytype_t>,
) {
    wasm_memorytype_vec_new(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe fn wasm_memorytype_vec_new(out: Ptr<wasm_memorytype_vec_t>, size: usize, data: Ptr<Ptr<wasm_memorytype_t>>) {
    // Memory Types

    rt::object!(mut v2 = vec::<unique_ptr<MemoryType, destroyer>>::make_uninitialized(size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<MemoryType, destroyer>, t = adopt_memorytype(*data.add(i)));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_memorytype_vec(v2.p());
}

#[unsafe(export_name = "wasm_memorytype_vec_new_empty")]
pub unsafe extern "C" fn wasm_memorytype_vec_new_empty_c(p0: *mut wasm_memorytype_vec_t) {
    wasm_memorytype_vec_new_empty(Ptr::new(p0))
}

pub unsafe fn wasm_memorytype_vec_new_empty(out: Ptr<wasm_memorytype_vec_t>) {
    // Memory Types

    wasm_memorytype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_memorytype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_memorytype_vec_new_uninitialized_c(p0: *mut wasm_memorytype_vec_t, p1: usize) {
    wasm_memorytype_vec_new_uninitialized(Ptr::new(p0), p1)
}

pub unsafe fn wasm_memorytype_vec_new_uninitialized(out: Ptr<wasm_memorytype_vec_t>, size: usize) {
    // Memory Types

    rt::object!(t = vec::<unique_ptr<MemoryType, destroyer>>::make_uninitialized(size));
    *out.m() = release_memorytype_vec(t);
}

rt::derives!(wasm_memorytype_t as MemoryType);

#[unsafe(export_name = "wasm_memorytype_new")]
pub unsafe extern "C" fn wasm_memorytype_new_c(p0: *const wasm_limits_t) -> *mut wasm_memorytype_t {
    wasm_memorytype_new(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_memorytype_new(limits: Ptr<wasm_limits_t>) -> Ptr<wasm_memorytype_t> {
    release_memorytype(Ptr::to(&mut rt::scoped(MemoryType::make(reveal_limits(*limits))).0))
}

#[unsafe(export_name = "wasm_memorytype_limits")]
pub unsafe extern "C" fn wasm_memorytype_limits_c(p0: *const wasm_memorytype_t) -> *const wasm_limits_t {
    wasm_memorytype_limits(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_memorytype_limits(mt: Ptr<wasm_memorytype_t>) -> Ptr<wasm_limits_t> { hide_limits(mt.limits()) }

// Extern Types

#[inline]
pub unsafe fn adopt_externtype(x: Ptr<wasm_externtype_t>) -> unique_ptr<ExternType, destroyer> {
    // Extern Types

    unique_ptr::<ExternType, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_own(x)).0))
}

#[inline]
pub unsafe fn adopt_externtype_vec(ret: Ptr<vec<unique_ptr<ExternType, destroyer>>>, v: Ptr<wasm_externtype_vec_t>) {
    // Extern Types

    vec::adopt(ret, v.size, reveal_externtype_vec(v.data));
}

#[inline]
pub unsafe fn hide_externtype_mut(x: Ptr<ExternType>) -> Ptr<wasm_externtype_t> {
    // Extern Types

    x.cast()
}

#[inline]
pub unsafe fn hide_externtype(x: Ptr<ExternType>) -> Ptr<wasm_externtype_t> {
    // Extern Types

    x.cast()
}

#[inline]
pub unsafe fn hide_externtype_vec(v: Ptr<unique_ptr<ExternType, destroyer>>) -> Ptr<Ptr<wasm_externtype_t>> {
    // Extern Types

    v.cast()
}

#[inline]
pub unsafe fn release_externtype(x: Ptr<unique_ptr<ExternType, destroyer>>) -> Ptr<wasm_externtype_t> {
    // Extern Types

    hide_externtype_mut(x.release())
}

#[inline]
pub unsafe fn release_externtype_vec(v: Ptr<vec<unique_ptr<ExternType, destroyer>>>) -> wasm_externtype_vec_t {
    // Extern Types

    let v2 = wasm_externtype_vec_t { size: v.size(), data: hide_externtype_vec(v.release()) };
    v2
}

#[inline]
pub unsafe fn reveal_externtype(x: Ptr<wasm_externtype_t>) -> Ptr<ExternType> {
    // Extern Types

    x.cast()
}

#[inline]
pub unsafe fn reveal_externtype_mut(x: Ptr<wasm_externtype_t>) -> Ptr<ExternType> {
    // Extern Types

    x.cast()
}

#[inline]
pub unsafe fn reveal_externtype_vec(v: Ptr<Ptr<wasm_externtype_t>>) -> Ptr<unique_ptr<ExternType, destroyer>> {
    // Extern Types

    v.cast()
}

#[unsafe(export_name = "wasm_externtype_copy")]
pub unsafe extern "C" fn wasm_externtype_copy_c(p0: *const wasm_externtype_t) -> *mut wasm_externtype_t {
    wasm_externtype_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_externtype_copy(t: Ptr<wasm_externtype_t>) -> Ptr<wasm_externtype_t> {
    // Extern Types

    release_externtype(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_externtype_delete")]
pub unsafe extern "C" fn wasm_externtype_delete_c(p0: *mut wasm_externtype_t) { wasm_externtype_delete(Ptr::new(p0)) }

pub unsafe fn wasm_externtype_delete(x: Ptr<wasm_externtype_t>) {
    // Extern Types

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_externtype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_externtype_vec_copy")]
pub unsafe extern "C" fn wasm_externtype_vec_copy_c(p0: *mut wasm_externtype_vec_t, p1: *const wasm_externtype_vec_t) {
    wasm_externtype_vec_copy(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_externtype_vec_copy(out: Ptr<wasm_externtype_vec_t>, v: Ptr<wasm_externtype_vec_t>) {
    // Extern Types

    rt::object!(mut v2 = vec::<unique_ptr<ExternType, destroyer>>::make_uninitialized(v.size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<ExternType, destroyer>, t = adopt_externtype(wasm_externtype_copy(*v.data.add(i))));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_externtype_vec(v2.p());
}

#[unsafe(export_name = "wasm_externtype_vec_delete")]
pub unsafe extern "C" fn wasm_externtype_vec_delete_c(p0: *mut wasm_externtype_vec_t) {
    wasm_externtype_vec_delete(Ptr::new(p0))
}

pub unsafe fn wasm_externtype_vec_delete(v: Ptr<wasm_externtype_vec_t>) {
    // Extern Types

    rt::object!(vec<unique_ptr<ExternType, destroyer>>, t = adopt_externtype_vec(v));
}

#[unsafe(export_name = "wasm_externtype_vec_new")]
pub unsafe extern "C" fn wasm_externtype_vec_new_c(
    p0: *mut wasm_externtype_vec_t,
    p1: usize,
    p2: *const Ptr<wasm_externtype_t>,
) {
    wasm_externtype_vec_new(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe fn wasm_externtype_vec_new(out: Ptr<wasm_externtype_vec_t>, size: usize, data: Ptr<Ptr<wasm_externtype_t>>) {
    // Extern Types

    rt::object!(mut v2 = vec::<unique_ptr<ExternType, destroyer>>::make_uninitialized(size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<ExternType, destroyer>, t = adopt_externtype(*data.add(i)));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_externtype_vec(v2.p());
}

#[unsafe(export_name = "wasm_externtype_vec_new_empty")]
pub unsafe extern "C" fn wasm_externtype_vec_new_empty_c(p0: *mut wasm_externtype_vec_t) {
    wasm_externtype_vec_new_empty(Ptr::new(p0))
}

pub unsafe fn wasm_externtype_vec_new_empty(out: Ptr<wasm_externtype_vec_t>) {
    // Extern Types

    wasm_externtype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_externtype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_externtype_vec_new_uninitialized_c(p0: *mut wasm_externtype_vec_t, p1: usize) {
    wasm_externtype_vec_new_uninitialized(Ptr::new(p0), p1)
}

pub unsafe fn wasm_externtype_vec_new_uninitialized(out: Ptr<wasm_externtype_vec_t>, size: usize) {
    // Extern Types

    rt::object!(t = vec::<unique_ptr<ExternType, destroyer>>::make_uninitialized(size));
    *out.m() = release_externtype_vec(t);
}

rt::derives!(wasm_externtype_t as ExternType);

#[unsafe(export_name = "wasm_externtype_kind")]
pub unsafe extern "C" fn wasm_externtype_kind_c(p0: *const wasm_externtype_t) -> u8 {
    wasm_externtype_kind(Ptr::new(p0))
}

pub unsafe fn wasm_externtype_kind(et: Ptr<wasm_externtype_t>) -> u8 { hide_externkind(et.kind()) }

#[unsafe(export_name = "wasm_functype_as_externtype")]
pub unsafe extern "C" fn wasm_functype_as_externtype_c(p0: *mut wasm_functype_t) -> *mut wasm_externtype_t {
    wasm_functype_as_externtype(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_functype_as_externtype(ft: Ptr<wasm_functype_t>) -> Ptr<wasm_externtype_t> {
    hide_externtype_mut(ft.cast())
}

#[unsafe(export_name = "wasm_globaltype_as_externtype")]
pub unsafe extern "C" fn wasm_globaltype_as_externtype_c(p0: *mut wasm_globaltype_t) -> *mut wasm_externtype_t {
    wasm_globaltype_as_externtype(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_globaltype_as_externtype(gt: Ptr<wasm_globaltype_t>) -> Ptr<wasm_externtype_t> {
    hide_externtype_mut(gt.cast())
}

#[unsafe(export_name = "wasm_tabletype_as_externtype")]
pub unsafe extern "C" fn wasm_tabletype_as_externtype_c(p0: *mut wasm_tabletype_t) -> *mut wasm_externtype_t {
    wasm_tabletype_as_externtype(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_tabletype_as_externtype(tt: Ptr<wasm_tabletype_t>) -> Ptr<wasm_externtype_t> {
    hide_externtype_mut(tt.cast())
}

#[unsafe(export_name = "wasm_memorytype_as_externtype")]
pub unsafe extern "C" fn wasm_memorytype_as_externtype_c(p0: *mut wasm_memorytype_t) -> *mut wasm_externtype_t {
    wasm_memorytype_as_externtype(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_memorytype_as_externtype(mt: Ptr<wasm_memorytype_t>) -> Ptr<wasm_externtype_t> {
    hide_externtype_mut(mt.cast())
}

#[unsafe(export_name = "wasm_functype_as_externtype_const")]
pub unsafe extern "C" fn wasm_functype_as_externtype_const_c(p0: *const wasm_functype_t) -> *const wasm_externtype_t {
    wasm_functype_as_externtype_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_functype_as_externtype_const(ft: Ptr<wasm_functype_t>) -> Ptr<wasm_externtype_t> {
    hide_externtype(ft.cast())
}

#[unsafe(export_name = "wasm_globaltype_as_externtype_const")]
pub unsafe extern "C" fn wasm_globaltype_as_externtype_const_c(
    p0: *const wasm_globaltype_t,
) -> *const wasm_externtype_t {
    wasm_globaltype_as_externtype_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_globaltype_as_externtype_const(gt: Ptr<wasm_globaltype_t>) -> Ptr<wasm_externtype_t> {
    hide_externtype(gt.cast())
}

#[unsafe(export_name = "wasm_tabletype_as_externtype_const")]
pub unsafe extern "C" fn wasm_tabletype_as_externtype_const_c(p0: *const wasm_tabletype_t) -> *const wasm_externtype_t {
    wasm_tabletype_as_externtype_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_tabletype_as_externtype_const(tt: Ptr<wasm_tabletype_t>) -> Ptr<wasm_externtype_t> {
    hide_externtype(tt.cast())
}

#[unsafe(export_name = "wasm_memorytype_as_externtype_const")]
pub unsafe extern "C" fn wasm_memorytype_as_externtype_const_c(
    p0: *const wasm_memorytype_t,
) -> *const wasm_externtype_t {
    wasm_memorytype_as_externtype_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_memorytype_as_externtype_const(mt: Ptr<wasm_memorytype_t>) -> Ptr<wasm_externtype_t> {
    hide_externtype(mt.cast())
}

#[unsafe(export_name = "wasm_externtype_as_functype")]
pub unsafe extern "C" fn wasm_externtype_as_functype_c(p0: *mut wasm_externtype_t) -> *mut wasm_functype_t {
    wasm_externtype_as_functype(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_externtype_as_functype(et: Ptr<wasm_externtype_t>) -> Ptr<wasm_functype_t> {
    if matches!(et.kind(), ExternKind::FUNC) {
        hide_functype_mut(reveal_externtype_mut(et).cast())
    } else {
        Ptr::null()
    }
}

#[unsafe(export_name = "wasm_externtype_as_globaltype")]
pub unsafe extern "C" fn wasm_externtype_as_globaltype_c(p0: *mut wasm_externtype_t) -> *mut wasm_globaltype_t {
    wasm_externtype_as_globaltype(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_externtype_as_globaltype(et: Ptr<wasm_externtype_t>) -> Ptr<wasm_globaltype_t> {
    if matches!(et.kind(), ExternKind::GLOBAL) {
        hide_globaltype_mut(reveal_externtype_mut(et).cast())
    } else {
        Ptr::null()
    }
}

#[unsafe(export_name = "wasm_externtype_as_tabletype")]
pub unsafe extern "C" fn wasm_externtype_as_tabletype_c(p0: *mut wasm_externtype_t) -> *mut wasm_tabletype_t {
    wasm_externtype_as_tabletype(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_externtype_as_tabletype(et: Ptr<wasm_externtype_t>) -> Ptr<wasm_tabletype_t> {
    if matches!(et.kind(), ExternKind::TABLE) {
        hide_tabletype_mut(reveal_externtype_mut(et).cast())
    } else {
        Ptr::null()
    }
}

#[unsafe(export_name = "wasm_externtype_as_memorytype")]
pub unsafe extern "C" fn wasm_externtype_as_memorytype_c(p0: *mut wasm_externtype_t) -> *mut wasm_memorytype_t {
    wasm_externtype_as_memorytype(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_externtype_as_memorytype(et: Ptr<wasm_externtype_t>) -> Ptr<wasm_memorytype_t> {
    if matches!(et.kind(), ExternKind::MEMORY) {
        hide_memorytype_mut(reveal_externtype_mut(et).cast())
    } else {
        Ptr::null()
    }
}

#[unsafe(export_name = "wasm_externtype_as_functype_const")]
pub unsafe extern "C" fn wasm_externtype_as_functype_const_c(p0: *const wasm_externtype_t) -> *const wasm_functype_t {
    wasm_externtype_as_functype_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_externtype_as_functype_const(et: Ptr<wasm_externtype_t>) -> Ptr<wasm_functype_t> {
    if matches!(et.kind(), ExternKind::FUNC) { hide_functype(reveal_externtype(et).cast()) } else { Ptr::null() }
}

#[unsafe(export_name = "wasm_externtype_as_globaltype_const")]
pub unsafe extern "C" fn wasm_externtype_as_globaltype_const_c(
    p0: *const wasm_externtype_t,
) -> *const wasm_globaltype_t {
    wasm_externtype_as_globaltype_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_externtype_as_globaltype_const(et: Ptr<wasm_externtype_t>) -> Ptr<wasm_globaltype_t> {
    if matches!(et.kind(), ExternKind::GLOBAL) { hide_globaltype(reveal_externtype(et).cast()) } else { Ptr::null() }
}

#[unsafe(export_name = "wasm_externtype_as_tabletype_const")]
pub unsafe extern "C" fn wasm_externtype_as_tabletype_const_c(p0: *const wasm_externtype_t) -> *const wasm_tabletype_t {
    wasm_externtype_as_tabletype_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_externtype_as_tabletype_const(et: Ptr<wasm_externtype_t>) -> Ptr<wasm_tabletype_t> {
    if matches!(et.kind(), ExternKind::TABLE) { hide_tabletype(reveal_externtype(et).cast()) } else { Ptr::null() }
}

#[unsafe(export_name = "wasm_externtype_as_memorytype_const")]
pub unsafe extern "C" fn wasm_externtype_as_memorytype_const_c(
    p0: *const wasm_externtype_t,
) -> *const wasm_memorytype_t {
    wasm_externtype_as_memorytype_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_externtype_as_memorytype_const(et: Ptr<wasm_externtype_t>) -> Ptr<wasm_memorytype_t> {
    if matches!(et.kind(), ExternKind::MEMORY) { hide_memorytype(reveal_externtype(et).cast()) } else { Ptr::null() }
}

// Import Types

#[inline]
pub unsafe fn adopt_importtype(x: Ptr<wasm_importtype_t>) -> unique_ptr<ImportType, destroyer> {
    // Import Types

    unique_ptr::<ImportType, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_own(x)).0))
}

#[inline]
pub unsafe fn adopt_importtype_vec(ret: Ptr<vec<unique_ptr<ImportType, destroyer>>>, v: Ptr<wasm_importtype_vec_t>) {
    // Import Types

    vec::adopt(ret, v.size, reveal_importtype_vec(v.data));
}

#[inline]
pub unsafe fn hide_importtype(x: Ptr<ImportType>) -> Ptr<wasm_importtype_t> {
    // Import Types

    x.cast()
}

#[inline]
pub unsafe fn hide_importtype_vec(v: Ptr<unique_ptr<ImportType, destroyer>>) -> Ptr<Ptr<wasm_importtype_t>> {
    // Import Types

    v.cast()
}

#[inline]
pub unsafe fn release_importtype(x: Ptr<unique_ptr<ImportType, destroyer>>) -> Ptr<wasm_importtype_t> {
    // Import Types

    hide_importtype(x.release())
}

#[inline]
pub unsafe fn release_importtype_vec(v: Ptr<vec<unique_ptr<ImportType, destroyer>>>) -> wasm_importtype_vec_t {
    // Import Types

    let v2 = wasm_importtype_vec_t { size: v.size(), data: hide_importtype_vec(v.release()) };
    v2
}

#[inline]
pub unsafe fn reveal_importtype_vec(v: Ptr<Ptr<wasm_importtype_t>>) -> Ptr<unique_ptr<ImportType, destroyer>> {
    // Import Types

    v.cast()
}

#[unsafe(export_name = "wasm_importtype_copy")]
pub unsafe extern "C" fn wasm_importtype_copy_c(p0: *const wasm_importtype_t) -> *mut wasm_importtype_t {
    wasm_importtype_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_importtype_copy(t: Ptr<wasm_importtype_t>) -> Ptr<wasm_importtype_t> {
    // Import Types

    release_importtype(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_importtype_delete")]
pub unsafe extern "C" fn wasm_importtype_delete_c(p0: *mut wasm_importtype_t) { wasm_importtype_delete(Ptr::new(p0)) }

pub unsafe fn wasm_importtype_delete(x: Ptr<wasm_importtype_t>) {
    // Import Types

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_importtype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_importtype_vec_copy")]
pub unsafe extern "C" fn wasm_importtype_vec_copy_c(p0: *mut wasm_importtype_vec_t, p1: *const wasm_importtype_vec_t) {
    wasm_importtype_vec_copy(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_importtype_vec_copy(out: Ptr<wasm_importtype_vec_t>, v: Ptr<wasm_importtype_vec_t>) {
    // Import Types

    rt::object!(mut v2 = vec::<unique_ptr<ImportType, destroyer>>::make_uninitialized(v.size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<ImportType, destroyer>, t = adopt_importtype(wasm_importtype_copy(*v.data.add(i))));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_importtype_vec(v2.p());
}

#[unsafe(export_name = "wasm_importtype_vec_delete")]
pub unsafe extern "C" fn wasm_importtype_vec_delete_c(p0: *mut wasm_importtype_vec_t) {
    wasm_importtype_vec_delete(Ptr::new(p0))
}

pub unsafe fn wasm_importtype_vec_delete(v: Ptr<wasm_importtype_vec_t>) {
    // Import Types

    rt::object!(vec<unique_ptr<ImportType, destroyer>>, t = adopt_importtype_vec(v));
}

#[unsafe(export_name = "wasm_importtype_vec_new")]
pub unsafe extern "C" fn wasm_importtype_vec_new_c(
    p0: *mut wasm_importtype_vec_t,
    p1: usize,
    p2: *const Ptr<wasm_importtype_t>,
) {
    wasm_importtype_vec_new(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe fn wasm_importtype_vec_new(out: Ptr<wasm_importtype_vec_t>, size: usize, data: Ptr<Ptr<wasm_importtype_t>>) {
    // Import Types

    rt::object!(mut v2 = vec::<unique_ptr<ImportType, destroyer>>::make_uninitialized(size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<ImportType, destroyer>, t = adopt_importtype(*data.add(i)));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_importtype_vec(v2.p());
}

#[unsafe(export_name = "wasm_importtype_vec_new_empty")]
pub unsafe extern "C" fn wasm_importtype_vec_new_empty_c(p0: *mut wasm_importtype_vec_t) {
    wasm_importtype_vec_new_empty(Ptr::new(p0))
}

pub unsafe fn wasm_importtype_vec_new_empty(out: Ptr<wasm_importtype_vec_t>) {
    // Import Types

    wasm_importtype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_importtype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_importtype_vec_new_uninitialized_c(p0: *mut wasm_importtype_vec_t, p1: usize) {
    wasm_importtype_vec_new_uninitialized(Ptr::new(p0), p1)
}

pub unsafe fn wasm_importtype_vec_new_uninitialized(out: Ptr<wasm_importtype_vec_t>, size: usize) {
    // Import Types

    rt::object!(t = vec::<unique_ptr<ImportType, destroyer>>::make_uninitialized(size));
    *out.m() = release_importtype_vec(t);
}

rt::derives!(wasm_importtype_t as ImportType);

#[unsafe(export_name = "wasm_importtype_new")]
pub unsafe extern "C" fn wasm_importtype_new_c(
    p0: *mut wasm_byte_vec_t,
    p1: *mut wasm_byte_vec_t,
    p2: *mut wasm_externtype_t,
) -> *mut wasm_importtype_t {
    wasm_importtype_new(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2)).raw()
}

pub unsafe fn wasm_importtype_new(
    module: Ptr<wasm_byte_vec_t>,
    name: Ptr<wasm_byte_vec_t>,
    type_: Ptr<wasm_externtype_t>,
) -> Ptr<wasm_importtype_t> {
    rt::object!(Name, t = adopt_byte_vec(module));
    rt::object!(Name, t_2 = adopt_byte_vec(name));
    rt::scoped!(unique_ptr<ExternType, destroyer>, t_3 = adopt_externtype(type_));
    rt::scoped!(unique_ptr<ImportType, destroyer>, t_4 = ImportType::make(t, t_2, t_3.p()));
    release_importtype(t_4.p())
}

#[unsafe(export_name = "wasm_importtype_module")]
pub unsafe extern "C" fn wasm_importtype_module_c(p0: *const wasm_importtype_t) -> *const wasm_byte_vec_t {
    wasm_importtype_module(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_importtype_module(it: Ptr<wasm_importtype_t>) -> Ptr<wasm_byte_vec_t> {
    hide_byte_vec_name(it.module())
}

#[unsafe(export_name = "wasm_importtype_name")]
pub unsafe extern "C" fn wasm_importtype_name_c(p0: *const wasm_importtype_t) -> *const wasm_byte_vec_t {
    wasm_importtype_name(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_importtype_name(it: Ptr<wasm_importtype_t>) -> Ptr<wasm_byte_vec_t> { hide_byte_vec_name(it.name()) }

#[unsafe(export_name = "wasm_importtype_type")]
pub unsafe extern "C" fn wasm_importtype_type_c(p0: *const wasm_importtype_t) -> *const wasm_externtype_t {
    wasm_importtype_type(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_importtype_type(it: Ptr<wasm_importtype_t>) -> Ptr<wasm_externtype_t> { hide_externtype(it.type_()) }

// Export Types

#[inline]
pub unsafe fn adopt_exporttype(x: Ptr<wasm_exporttype_t>) -> unique_ptr<ExportType, destroyer> {
    // Export Types

    unique_ptr::<ExportType, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_own(x)).0))
}

#[inline]
pub unsafe fn adopt_exporttype_vec(ret: Ptr<vec<unique_ptr<ExportType, destroyer>>>, v: Ptr<wasm_exporttype_vec_t>) {
    // Export Types

    vec::adopt(ret, v.size, reveal_exporttype_vec(v.data));
}

#[inline]
pub unsafe fn hide_exporttype(x: Ptr<ExportType>) -> Ptr<wasm_exporttype_t> {
    // Export Types

    x.cast()
}

#[inline]
pub unsafe fn hide_exporttype_vec(v: Ptr<unique_ptr<ExportType, destroyer>>) -> Ptr<Ptr<wasm_exporttype_t>> {
    // Export Types

    v.cast()
}

#[inline]
pub unsafe fn release_exporttype(x: Ptr<unique_ptr<ExportType, destroyer>>) -> Ptr<wasm_exporttype_t> {
    // Export Types

    hide_exporttype(x.release())
}

#[inline]
pub unsafe fn release_exporttype_vec(v: Ptr<vec<unique_ptr<ExportType, destroyer>>>) -> wasm_exporttype_vec_t {
    // Export Types

    let v2 = wasm_exporttype_vec_t { size: v.size(), data: hide_exporttype_vec(v.release()) };
    v2
}

#[inline]
pub unsafe fn reveal_exporttype_vec(v: Ptr<Ptr<wasm_exporttype_t>>) -> Ptr<unique_ptr<ExportType, destroyer>> {
    // Export Types

    v.cast()
}

#[unsafe(export_name = "wasm_exporttype_copy")]
pub unsafe extern "C" fn wasm_exporttype_copy_c(p0: *const wasm_exporttype_t) -> *mut wasm_exporttype_t {
    wasm_exporttype_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_exporttype_copy(t: Ptr<wasm_exporttype_t>) -> Ptr<wasm_exporttype_t> {
    // Export Types

    release_exporttype(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_exporttype_delete")]
pub unsafe extern "C" fn wasm_exporttype_delete_c(p0: *mut wasm_exporttype_t) { wasm_exporttype_delete(Ptr::new(p0)) }

pub unsafe fn wasm_exporttype_delete(x: Ptr<wasm_exporttype_t>) {
    // Export Types

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_exporttype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_exporttype_vec_copy")]
pub unsafe extern "C" fn wasm_exporttype_vec_copy_c(p0: *mut wasm_exporttype_vec_t, p1: *const wasm_exporttype_vec_t) {
    wasm_exporttype_vec_copy(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_exporttype_vec_copy(out: Ptr<wasm_exporttype_vec_t>, v: Ptr<wasm_exporttype_vec_t>) {
    // Export Types

    rt::object!(mut v2 = vec::<unique_ptr<ExportType, destroyer>>::make_uninitialized(v.size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<ExportType, destroyer>, t = adopt_exporttype(wasm_exporttype_copy(*v.data.add(i))));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_exporttype_vec(v2.p());
}

#[unsafe(export_name = "wasm_exporttype_vec_delete")]
pub unsafe extern "C" fn wasm_exporttype_vec_delete_c(p0: *mut wasm_exporttype_vec_t) {
    wasm_exporttype_vec_delete(Ptr::new(p0))
}

pub unsafe fn wasm_exporttype_vec_delete(v: Ptr<wasm_exporttype_vec_t>) {
    // Export Types

    rt::object!(vec<unique_ptr<ExportType, destroyer>>, t = adopt_exporttype_vec(v));
}

#[unsafe(export_name = "wasm_exporttype_vec_new")]
pub unsafe extern "C" fn wasm_exporttype_vec_new_c(
    p0: *mut wasm_exporttype_vec_t,
    p1: usize,
    p2: *const Ptr<wasm_exporttype_t>,
) {
    wasm_exporttype_vec_new(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe fn wasm_exporttype_vec_new(out: Ptr<wasm_exporttype_vec_t>, size: usize, data: Ptr<Ptr<wasm_exporttype_t>>) {
    // Export Types

    rt::object!(mut v2 = vec::<unique_ptr<ExportType, destroyer>>::make_uninitialized(size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<ExportType, destroyer>, t = adopt_exporttype(*data.add(i)));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_exporttype_vec(v2.p());
}

#[unsafe(export_name = "wasm_exporttype_vec_new_empty")]
pub unsafe extern "C" fn wasm_exporttype_vec_new_empty_c(p0: *mut wasm_exporttype_vec_t) {
    wasm_exporttype_vec_new_empty(Ptr::new(p0))
}

pub unsafe fn wasm_exporttype_vec_new_empty(out: Ptr<wasm_exporttype_vec_t>) {
    // Export Types

    wasm_exporttype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_exporttype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_exporttype_vec_new_uninitialized_c(p0: *mut wasm_exporttype_vec_t, p1: usize) {
    wasm_exporttype_vec_new_uninitialized(Ptr::new(p0), p1)
}

pub unsafe fn wasm_exporttype_vec_new_uninitialized(out: Ptr<wasm_exporttype_vec_t>, size: usize) {
    // Export Types

    rt::object!(t = vec::<unique_ptr<ExportType, destroyer>>::make_uninitialized(size));
    *out.m() = release_exporttype_vec(t);
}

rt::derives!(wasm_exporttype_t as ExportType);

#[unsafe(export_name = "wasm_exporttype_new")]
pub unsafe extern "C" fn wasm_exporttype_new_c(
    p0: *mut wasm_byte_vec_t,
    p1: *mut wasm_externtype_t,
) -> *mut wasm_exporttype_t {
    wasm_exporttype_new(Ptr::new(p0), Ptr::new(p1)).raw()
}

pub unsafe fn wasm_exporttype_new(name: Ptr<wasm_byte_vec_t>, type_: Ptr<wasm_externtype_t>) -> Ptr<wasm_exporttype_t> {
    rt::object!(Name, t = adopt_byte_vec(name));
    rt::scoped!(unique_ptr<ExternType, destroyer>, t_2 = adopt_externtype(type_));
    rt::scoped!(unique_ptr<ExportType, destroyer>, t_3 = ExportType::make(t, t_2.p()));
    release_exporttype(t_3.p())
}

#[unsafe(export_name = "wasm_exporttype_name")]
pub unsafe extern "C" fn wasm_exporttype_name_c(p0: *const wasm_exporttype_t) -> *const wasm_byte_vec_t {
    wasm_exporttype_name(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_exporttype_name(et: Ptr<wasm_exporttype_t>) -> Ptr<wasm_byte_vec_t> { hide_byte_vec_name(et.name()) }

#[unsafe(export_name = "wasm_exporttype_type")]
pub unsafe extern "C" fn wasm_exporttype_type_c(p0: *const wasm_exporttype_t) -> *const wasm_externtype_t {
    wasm_exporttype_type(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_exporttype_type(et: Ptr<wasm_exporttype_t>) -> Ptr<wasm_externtype_t> { hide_externtype(et.type_()) }

#[inline]
pub unsafe fn adopt_ref(x: Ptr<wasm_ref_t>) -> unique_ptr<Ref, destroyer> {
    unique_ptr::<Ref, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_own(x)).0))
}

#[inline]
pub unsafe fn hide_ref(x: Ptr<Ref>) -> Ptr<wasm_ref_t> { x.cast() }

#[inline]
pub unsafe fn hide_ref_mut(x: Ptr<Ref>) -> Ptr<wasm_ref_t> { x.cast() }

#[inline]
pub unsafe fn release_ref(x: Ptr<unique_ptr<Ref, destroyer>>) -> Ptr<wasm_ref_t> { hide_ref_mut(x.release()) }

#[inline]
pub unsafe fn reveal_ref_mut(x: Ptr<wasm_ref_t>) -> Ptr<Ref> { x.cast() }

#[inline]
pub unsafe fn reveal_ref(x: Ptr<wasm_ref_t>) -> Ptr<Ref> { x.cast() }

#[unsafe(export_name = "wasm_ref_copy")]
pub unsafe extern "C" fn wasm_ref_copy_c(p0: *const wasm_ref_t) -> *mut wasm_ref_t { wasm_ref_copy(Ptr::new(p0)).raw() }

pub unsafe fn wasm_ref_copy(t: Ptr<wasm_ref_t>) -> Ptr<wasm_ref_t> { release_ref(Ptr::to(&mut rt::scoped(t.copy()).0)) }

#[unsafe(export_name = "wasm_ref_delete")]
pub unsafe extern "C" fn wasm_ref_delete_c(p0: *mut wasm_ref_t) { wasm_ref_delete(Ptr::new(p0)) }

pub unsafe fn wasm_ref_delete(x: Ptr<wasm_ref_t>) {
    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[unsafe(export_name = "wasm_ref_get_host_info")]
pub unsafe extern "C" fn wasm_ref_get_host_info_c(p0: *const wasm_ref_t) -> *mut rt::c_void {
    wasm_ref_get_host_info(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_get_host_info(r: Ptr<wasm_ref_t>) -> Ptr<rt::c_void> { r.get_host_info() }

#[unsafe(export_name = "wasm_ref_same")]
pub unsafe extern "C" fn wasm_ref_same_c(p0: *const wasm_ref_t, p1: *const wasm_ref_t) -> bool {
    wasm_ref_same(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_ref_same(t1: Ptr<wasm_ref_t>, t2: Ptr<wasm_ref_t>) -> bool { t1.same(t2.cast()) }

#[unsafe(export_name = "wasm_ref_set_host_info")]
pub unsafe extern "C" fn wasm_ref_set_host_info_c(p0: *mut wasm_ref_t, p1: *mut rt::c_void) {
    wasm_ref_set_host_info(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_ref_set_host_info(r: Ptr<wasm_ref_t>, info: Ptr<rt::c_void>) { r.set_host_info(info, None); }

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_ref_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_ref_set_host_info_with_finalizer_c(
    p0: *mut wasm_ref_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_ref_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_ref_set_host_info_with_finalizer(
    r: Ptr<wasm_ref_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    r.set_host_info(info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_ref_t {
    pub _empty: u8,
}

rt::derives!(wasm_ref_t as Ref);

#[inline]
pub unsafe fn release_val(v: Ptr<Val>) -> wasm_val_t {
    let mut v2 = wasm_val_t { kind: hide_valkind(v.kind()), of: WasmValTUnion { i64_: 0 } };
    match v.kind() {
        ValKind::I32 => {
            *v2.of.i32_().m() = v.i32();
        }
        ValKind::I64 => {
            v2.of.i64_ = v.i64();
        }
        ValKind::F32 => {
            *v2.of.f32_().m() = v.f32();
        }
        ValKind::F64 => {
            *v2.of.f64_().m() = v.f64();
        }
        ValKind::EXTERNREF | ValKind::FUNCREF => {
            *v2.of.ref_().m() = release_ref(Ptr::to(&mut rt::scoped(v.release_ref()).0));
        }
    }
    v2
}

#[inline]
pub unsafe fn adopt_val(ret: Ptr<Val>, v: wasm_val_t) {
    match reveal_valkind(v.kind) {
        ValKind::I32 => {
            *ret.m() = Val::with_i32(*v.of.i32_());
        }
        ValKind::I64 => {
            *ret.m() = Val::with_isize(v.of.i64_);
        }
        ValKind::F32 => {
            *ret.m() = Val::with_f32(*v.of.f32_());
        }
        ValKind::F64 => {
            *ret.m() = Val::with_f64(*v.of.f64_());
        }
        ValKind::EXTERNREF | ValKind::FUNCREF => {
            *ret.m() = { Val::with_ref(Ptr::to(&mut rt::scoped(adopt_ref(*v.of.ref_())).0)) };
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct borrowed_val {
    pub it: Val,
}

impl borrowed_val {
    #[inline]
    pub unsafe fn new(v: Ptr<Val>) -> Self { Self { it: Val::new_move(v) } }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.it.is_ref() {
            Ptr::to(&mut rt::scoped(self.it.release_ref()).0).release();
        }
        self.it.destroy();
    }
}

impl rt::Destroy for borrowed_val {
    #[inline(always)]
    unsafe fn destroy(this: *mut borrowed_val) { borrowed_val::destroy(&*this) }
}

#[inline]
pub unsafe fn borrow_val(ret: Ptr<borrowed_val>, v: Ptr<wasm_val_t>) {
    rt::scoped!(Val, v2 = Val::new());
    match reveal_valkind(v.kind) {
        ValKind::I32 => {
            v2.assign_move(Ptr::to(&mut rt::scoped(Val::with_i32(*v.of.i32_())).0));
        }
        ValKind::I64 => {
            v2.assign_move(Ptr::to(&mut rt::scoped(Val::with_isize(v.of.i64_)).0));
        }
        ValKind::F32 => {
            v2.assign_move(Ptr::to(&mut rt::scoped(Val::with_f32(*v.of.f32_())).0));
        }
        ValKind::F64 => {
            v2.assign_move(Ptr::to(&mut rt::scoped(Val::with_f64(*v.of.f64_())).0));
        }
        ValKind::EXTERNREF | ValKind::FUNCREF => {
            v2.assign_move(Ptr::to(
                &mut rt::scoped(Val::with_ref(Ptr::to(&mut rt::scoped(adopt_ref(*v.of.ref_())).0))).0,
            ));
        }
    }
    *ret.m() = borrowed_val::new(v2.p());
}

#[inline]
pub unsafe fn adopt_val_vec(ret: Ptr<vec<Val>>, v: Ptr<wasm_val_vec_t>) {
    vec::adopt(ret, v.size, reveal_val_vec(v.data));
}

#[inline]
pub unsafe fn adopt_val_vec_mut(ret: Ptr<vec<Val>>, v: Ptr<wasm_val_vec_t>) {
    vec::adopt(ret, v.size, reveal_val_vec(v.data));
}

#[inline]
pub unsafe fn hide_val_vec_vec(v: Ptr<vec<Val>>) -> Ptr<wasm_val_vec_t> { v.cast() }

#[inline]
pub unsafe fn hide_val_vec_vec_mut(v: Ptr<vec<Val>>) -> Ptr<wasm_val_vec_t> { v.cast() }

#[inline]
pub unsafe fn hide_val_vec(v: Ptr<Val>) -> Ptr<wasm_val_t> { v.cast() }

#[inline]
pub unsafe fn release_val_vec(v: Ptr<vec<Val>>) -> wasm_val_vec_t {
    let v2 = wasm_val_vec_t { size: v.size(), data: hide_val_vec(v.release()) };
    v2
}

#[inline]
pub unsafe fn reveal_val_vec(v: Ptr<wasm_val_t>) -> Ptr<Val> { v.cast() }

#[unsafe(export_name = "wasm_val_vec_delete")]
pub unsafe extern "C" fn wasm_val_vec_delete_c(p0: *mut wasm_val_vec_t) { wasm_val_vec_delete(Ptr::new(p0)) }

pub unsafe fn wasm_val_vec_delete(v: Ptr<wasm_val_vec_t>) {
    rt::object!(vec<Val>, t = adopt_val_vec_mut(v));
}

#[unsafe(export_name = "wasm_val_vec_new_empty")]
pub unsafe extern "C" fn wasm_val_vec_new_empty_c(p0: *mut wasm_val_vec_t) { wasm_val_vec_new_empty(Ptr::new(p0)) }

pub unsafe fn wasm_val_vec_new_empty(out: Ptr<wasm_val_vec_t>) { wasm_val_vec_new_uninitialized(out, 0); }

#[unsafe(export_name = "wasm_val_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_val_vec_new_uninitialized_c(p0: *mut wasm_val_vec_t, p1: usize) {
    wasm_val_vec_new_uninitialized(Ptr::new(p0), p1)
}

pub unsafe fn wasm_val_vec_new_uninitialized(out: Ptr<wasm_val_vec_t>, size: usize) {
    rt::object!(t = vec::<Val>::make_uninitialized(size));
    *out.m() = release_val_vec(t);
}

const _: () = assert!(size_of::<wasm_val_t>() == size_of::<Val>(), "C/C++ incompatibility");

#[unsafe(export_name = "wasm_val_vec_new")]
pub unsafe extern "C" fn wasm_val_vec_new_c(p0: *mut wasm_val_vec_t, p1: usize, p2: *const wasm_val_t) {
    wasm_val_vec_new(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe fn wasm_val_vec_new(out: Ptr<wasm_val_vec_t>, size: usize, data: Ptr<wasm_val_t>) {
    rt::object!(mut v2 = vec::<Val>::make_uninitialized(size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::object!(Val, t = adopt_val(*data.add(i)));
            v2.index_mut(i).assign_move(t);
        }
        i += 1;
    }
    *out.m() = release_val_vec(v2.p());
}

#[unsafe(export_name = "wasm_val_vec_copy")]
pub unsafe extern "C" fn wasm_val_vec_copy_c(p0: *mut wasm_val_vec_t, p1: *const wasm_val_vec_t) {
    wasm_val_vec_copy(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_val_vec_copy(out: Ptr<wasm_val_vec_t>, v: Ptr<wasm_val_vec_t>) {
    rt::object!(mut v2 = vec::<Val>::make_uninitialized(v.size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            let mut val = rt::room!(wasm_val_t);
            wasm_val_copy(v.data.add(i), val.p());
            rt::object!(Val, t = adopt_val(val));
            v2.index_mut(i).assign_move(t);
        }
        i += 1;
    }
    *out.m() = release_val_vec(v2.p());
}

#[unsafe(export_name = "wasm_val_delete")]
pub unsafe extern "C" fn wasm_val_delete_c(p0: *mut wasm_val_t) { wasm_val_delete(Ptr::new(p0)) }

pub unsafe fn wasm_val_delete(v: Ptr<wasm_val_t>) {
    if is_ref(reveal_valkind(v.kind)) {
        Ptr::to(&mut rt::scoped(adopt_ref(*v.of.ref_())).0);
    }
}

#[unsafe(export_name = "wasm_val_copy")]
pub unsafe extern "C" fn wasm_val_copy_c(p0: *mut wasm_val_t, p1: *const wasm_val_t) {
    wasm_val_copy(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_val_copy(out: Ptr<wasm_val_t>, v: Ptr<wasm_val_t>) {
    *out.m() = *v;
    if is_ref(reveal_valkind(v.kind)) {
        rt::temp!(t, unique_ptr<Ref, destroyer>);
        *out.of.ref_().m() = if !(*v.of.ref_()).is_null() {
            *t.p().m() = (*v.of.ref_()).copy();
            release_ref(t.live())
        } else {
            Ptr::null()
        };
    }
}

//
// Runtime Objects

// Frames

#[inline]
pub unsafe fn adopt_frame(x: Ptr<wasm_frame_t>) -> unique_ptr<Frame, destroyer> {
    //
    // Runtime Objects

    // Frames

    unique_ptr::<Frame, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_own(x)).0))
}

#[inline]
pub unsafe fn hide_frame(x: Ptr<Frame>) -> Ptr<wasm_frame_t> {
    //
    // Runtime Objects

    // Frames

    x.cast()
}

#[inline]
pub unsafe fn release_frame(x: Ptr<unique_ptr<Frame, destroyer>>) -> Ptr<wasm_frame_t> {
    //
    // Runtime Objects

    // Frames

    hide_frame(x.release())
}

#[inline]
pub unsafe fn reveal_frame(x: Ptr<wasm_frame_t>) -> Ptr<Frame> {
    //
    // Runtime Objects

    // Frames

    x.cast()
}

#[unsafe(export_name = "wasm_frame_delete")]
pub unsafe extern "C" fn wasm_frame_delete_c(p0: *mut wasm_frame_t) { wasm_frame_delete(Ptr::new(p0)) }

pub unsafe fn wasm_frame_delete(x: Ptr<wasm_frame_t>) {
    //
    // Runtime Objects

    // Frames

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_frame_t {
    pub _empty: u8,
}

rt::derives!(wasm_frame_t as Frame);

#[inline]
pub unsafe fn adopt_frame_vec(ret: Ptr<vec<unique_ptr<Frame, destroyer>>>, v: Ptr<wasm_frame_vec_t>) {
    vec::adopt(ret, v.size, reveal_frame_vec(v.data));
}

#[inline]
pub unsafe fn hide_frame_vec(v: Ptr<unique_ptr<Frame, destroyer>>) -> Ptr<Ptr<wasm_frame_t>> { v.cast() }

#[inline]
pub unsafe fn release_frame_vec(v: Ptr<vec<unique_ptr<Frame, destroyer>>>) -> wasm_frame_vec_t {
    let v2 = wasm_frame_vec_t { size: v.size(), data: hide_frame_vec(v.release()) };
    v2
}

#[inline]
pub unsafe fn reveal_frame_vec(v: Ptr<Ptr<wasm_frame_t>>) -> Ptr<unique_ptr<Frame, destroyer>> { v.cast() }

#[unsafe(export_name = "wasm_frame_vec_copy")]
pub unsafe extern "C" fn wasm_frame_vec_copy_c(p0: *mut wasm_frame_vec_t, p1: *const wasm_frame_vec_t) {
    wasm_frame_vec_copy(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_frame_vec_copy(out: Ptr<wasm_frame_vec_t>, v: Ptr<wasm_frame_vec_t>) {
    rt::object!(mut v2 = vec::<unique_ptr<Frame, destroyer>>::make_uninitialized(v.size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<Frame, destroyer>, t = adopt_frame(wasm_frame_copy(*v.data.add(i))));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_frame_vec(v2.p());
}

#[unsafe(export_name = "wasm_frame_vec_delete")]
pub unsafe extern "C" fn wasm_frame_vec_delete_c(p0: *mut wasm_frame_vec_t) { wasm_frame_vec_delete(Ptr::new(p0)) }

pub unsafe fn wasm_frame_vec_delete(v: Ptr<wasm_frame_vec_t>) {
    rt::object!(vec<unique_ptr<Frame, destroyer>>, t = adopt_frame_vec(v));
}

#[unsafe(export_name = "wasm_frame_vec_new")]
pub unsafe extern "C" fn wasm_frame_vec_new_c(p0: *mut wasm_frame_vec_t, p1: usize, p2: *const Ptr<wasm_frame_t>) {
    wasm_frame_vec_new(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe fn wasm_frame_vec_new(out: Ptr<wasm_frame_vec_t>, size: usize, data: Ptr<Ptr<wasm_frame_t>>) {
    rt::object!(mut v2 = vec::<unique_ptr<Frame, destroyer>>::make_uninitialized(size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<Frame, destroyer>, t = adopt_frame(*data.add(i)));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_frame_vec(v2.p());
}

#[unsafe(export_name = "wasm_frame_vec_new_empty")]
pub unsafe extern "C" fn wasm_frame_vec_new_empty_c(p0: *mut wasm_frame_vec_t) {
    wasm_frame_vec_new_empty(Ptr::new(p0))
}

pub unsafe fn wasm_frame_vec_new_empty(out: Ptr<wasm_frame_vec_t>) { wasm_frame_vec_new_uninitialized(out, 0); }

#[unsafe(export_name = "wasm_frame_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_frame_vec_new_uninitialized_c(p0: *mut wasm_frame_vec_t, p1: usize) {
    wasm_frame_vec_new_uninitialized(Ptr::new(p0), p1)
}

pub unsafe fn wasm_frame_vec_new_uninitialized(out: Ptr<wasm_frame_vec_t>, size: usize) {
    rt::object!(t = vec::<unique_ptr<Frame, destroyer>>::make_uninitialized(size));
    *out.m() = release_frame_vec(t);
}

#[unsafe(export_name = "wasm_frame_copy")]
pub unsafe extern "C" fn wasm_frame_copy_c(p0: *const wasm_frame_t) -> *mut wasm_frame_t {
    wasm_frame_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_frame_copy(frame: Ptr<wasm_frame_t>) -> Ptr<wasm_frame_t> {
    release_frame(Ptr::to(&mut rt::scoped(frame.copy()).0))
}

#[unsafe(export_name = "wasm_frame_func_index")]
pub unsafe extern "C" fn wasm_frame_func_index_c(p0: *const wasm_frame_t) -> u32 { wasm_frame_func_index(Ptr::new(p0)) }

// Defined below along with wasm_instance_t.

pub unsafe fn wasm_frame_func_index(frame: Ptr<wasm_frame_t>) -> u32 { reveal_frame(frame).func_index() }

#[unsafe(export_name = "wasm_frame_func_offset")]
pub unsafe extern "C" fn wasm_frame_func_offset_c(p0: *const wasm_frame_t) -> usize {
    wasm_frame_func_offset(Ptr::new(p0))
}

pub unsafe fn wasm_frame_func_offset(frame: Ptr<wasm_frame_t>) -> usize { reveal_frame(frame).func_offset() }

#[unsafe(export_name = "wasm_frame_module_offset")]
pub unsafe extern "C" fn wasm_frame_module_offset_c(p0: *const wasm_frame_t) -> usize {
    wasm_frame_module_offset(Ptr::new(p0))
}

pub unsafe fn wasm_frame_module_offset(frame: Ptr<wasm_frame_t>) -> usize { reveal_frame(frame).module_offset() }

// Traps

#[inline]
pub unsafe fn adopt_trap(x: Ptr<wasm_trap_t>) -> unique_ptr<Trap, destroyer> {
    // Traps

    unique_ptr::<Trap, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_own(x)).0))
}

#[inline]
pub unsafe fn hide_trap(x: Ptr<Trap>) -> Ptr<wasm_trap_t> {
    // Traps

    x.cast()
}

#[inline]
pub unsafe fn hide_trap_mut(x: Ptr<Trap>) -> Ptr<wasm_trap_t> {
    // Traps

    x.cast()
}

#[inline]
pub unsafe fn release_trap(x: Ptr<unique_ptr<Trap, destroyer>>) -> Ptr<wasm_trap_t> {
    // Traps

    hide_trap_mut(x.release())
}

#[inline]
pub unsafe fn reveal_trap(x: Ptr<wasm_trap_t>) -> Ptr<Trap> {
    // Traps

    x.cast()
}

#[inline]
pub unsafe fn reveal_trap_mut(x: Ptr<wasm_trap_t>) -> Ptr<Trap> {
    // Traps

    x.cast()
}

#[unsafe(export_name = "wasm_ref_as_trap")]
pub unsafe extern "C" fn wasm_ref_as_trap_c(p0: *mut wasm_ref_t) -> *mut wasm_trap_t {
    wasm_ref_as_trap(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_trap(r: Ptr<wasm_ref_t>) -> Ptr<wasm_trap_t> {
    // Traps

    hide_trap_mut(reveal_ref_mut(r).cast())
}

#[unsafe(export_name = "wasm_ref_as_trap_const")]
pub unsafe extern "C" fn wasm_ref_as_trap_const_c(p0: *const wasm_ref_t) -> *const wasm_trap_t {
    wasm_ref_as_trap_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_trap_const(r: Ptr<wasm_ref_t>) -> Ptr<wasm_trap_t> {
    // Traps

    hide_trap(reveal_ref(r).cast())
}

#[unsafe(export_name = "wasm_trap_as_ref")]
pub unsafe extern "C" fn wasm_trap_as_ref_c(p0: *mut wasm_trap_t) -> *mut wasm_ref_t {
    wasm_trap_as_ref(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_trap_as_ref(r: Ptr<wasm_trap_t>) -> Ptr<wasm_ref_t> {
    // Traps

    hide_ref_mut(reveal_trap_mut(r).cast())
}

#[unsafe(export_name = "wasm_trap_as_ref_const")]
pub unsafe extern "C" fn wasm_trap_as_ref_const_c(p0: *const wasm_trap_t) -> *const wasm_ref_t {
    wasm_trap_as_ref_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_trap_as_ref_const(r: Ptr<wasm_trap_t>) -> Ptr<wasm_ref_t> {
    // Traps

    hide_ref(reveal_trap(r).cast())
}

#[unsafe(export_name = "wasm_trap_copy")]
pub unsafe extern "C" fn wasm_trap_copy_c(p0: *const wasm_trap_t) -> *mut wasm_trap_t {
    wasm_trap_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_trap_copy(t: Ptr<wasm_trap_t>) -> Ptr<wasm_trap_t> {
    // Traps

    release_trap(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_trap_delete")]
pub unsafe extern "C" fn wasm_trap_delete_c(p0: *mut wasm_trap_t) { wasm_trap_delete(Ptr::new(p0)) }

pub unsafe fn wasm_trap_delete(x: Ptr<wasm_trap_t>) {
    // Traps

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[unsafe(export_name = "wasm_trap_get_host_info")]
pub unsafe extern "C" fn wasm_trap_get_host_info_c(p0: *const wasm_trap_t) -> *mut rt::c_void {
    wasm_trap_get_host_info(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_trap_get_host_info(r: Ptr<wasm_trap_t>) -> Ptr<rt::c_void> {
    // Traps

    r.get_host_info()
}

#[unsafe(export_name = "wasm_trap_same")]
pub unsafe extern "C" fn wasm_trap_same_c(p0: *const wasm_trap_t, p1: *const wasm_trap_t) -> bool {
    wasm_trap_same(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_trap_same(t1: Ptr<wasm_trap_t>, t2: Ptr<wasm_trap_t>) -> bool {
    // Traps

    t1.same(t2.cast())
}

#[unsafe(export_name = "wasm_trap_set_host_info")]
pub unsafe extern "C" fn wasm_trap_set_host_info_c(p0: *mut wasm_trap_t, p1: *mut rt::c_void) {
    wasm_trap_set_host_info(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_trap_set_host_info(r: Ptr<wasm_trap_t>, info: Ptr<rt::c_void>) {
    // Traps

    r.set_host_info(info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_trap_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_trap_set_host_info_with_finalizer_c(
    p0: *mut wasm_trap_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_trap_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_trap_set_host_info_with_finalizer(
    r: Ptr<wasm_trap_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Traps

    r.set_host_info(info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_trap_t {
    pub _empty: u8,
}

rt::derives!(wasm_trap_t as Trap);

#[unsafe(export_name = "wasm_trap_new")]
pub unsafe extern "C" fn wasm_trap_new_c(p0: *mut wasm_store_t, p1: *const wasm_byte_vec_t) -> *mut wasm_trap_t {
    wasm_trap_new(Ptr::new(p0), Ptr::new(p1)).raw()
}

pub unsafe fn wasm_trap_new(store: Ptr<wasm_store_t>, message: Ptr<wasm_byte_vec_t>) -> Ptr<wasm_trap_t> {
    rt::object!(borrowed_vec, mut message_ = borrow_byte_vec(message));
    release_trap(Ptr::to(&mut rt::scoped(Trap::make(store.cast(), message_.it.p())).0))
}

#[unsafe(export_name = "wasm_trap_message")]
pub unsafe extern "C" fn wasm_trap_message_c(p0: *const wasm_trap_t, p1: *mut wasm_byte_vec_t) {
    wasm_trap_message(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_trap_message(trap: Ptr<wasm_trap_t>, out: Ptr<wasm_byte_vec_t>) {
    rt::object!(Name, t = reveal_trap(trap).message());
    *out.m() = release_byte_vec(t);
}

#[unsafe(export_name = "wasm_trap_origin")]
pub unsafe extern "C" fn wasm_trap_origin_c(p0: *const wasm_trap_t) -> *mut wasm_frame_t {
    wasm_trap_origin(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_trap_origin(trap: Ptr<wasm_trap_t>) -> Ptr<wasm_frame_t> {
    release_frame(Ptr::to(&mut rt::scoped(reveal_trap(trap).origin()).0))
}

#[unsafe(export_name = "wasm_trap_trace")]
pub unsafe extern "C" fn wasm_trap_trace_c(p0: *const wasm_trap_t, p1: *mut wasm_frame_vec_t) {
    wasm_trap_trace(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_trap_trace(trap: Ptr<wasm_trap_t>, out: Ptr<wasm_frame_vec_t>) {
    rt::object!(vec<unique_ptr<Frame, destroyer>>, t = reveal_trap(trap).trace());
    *out.m() = release_frame_vec(t);
}

// Foreign Objects

#[inline]
pub unsafe fn hide_foreign_mut(x: Ptr<Foreign>) -> Ptr<wasm_foreign_t> {
    // Foreign Objects

    x.cast()
}

#[inline]
pub unsafe fn hide_foreign(x: Ptr<Foreign>) -> Ptr<wasm_foreign_t> {
    // Foreign Objects

    x.cast()
}

#[inline]
pub unsafe fn release_foreign(x: Ptr<unique_ptr<Foreign, destroyer>>) -> Ptr<wasm_foreign_t> {
    // Foreign Objects

    hide_foreign_mut(x.release())
}

#[inline]
pub unsafe fn reveal_foreign_mut(x: Ptr<wasm_foreign_t>) -> Ptr<Foreign> {
    // Foreign Objects

    x.cast()
}

#[inline]
pub unsafe fn reveal_foreign(x: Ptr<wasm_foreign_t>) -> Ptr<Foreign> {
    // Foreign Objects

    x.cast()
}

#[unsafe(export_name = "wasm_foreign_as_ref")]
pub unsafe extern "C" fn wasm_foreign_as_ref_c(p0: *mut wasm_foreign_t) -> *mut wasm_ref_t {
    wasm_foreign_as_ref(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_foreign_as_ref(r: Ptr<wasm_foreign_t>) -> Ptr<wasm_ref_t> {
    // Foreign Objects

    hide_ref_mut(reveal_foreign_mut(r).cast())
}

#[unsafe(export_name = "wasm_foreign_as_ref_const")]
pub unsafe extern "C" fn wasm_foreign_as_ref_const_c(p0: *const wasm_foreign_t) -> *const wasm_ref_t {
    wasm_foreign_as_ref_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_foreign_as_ref_const(r: Ptr<wasm_foreign_t>) -> Ptr<wasm_ref_t> {
    // Foreign Objects

    hide_ref(reveal_foreign(r).cast())
}

#[unsafe(export_name = "wasm_foreign_copy")]
pub unsafe extern "C" fn wasm_foreign_copy_c(p0: *const wasm_foreign_t) -> *mut wasm_foreign_t {
    wasm_foreign_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_foreign_copy(t: Ptr<wasm_foreign_t>) -> Ptr<wasm_foreign_t> {
    // Foreign Objects

    release_foreign(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_foreign_delete")]
pub unsafe extern "C" fn wasm_foreign_delete_c(p0: *mut wasm_foreign_t) { wasm_foreign_delete(Ptr::new(p0)) }

pub unsafe fn wasm_foreign_delete(x: Ptr<wasm_foreign_t>) {
    // Foreign Objects

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[unsafe(export_name = "wasm_foreign_get_host_info")]
pub unsafe extern "C" fn wasm_foreign_get_host_info_c(p0: *const wasm_foreign_t) -> *mut rt::c_void {
    wasm_foreign_get_host_info(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_foreign_get_host_info(r: Ptr<wasm_foreign_t>) -> Ptr<rt::c_void> {
    // Foreign Objects

    r.get_host_info()
}

#[unsafe(export_name = "wasm_foreign_same")]
pub unsafe extern "C" fn wasm_foreign_same_c(p0: *const wasm_foreign_t, p1: *const wasm_foreign_t) -> bool {
    wasm_foreign_same(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_foreign_same(t1: Ptr<wasm_foreign_t>, t2: Ptr<wasm_foreign_t>) -> bool {
    // Foreign Objects

    t1.same(t2.cast())
}

#[unsafe(export_name = "wasm_foreign_set_host_info")]
pub unsafe extern "C" fn wasm_foreign_set_host_info_c(p0: *mut wasm_foreign_t, p1: *mut rt::c_void) {
    wasm_foreign_set_host_info(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_foreign_set_host_info(r: Ptr<wasm_foreign_t>, info: Ptr<rt::c_void>) {
    // Foreign Objects

    r.set_host_info(info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_foreign_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_foreign_set_host_info_with_finalizer_c(
    p0: *mut wasm_foreign_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_foreign_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_foreign_set_host_info_with_finalizer(
    r: Ptr<wasm_foreign_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Foreign Objects

    r.set_host_info(info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_foreign_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_ref_as_foreign")]
pub unsafe extern "C" fn wasm_ref_as_foreign_c(p0: *mut wasm_ref_t) -> *mut wasm_foreign_t {
    wasm_ref_as_foreign(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_foreign(r: Ptr<wasm_ref_t>) -> Ptr<wasm_foreign_t> {
    // Foreign Objects

    hide_foreign_mut(reveal_ref_mut(r).cast())
}

#[unsafe(export_name = "wasm_ref_as_foreign_const")]
pub unsafe extern "C" fn wasm_ref_as_foreign_const_c(p0: *const wasm_ref_t) -> *const wasm_foreign_t {
    wasm_ref_as_foreign_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_foreign_const(r: Ptr<wasm_ref_t>) -> Ptr<wasm_foreign_t> {
    // Foreign Objects

    hide_foreign(reveal_ref(r).cast())
}

rt::derives!(wasm_foreign_t as Foreign);

#[unsafe(export_name = "wasm_foreign_new")]
pub unsafe extern "C" fn wasm_foreign_new_c(p0: *mut wasm_store_t) -> *mut wasm_foreign_t {
    wasm_foreign_new(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_foreign_new(store: Ptr<wasm_store_t>) -> Ptr<wasm_foreign_t> {
    release_foreign(Ptr::to(&mut rt::scoped(Foreign::make(store.cast())).0))
}

// Modules

#[inline]
pub unsafe fn hide_module(x: Ptr<Module>) -> Ptr<wasm_module_t> {
    // Modules

    x.cast()
}

#[inline]
pub unsafe fn hide_module_mut(x: Ptr<Module>) -> Ptr<wasm_module_t> {
    // Modules

    x.cast()
}

#[inline]
pub unsafe fn hide_shared_module(x: Ptr<Shared>) -> Ptr<wasm_shared_module_t> {
    // Modules

    x.cast()
}

#[inline]
pub unsafe fn release_module(x: Ptr<unique_ptr<Module, destroyer>>) -> Ptr<wasm_module_t> {
    // Modules

    hide_module_mut(x.release())
}

#[inline]
pub unsafe fn release_shared_module(x: Ptr<unique_ptr<Shared, destroyer>>) -> Ptr<wasm_shared_module_t> {
    // Modules

    hide_shared_module(x.release())
}

#[inline]
pub unsafe fn reveal_module_mut(x: Ptr<wasm_module_t>) -> Ptr<Module> {
    // Modules

    x.cast()
}

#[inline]
pub unsafe fn reveal_module(x: Ptr<wasm_module_t>) -> Ptr<Module> {
    // Modules

    x.cast()
}

#[unsafe(export_name = "wasm_module_as_ref")]
pub unsafe extern "C" fn wasm_module_as_ref_c(p0: *mut wasm_module_t) -> *mut wasm_ref_t {
    wasm_module_as_ref(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_module_as_ref(r: Ptr<wasm_module_t>) -> Ptr<wasm_ref_t> {
    // Modules

    hide_ref_mut(reveal_module_mut(r).cast())
}

#[unsafe(export_name = "wasm_module_as_ref_const")]
pub unsafe extern "C" fn wasm_module_as_ref_const_c(p0: *const wasm_module_t) -> *const wasm_ref_t {
    wasm_module_as_ref_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_module_as_ref_const(r: Ptr<wasm_module_t>) -> Ptr<wasm_ref_t> {
    // Modules

    hide_ref(reveal_module(r).cast())
}

#[unsafe(export_name = "wasm_module_copy")]
pub unsafe extern "C" fn wasm_module_copy_c(p0: *const wasm_module_t) -> *mut wasm_module_t {
    wasm_module_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_module_copy(t: Ptr<wasm_module_t>) -> Ptr<wasm_module_t> {
    // Modules

    release_module(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_module_delete")]
pub unsafe extern "C" fn wasm_module_delete_c(p0: *mut wasm_module_t) { wasm_module_delete(Ptr::new(p0)) }

pub unsafe fn wasm_module_delete(x: Ptr<wasm_module_t>) {
    // Modules

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[unsafe(export_name = "wasm_module_get_host_info")]
pub unsafe extern "C" fn wasm_module_get_host_info_c(p0: *const wasm_module_t) -> *mut rt::c_void {
    wasm_module_get_host_info(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_module_get_host_info(r: Ptr<wasm_module_t>) -> Ptr<rt::c_void> {
    // Modules

    r.get_host_info()
}

#[unsafe(export_name = "wasm_module_same")]
pub unsafe extern "C" fn wasm_module_same_c(p0: *const wasm_module_t, p1: *const wasm_module_t) -> bool {
    wasm_module_same(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_module_same(t1: Ptr<wasm_module_t>, t2: Ptr<wasm_module_t>) -> bool {
    // Modules

    t1.same(t2.cast())
}

#[unsafe(export_name = "wasm_module_set_host_info")]
pub unsafe extern "C" fn wasm_module_set_host_info_c(p0: *mut wasm_module_t, p1: *mut rt::c_void) {
    wasm_module_set_host_info(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_module_set_host_info(r: Ptr<wasm_module_t>, info: Ptr<rt::c_void>) {
    // Modules

    r.set_host_info(info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_module_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_module_set_host_info_with_finalizer_c(
    p0: *mut wasm_module_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_module_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_module_set_host_info_with_finalizer(
    r: Ptr<wasm_module_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Modules

    r.set_host_info(info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_module_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_ref_as_module")]
pub unsafe extern "C" fn wasm_ref_as_module_c(p0: *mut wasm_ref_t) -> *mut wasm_module_t {
    wasm_ref_as_module(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_module(r: Ptr<wasm_ref_t>) -> Ptr<wasm_module_t> {
    // Modules

    hide_module_mut(reveal_ref_mut(r).cast())
}

#[unsafe(export_name = "wasm_ref_as_module_const")]
pub unsafe extern "C" fn wasm_ref_as_module_const_c(p0: *const wasm_ref_t) -> *const wasm_module_t {
    wasm_ref_as_module_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_module_const(r: Ptr<wasm_ref_t>) -> Ptr<wasm_module_t> {
    // Modules

    hide_module(reveal_ref(r).cast())
}

#[unsafe(export_name = "wasm_shared_module_delete")]
pub unsafe extern "C" fn wasm_shared_module_delete_c(p0: *mut wasm_shared_module_t) {
    wasm_shared_module_delete(Ptr::new(p0))
}

pub unsafe fn wasm_shared_module_delete(x: Ptr<wasm_shared_module_t>) {
    // Modules

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_shared_module_t {
    pub _empty: u8,
}

rt::derives!(wasm_module_t as Module);

#[unsafe(export_name = "wasm_module_validate")]
pub unsafe extern "C" fn wasm_module_validate_c(p0: *mut wasm_store_t, p1: *const wasm_byte_vec_t) -> bool {
    wasm_module_validate(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_module_validate(store: Ptr<wasm_store_t>, binary: Ptr<wasm_byte_vec_t>) -> bool {
    rt::object!(borrowed_vec, mut binary_ = borrow_byte_vec(binary));
    Module::validate(store.cast(), binary_.it.p())
}

#[unsafe(export_name = "wasm_module_new")]
pub unsafe extern "C" fn wasm_module_new_c(p0: *mut wasm_store_t, p1: *const wasm_byte_vec_t) -> *mut wasm_module_t {
    wasm_module_new(Ptr::new(p0), Ptr::new(p1)).raw()
}

pub unsafe fn wasm_module_new(store: Ptr<wasm_store_t>, binary: Ptr<wasm_byte_vec_t>) -> Ptr<wasm_module_t> {
    rt::object!(borrowed_vec, mut binary_ = borrow_byte_vec(binary));
    release_module(Ptr::to(&mut rt::scoped(Module::make(store.cast(), binary_.it.p())).0))
}

#[unsafe(export_name = "wasm_module_imports")]
pub unsafe extern "C" fn wasm_module_imports_c(p0: *const wasm_module_t, p1: *mut wasm_importtype_vec_t) {
    wasm_module_imports(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_module_imports(module: Ptr<wasm_module_t>, out: Ptr<wasm_importtype_vec_t>) {
    rt::object!(vec<unique_ptr<ImportType, destroyer>>, t = reveal_module(module).imports());
    *out.m() = release_importtype_vec(t);
}

#[unsafe(export_name = "wasm_module_exports")]
pub unsafe extern "C" fn wasm_module_exports_c(p0: *const wasm_module_t, p1: *mut wasm_exporttype_vec_t) {
    wasm_module_exports(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_module_exports(module: Ptr<wasm_module_t>, out: Ptr<wasm_exporttype_vec_t>) {
    rt::object!(vec<unique_ptr<ExportType, destroyer>>, t = reveal_module(module).exports());
    *out.m() = release_exporttype_vec(t);
}

#[unsafe(export_name = "wasm_module_serialize")]
pub unsafe extern "C" fn wasm_module_serialize_c(p0: *const wasm_module_t, p1: *mut wasm_byte_vec_t) {
    wasm_module_serialize(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_module_serialize(module: Ptr<wasm_module_t>, out: Ptr<wasm_byte_vec_t>) {
    rt::object!(Name, t = reveal_module(module).serialize());
    *out.m() = release_byte_vec(t);
}

#[unsafe(export_name = "wasm_module_deserialize")]
pub unsafe extern "C" fn wasm_module_deserialize_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_byte_vec_t,
) -> *mut wasm_module_t {
    wasm_module_deserialize(Ptr::new(p0), Ptr::new(p1)).raw()
}

pub unsafe fn wasm_module_deserialize(store: Ptr<wasm_store_t>, binary: Ptr<wasm_byte_vec_t>) -> Ptr<wasm_module_t> {
    rt::object!(borrowed_vec, mut binary_ = borrow_byte_vec(binary));
    release_module(Ptr::to(&mut rt::scoped(Module::deserialize(store.cast(), binary_.it.p())).0))
}

#[unsafe(export_name = "wasm_module_share")]
pub unsafe extern "C" fn wasm_module_share_c(p0: *const wasm_module_t) -> *mut wasm_shared_module_t {
    wasm_module_share(Ptr::new(p0)).raw()
}

// Modules

pub unsafe fn wasm_module_share(module: Ptr<wasm_module_t>) -> Ptr<wasm_shared_module_t> {
    release_shared_module(Ptr::to(&mut rt::scoped(reveal_module(module).share()).0))
}

#[unsafe(export_name = "wasm_module_obtain")]
pub unsafe extern "C" fn wasm_module_obtain_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_shared_module_t,
) -> *mut wasm_module_t {
    wasm_module_obtain(Ptr::new(p0), Ptr::new(p1)).raw()
}

// Modules

pub unsafe fn wasm_module_obtain(store: Ptr<wasm_store_t>, shared: Ptr<wasm_shared_module_t>) -> Ptr<wasm_module_t> {
    release_module(Ptr::to(&mut rt::scoped(Module::obtain(store.cast(), shared.cast())).0))
}

// Function Instances

#[inline]
pub unsafe fn hide_func(x: Ptr<Func>) -> Ptr<wasm_func_t> {
    // Function Instances

    x.cast()
}

#[inline]
pub unsafe fn hide_func_mut(x: Ptr<Func>) -> Ptr<wasm_func_t> {
    // Function Instances

    x.cast()
}

#[inline]
pub unsafe fn release_func(x: Ptr<unique_ptr<Func, destroyer>>) -> Ptr<wasm_func_t> {
    // Function Instances

    hide_func_mut(x.release())
}

#[inline]
pub unsafe fn reveal_func(x: Ptr<wasm_func_t>) -> Ptr<Func> {
    // Function Instances

    x.cast()
}

#[inline]
pub unsafe fn reveal_func_mut(x: Ptr<wasm_func_t>) -> Ptr<Func> {
    // Function Instances

    x.cast()
}

#[unsafe(export_name = "wasm_func_as_ref")]
pub unsafe extern "C" fn wasm_func_as_ref_c(p0: *mut wasm_func_t) -> *mut wasm_ref_t {
    wasm_func_as_ref(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_func_as_ref(r: Ptr<wasm_func_t>) -> Ptr<wasm_ref_t> {
    // Function Instances

    hide_ref_mut(reveal_func_mut(r).cast())
}

#[unsafe(export_name = "wasm_func_as_ref_const")]
pub unsafe extern "C" fn wasm_func_as_ref_const_c(p0: *const wasm_func_t) -> *const wasm_ref_t {
    wasm_func_as_ref_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_func_as_ref_const(r: Ptr<wasm_func_t>) -> Ptr<wasm_ref_t> {
    // Function Instances

    hide_ref(reveal_func(r).cast())
}

#[unsafe(export_name = "wasm_func_copy")]
pub unsafe extern "C" fn wasm_func_copy_c(p0: *const wasm_func_t) -> *mut wasm_func_t {
    wasm_func_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_func_copy(t: Ptr<wasm_func_t>) -> Ptr<wasm_func_t> {
    // Function Instances

    release_func(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_func_delete")]
pub unsafe extern "C" fn wasm_func_delete_c(p0: *mut wasm_func_t) { wasm_func_delete(Ptr::new(p0)) }

pub unsafe fn wasm_func_delete(x: Ptr<wasm_func_t>) {
    // Function Instances

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[unsafe(export_name = "wasm_func_get_host_info")]
pub unsafe extern "C" fn wasm_func_get_host_info_c(p0: *const wasm_func_t) -> *mut rt::c_void {
    wasm_func_get_host_info(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_func_get_host_info(r: Ptr<wasm_func_t>) -> Ptr<rt::c_void> {
    // Function Instances

    r.get_host_info()
}

#[unsafe(export_name = "wasm_func_same")]
pub unsafe extern "C" fn wasm_func_same_c(p0: *const wasm_func_t, p1: *const wasm_func_t) -> bool {
    wasm_func_same(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_func_same(t1: Ptr<wasm_func_t>, t2: Ptr<wasm_func_t>) -> bool {
    // Function Instances

    t1.same(t2.cast())
}

#[unsafe(export_name = "wasm_func_set_host_info")]
pub unsafe extern "C" fn wasm_func_set_host_info_c(p0: *mut wasm_func_t, p1: *mut rt::c_void) {
    wasm_func_set_host_info(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_func_set_host_info(r: Ptr<wasm_func_t>, info: Ptr<rt::c_void>) {
    // Function Instances

    r.set_host_info(info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_func_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_func_set_host_info_with_finalizer_c(
    p0: *mut wasm_func_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_func_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_func_set_host_info_with_finalizer(
    r: Ptr<wasm_func_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Function Instances

    r.set_host_info(info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_func_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_ref_as_func")]
pub unsafe extern "C" fn wasm_ref_as_func_c(p0: *mut wasm_ref_t) -> *mut wasm_func_t {
    wasm_ref_as_func(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_func(r: Ptr<wasm_ref_t>) -> Ptr<wasm_func_t> {
    // Function Instances

    hide_func_mut(reveal_ref_mut(r).cast())
}

#[unsafe(export_name = "wasm_ref_as_func_const")]
pub unsafe extern "C" fn wasm_ref_as_func_const_c(p0: *const wasm_ref_t) -> *const wasm_func_t {
    wasm_ref_as_func_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_func_const(r: Ptr<wasm_ref_t>) -> Ptr<wasm_func_t> {
    // Function Instances

    hide_func(reveal_ref(r).cast())
}

rt::derives!(wasm_func_t as Func);

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_callback(
    env: Ptr<rt::c_void>,
    args: Ptr<vec<Val>>,
    results: Ptr<vec<Val>>,
) -> unique_ptr<Trap, destroyer> {
    let f: Option<unsafe fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t> =
        rt::fn_from_address(env.raw() as usize);
    adopt_trap(Ptr::new(rt::known(f)(hide_val_vec_vec(args).raw(), hide_val_vec_vec_mut(results).raw())))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_callback_plain(
    p0: *mut rt::c_void,
    p1: *const vec<Val>,
    p2: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    wasm_callback(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_callback_env_t {
    pub callback: Option<unsafe fn(*mut rt::c_void, *const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
    pub env: Ptr<rt::c_void>,
    pub finalizer: Option<unsafe fn(*mut rt::c_void)>,
}

pub unsafe fn wasm_callback_with_env(
    env: Ptr<rt::c_void>,
    args: Ptr<vec<Val>>,
    results: Ptr<vec<Val>>,
) -> unique_ptr<Trap, destroyer> {
    let t = env.cast::<wasm_callback_env_t>();
    adopt_trap(Ptr::new(rt::known(t.callback)(
        t.env.raw(),
        hide_val_vec_vec(args).raw(),
        hide_val_vec_vec_mut(results).raw(),
    )))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_callback_with_env_plain(
    p0: *mut rt::c_void,
    p1: *const vec<Val>,
    p2: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    wasm_callback_with_env(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn wasm_callback_env_finalizer(env: Ptr<rt::c_void>) {
    let t = env.cast::<wasm_callback_env_t>();
    if t.finalizer.is_some() {
        rt::known(t.finalizer)(t.env.raw());
    }
    if !t.is_null() {
        rt::operator_delete(t.cast::<rt::c_void>());
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_callback_env_finalizer_plain(p0: *mut rt::c_void) { wasm_callback_env_finalizer(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_func_new")]
pub unsafe extern "C" fn wasm_func_new_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_functype_t,
    p2: Option<unsafe extern "C" fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
) -> *mut wasm_func_t {
    wasm_func_new(Ptr::new(p0), Ptr::new(p1), rt::plain_callback(p2)).raw()
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_func_new(
    store: Ptr<wasm_store_t>,
    type_: Ptr<wasm_functype_t>,
    callback: Option<unsafe fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
) -> Ptr<wasm_func_t> {
    release_func(Ptr::to(
        &mut rt::scoped(Func::make_with_env(
            store.cast(),
            type_.cast(),
            Some(wasm_callback_plain),
            Ptr::new(rt::fn_address(callback) as *mut rt::c_void),
            None,
        ))
        .0,
    ))
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_func_new_with_env")]
pub unsafe extern "C" fn wasm_func_new_with_env_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_functype_t,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void, *const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
    p3: *mut rt::c_void,
    p4: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> *mut wasm_func_t {
    wasm_func_new_with_env(Ptr::new(p0), Ptr::new(p1), rt::plain_callback(p2), Ptr::new(p3), rt::plain_callback(p4))
        .raw()
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_func_new_with_env(
    store: Ptr<wasm_store_t>,
    type_: Ptr<wasm_functype_t>,
    callback: Option<unsafe fn(*mut rt::c_void, *const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
    env: Ptr<rt::c_void>,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) -> Ptr<wasm_func_t> {
    let env2 = rt::new_at(
        rt::operator_new(size_of::<wasm_callback_env_t>()).cast::<wasm_callback_env_t>(),
        wasm_callback_env_t { callback, env, finalizer },
    );
    release_func(Ptr::to(
        &mut rt::scoped(Func::make_with_env(
            store.cast(),
            type_.cast(),
            Some(wasm_callback_with_env_plain),
            env2.cast(),
            Some(wasm_callback_env_finalizer_plain),
        ))
        .0,
    ))
}

#[unsafe(export_name = "wasm_func_type")]
pub unsafe extern "C" fn wasm_func_type_c(p0: *const wasm_func_t) -> *mut wasm_functype_t {
    wasm_func_type(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_func_type(func: Ptr<wasm_func_t>) -> Ptr<wasm_functype_t> {
    release_functype(Ptr::to(&mut rt::scoped(func.type_()).0))
}

#[unsafe(export_name = "wasm_func_param_arity")]
pub unsafe extern "C" fn wasm_func_param_arity_c(p0: *const wasm_func_t) -> usize {
    wasm_func_param_arity(Ptr::new(p0))
}

pub unsafe fn wasm_func_param_arity(func: Ptr<wasm_func_t>) -> usize { func.param_arity() }

#[unsafe(export_name = "wasm_func_result_arity")]
pub unsafe extern "C" fn wasm_func_result_arity_c(p0: *const wasm_func_t) -> usize {
    wasm_func_result_arity(Ptr::new(p0))
}

pub unsafe fn wasm_func_result_arity(func: Ptr<wasm_func_t>) -> usize { func.result_arity() }

#[unsafe(export_name = "wasm_func_call")]
pub unsafe extern "C" fn wasm_func_call_c(
    p0: *const wasm_func_t,
    p1: *const wasm_val_vec_t,
    p2: *mut wasm_val_vec_t,
) -> *mut wasm_trap_t {
    wasm_func_call(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2)).raw()
}

pub unsafe fn wasm_func_call(
    func: Ptr<wasm_func_t>,
    args: Ptr<wasm_val_vec_t>,
    results: Ptr<wasm_val_vec_t>,
) -> Ptr<wasm_trap_t> {
    rt::object!(vec<Val>, mut v8_results = adopt_val_vec_mut(results));
    let ret_: Ptr<wasm_trap_t> = {
        rt::object!(vec<Val>, t = adopt_val_vec(args));
        rt::scoped!(unique_ptr<Trap, destroyer>, t_2 = func.call(t, v8_results.p()));
        release_trap(t_2.p())
    };
    *results.m() = release_val_vec(v8_results.p());
    ret_
}

// Global Instances

#[inline]
pub unsafe fn hide_global(x: Ptr<Global>) -> Ptr<wasm_global_t> {
    // Global Instances

    x.cast()
}

#[inline]
pub unsafe fn hide_global_mut(x: Ptr<Global>) -> Ptr<wasm_global_t> {
    // Global Instances

    x.cast()
}

#[inline]
pub unsafe fn release_global(x: Ptr<unique_ptr<Global, destroyer>>) -> Ptr<wasm_global_t> {
    // Global Instances

    hide_global_mut(x.release())
}

#[inline]
pub unsafe fn reveal_global(x: Ptr<wasm_global_t>) -> Ptr<Global> {
    // Global Instances

    x.cast()
}

#[inline]
pub unsafe fn reveal_global_mut(x: Ptr<wasm_global_t>) -> Ptr<Global> {
    // Global Instances

    x.cast()
}

#[unsafe(export_name = "wasm_global_as_ref")]
pub unsafe extern "C" fn wasm_global_as_ref_c(p0: *mut wasm_global_t) -> *mut wasm_ref_t {
    wasm_global_as_ref(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_global_as_ref(r: Ptr<wasm_global_t>) -> Ptr<wasm_ref_t> {
    // Global Instances

    hide_ref_mut(reveal_global_mut(r).cast())
}

#[unsafe(export_name = "wasm_global_as_ref_const")]
pub unsafe extern "C" fn wasm_global_as_ref_const_c(p0: *const wasm_global_t) -> *const wasm_ref_t {
    wasm_global_as_ref_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_global_as_ref_const(r: Ptr<wasm_global_t>) -> Ptr<wasm_ref_t> {
    // Global Instances

    hide_ref(reveal_global(r).cast())
}

#[unsafe(export_name = "wasm_global_copy")]
pub unsafe extern "C" fn wasm_global_copy_c(p0: *const wasm_global_t) -> *mut wasm_global_t {
    wasm_global_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_global_copy(t: Ptr<wasm_global_t>) -> Ptr<wasm_global_t> {
    // Global Instances

    release_global(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_global_delete")]
pub unsafe extern "C" fn wasm_global_delete_c(p0: *mut wasm_global_t) { wasm_global_delete(Ptr::new(p0)) }

pub unsafe fn wasm_global_delete(x: Ptr<wasm_global_t>) {
    // Global Instances

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[unsafe(export_name = "wasm_global_get_host_info")]
pub unsafe extern "C" fn wasm_global_get_host_info_c(p0: *const wasm_global_t) -> *mut rt::c_void {
    wasm_global_get_host_info(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_global_get_host_info(r: Ptr<wasm_global_t>) -> Ptr<rt::c_void> {
    // Global Instances

    r.get_host_info()
}

#[unsafe(export_name = "wasm_global_same")]
pub unsafe extern "C" fn wasm_global_same_c(p0: *const wasm_global_t, p1: *const wasm_global_t) -> bool {
    wasm_global_same(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_global_same(t1: Ptr<wasm_global_t>, t2: Ptr<wasm_global_t>) -> bool {
    // Global Instances

    t1.same(t2.cast())
}

#[unsafe(export_name = "wasm_global_set_host_info")]
pub unsafe extern "C" fn wasm_global_set_host_info_c(p0: *mut wasm_global_t, p1: *mut rt::c_void) {
    wasm_global_set_host_info(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_global_set_host_info(r: Ptr<wasm_global_t>, info: Ptr<rt::c_void>) {
    // Global Instances

    r.set_host_info(info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_global_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_global_set_host_info_with_finalizer_c(
    p0: *mut wasm_global_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_global_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_global_set_host_info_with_finalizer(
    r: Ptr<wasm_global_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Global Instances

    r.set_host_info(info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_global_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_ref_as_global")]
pub unsafe extern "C" fn wasm_ref_as_global_c(p0: *mut wasm_ref_t) -> *mut wasm_global_t {
    wasm_ref_as_global(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_global(r: Ptr<wasm_ref_t>) -> Ptr<wasm_global_t> {
    // Global Instances

    hide_global_mut(reveal_ref_mut(r).cast())
}

#[unsafe(export_name = "wasm_ref_as_global_const")]
pub unsafe extern "C" fn wasm_ref_as_global_const_c(p0: *const wasm_ref_t) -> *const wasm_global_t {
    wasm_ref_as_global_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_global_const(r: Ptr<wasm_ref_t>) -> Ptr<wasm_global_t> {
    // Global Instances

    hide_global(reveal_ref(r).cast())
}

rt::derives!(wasm_global_t as Global);

#[unsafe(export_name = "wasm_global_new")]
pub unsafe extern "C" fn wasm_global_new_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_globaltype_t,
    p2: *const wasm_val_t,
) -> *mut wasm_global_t {
    wasm_global_new(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2)).raw()
}

pub unsafe fn wasm_global_new(
    store: Ptr<wasm_store_t>,
    type_: Ptr<wasm_globaltype_t>,
    val: Ptr<wasm_val_t>,
) -> Ptr<wasm_global_t> {
    rt::object!(borrowed_val, mut val_ = borrow_val(val));
    release_global(Ptr::to(&mut rt::scoped(Global::make(store.cast(), type_.cast(), val_.it.p())).0))
}

#[unsafe(export_name = "wasm_global_type")]
pub unsafe extern "C" fn wasm_global_type_c(p0: *const wasm_global_t) -> *mut wasm_globaltype_t {
    wasm_global_type(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_global_type(global: Ptr<wasm_global_t>) -> Ptr<wasm_globaltype_t> {
    release_globaltype(Ptr::to(&mut rt::scoped(global.type_()).0))
}

#[unsafe(export_name = "wasm_global_get")]
pub unsafe extern "C" fn wasm_global_get_c(p0: *const wasm_global_t, p1: *mut wasm_val_t) {
    wasm_global_get(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_global_get(global: Ptr<wasm_global_t>, out: Ptr<wasm_val_t>) {
    rt::object!(Val, t = global.get());
    *out.m() = release_val(t);
}

#[unsafe(export_name = "wasm_global_set")]
pub unsafe extern "C" fn wasm_global_set_c(p0: *mut wasm_global_t, p1: *const wasm_val_t) {
    wasm_global_set(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_global_set(global: Ptr<wasm_global_t>, val: Ptr<wasm_val_t>) {
    rt::object!(borrowed_val, mut val_ = borrow_val(val));
    global.set(val_.it.p());
}

// Table Instances

#[inline]
pub unsafe fn hide_table_mut(x: Ptr<Table>) -> Ptr<wasm_table_t> {
    // Table Instances

    x.cast()
}

#[inline]
pub unsafe fn hide_table(x: Ptr<Table>) -> Ptr<wasm_table_t> {
    // Table Instances

    x.cast()
}

#[inline]
pub unsafe fn release_table(x: Ptr<unique_ptr<Table, destroyer>>) -> Ptr<wasm_table_t> {
    // Table Instances

    hide_table_mut(x.release())
}

#[inline]
pub unsafe fn reveal_table_mut(x: Ptr<wasm_table_t>) -> Ptr<Table> {
    // Table Instances

    x.cast()
}

#[inline]
pub unsafe fn reveal_table(x: Ptr<wasm_table_t>) -> Ptr<Table> {
    // Table Instances

    x.cast()
}

#[unsafe(export_name = "wasm_ref_as_table")]
pub unsafe extern "C" fn wasm_ref_as_table_c(p0: *mut wasm_ref_t) -> *mut wasm_table_t {
    wasm_ref_as_table(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_table(r: Ptr<wasm_ref_t>) -> Ptr<wasm_table_t> {
    // Table Instances

    hide_table_mut(reveal_ref_mut(r).cast())
}

#[unsafe(export_name = "wasm_ref_as_table_const")]
pub unsafe extern "C" fn wasm_ref_as_table_const_c(p0: *const wasm_ref_t) -> *const wasm_table_t {
    wasm_ref_as_table_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_table_const(r: Ptr<wasm_ref_t>) -> Ptr<wasm_table_t> {
    // Table Instances

    hide_table(reveal_ref(r).cast())
}

#[unsafe(export_name = "wasm_table_as_ref")]
pub unsafe extern "C" fn wasm_table_as_ref_c(p0: *mut wasm_table_t) -> *mut wasm_ref_t {
    wasm_table_as_ref(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_table_as_ref(r: Ptr<wasm_table_t>) -> Ptr<wasm_ref_t> {
    // Table Instances

    hide_ref_mut(reveal_table_mut(r).cast())
}

#[unsafe(export_name = "wasm_table_as_ref_const")]
pub unsafe extern "C" fn wasm_table_as_ref_const_c(p0: *const wasm_table_t) -> *const wasm_ref_t {
    wasm_table_as_ref_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_table_as_ref_const(r: Ptr<wasm_table_t>) -> Ptr<wasm_ref_t> {
    // Table Instances

    hide_ref(reveal_table(r).cast())
}

#[unsafe(export_name = "wasm_table_copy")]
pub unsafe extern "C" fn wasm_table_copy_c(p0: *const wasm_table_t) -> *mut wasm_table_t {
    wasm_table_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_table_copy(t: Ptr<wasm_table_t>) -> Ptr<wasm_table_t> {
    // Table Instances

    release_table(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_table_delete")]
pub unsafe extern "C" fn wasm_table_delete_c(p0: *mut wasm_table_t) { wasm_table_delete(Ptr::new(p0)) }

pub unsafe fn wasm_table_delete(x: Ptr<wasm_table_t>) {
    // Table Instances

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[unsafe(export_name = "wasm_table_get_host_info")]
pub unsafe extern "C" fn wasm_table_get_host_info_c(p0: *const wasm_table_t) -> *mut rt::c_void {
    wasm_table_get_host_info(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_table_get_host_info(r: Ptr<wasm_table_t>) -> Ptr<rt::c_void> {
    // Table Instances

    r.get_host_info()
}

#[unsafe(export_name = "wasm_table_same")]
pub unsafe extern "C" fn wasm_table_same_c(p0: *const wasm_table_t, p1: *const wasm_table_t) -> bool {
    wasm_table_same(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_table_same(t1: Ptr<wasm_table_t>, t2: Ptr<wasm_table_t>) -> bool {
    // Table Instances

    t1.same(t2.cast())
}

#[unsafe(export_name = "wasm_table_set_host_info")]
pub unsafe extern "C" fn wasm_table_set_host_info_c(p0: *mut wasm_table_t, p1: *mut rt::c_void) {
    wasm_table_set_host_info(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_table_set_host_info(r: Ptr<wasm_table_t>, info: Ptr<rt::c_void>) {
    // Table Instances

    r.set_host_info(info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_table_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_table_set_host_info_with_finalizer_c(
    p0: *mut wasm_table_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_table_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_table_set_host_info_with_finalizer(
    r: Ptr<wasm_table_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Table Instances

    r.set_host_info(info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_table_t {
    pub _empty: u8,
}

rt::derives!(wasm_table_t as Table);

#[unsafe(export_name = "wasm_table_new")]
pub unsafe extern "C" fn wasm_table_new_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_tabletype_t,
    p2: *mut wasm_ref_t,
) -> *mut wasm_table_t {
    wasm_table_new(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2)).raw()
}

pub unsafe fn wasm_table_new(
    store: Ptr<wasm_store_t>,
    type_: Ptr<wasm_tabletype_t>,
    ref_: Ptr<wasm_ref_t>,
) -> Ptr<wasm_table_t> {
    release_table(Ptr::to(&mut rt::scoped(Table::make(store.cast(), type_.cast(), ref_.cast())).0))
}

#[unsafe(export_name = "wasm_table_type")]
pub unsafe extern "C" fn wasm_table_type_c(p0: *const wasm_table_t) -> *mut wasm_tabletype_t {
    wasm_table_type(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_table_type(table: Ptr<wasm_table_t>) -> Ptr<wasm_tabletype_t> {
    release_tabletype(Ptr::to(&mut rt::scoped(table.type_()).0))
}

#[unsafe(export_name = "wasm_table_get")]
pub unsafe extern "C" fn wasm_table_get_c(p0: *const wasm_table_t, p1: u32) -> *mut wasm_ref_t {
    wasm_table_get(Ptr::new(p0), p1).raw()
}

pub unsafe fn wasm_table_get(table: Ptr<wasm_table_t>, index: u32) -> Ptr<wasm_ref_t> {
    release_ref(Ptr::to(&mut rt::scoped(table.get(index)).0))
}

#[unsafe(export_name = "wasm_table_set")]
pub unsafe extern "C" fn wasm_table_set_c(p0: *mut wasm_table_t, p1: u32, p2: *mut wasm_ref_t) -> bool {
    wasm_table_set(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe fn wasm_table_set(table: Ptr<wasm_table_t>, index: u32, ref_: Ptr<wasm_ref_t>) -> bool {
    table.set(index, ref_.cast())
}

#[unsafe(export_name = "wasm_table_size")]
pub unsafe extern "C" fn wasm_table_size_c(p0: *const wasm_table_t) -> u32 { wasm_table_size(Ptr::new(p0)) }

pub unsafe fn wasm_table_size(table: Ptr<wasm_table_t>) -> u32 { table.size() }

#[unsafe(export_name = "wasm_table_grow")]
pub unsafe extern "C" fn wasm_table_grow_c(p0: *mut wasm_table_t, p1: u32, p2: *mut wasm_ref_t) -> bool {
    wasm_table_grow(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe fn wasm_table_grow(table: Ptr<wasm_table_t>, delta: u32, ref_: Ptr<wasm_ref_t>) -> bool {
    table.grow(delta, ref_.cast())
}

// Memory Instances

#[inline]
pub unsafe fn hide_memory_mut(x: Ptr<Memory>) -> Ptr<wasm_memory_t> {
    // Memory Instances

    x.cast()
}

#[inline]
pub unsafe fn hide_memory(x: Ptr<Memory>) -> Ptr<wasm_memory_t> {
    // Memory Instances

    x.cast()
}

#[inline]
pub unsafe fn release_memory(x: Ptr<unique_ptr<Memory, destroyer>>) -> Ptr<wasm_memory_t> {
    // Memory Instances

    hide_memory_mut(x.release())
}

#[inline]
pub unsafe fn reveal_memory_mut(x: Ptr<wasm_memory_t>) -> Ptr<Memory> {
    // Memory Instances

    x.cast()
}

#[inline]
pub unsafe fn reveal_memory(x: Ptr<wasm_memory_t>) -> Ptr<Memory> {
    // Memory Instances

    x.cast()
}

#[unsafe(export_name = "wasm_memory_as_ref")]
pub unsafe extern "C" fn wasm_memory_as_ref_c(p0: *mut wasm_memory_t) -> *mut wasm_ref_t {
    wasm_memory_as_ref(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_memory_as_ref(r: Ptr<wasm_memory_t>) -> Ptr<wasm_ref_t> {
    // Memory Instances

    hide_ref_mut(reveal_memory_mut(r).cast())
}

#[unsafe(export_name = "wasm_memory_as_ref_const")]
pub unsafe extern "C" fn wasm_memory_as_ref_const_c(p0: *const wasm_memory_t) -> *const wasm_ref_t {
    wasm_memory_as_ref_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_memory_as_ref_const(r: Ptr<wasm_memory_t>) -> Ptr<wasm_ref_t> {
    // Memory Instances

    hide_ref(reveal_memory(r).cast())
}

#[unsafe(export_name = "wasm_memory_copy")]
pub unsafe extern "C" fn wasm_memory_copy_c(p0: *const wasm_memory_t) -> *mut wasm_memory_t {
    wasm_memory_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_memory_copy(t: Ptr<wasm_memory_t>) -> Ptr<wasm_memory_t> {
    // Memory Instances

    release_memory(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_memory_delete")]
pub unsafe extern "C" fn wasm_memory_delete_c(p0: *mut wasm_memory_t) { wasm_memory_delete(Ptr::new(p0)) }

pub unsafe fn wasm_memory_delete(x: Ptr<wasm_memory_t>) {
    // Memory Instances

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[unsafe(export_name = "wasm_memory_get_host_info")]
pub unsafe extern "C" fn wasm_memory_get_host_info_c(p0: *const wasm_memory_t) -> *mut rt::c_void {
    wasm_memory_get_host_info(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_memory_get_host_info(r: Ptr<wasm_memory_t>) -> Ptr<rt::c_void> {
    // Memory Instances

    r.get_host_info()
}

#[unsafe(export_name = "wasm_memory_same")]
pub unsafe extern "C" fn wasm_memory_same_c(p0: *const wasm_memory_t, p1: *const wasm_memory_t) -> bool {
    wasm_memory_same(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_memory_same(t1: Ptr<wasm_memory_t>, t2: Ptr<wasm_memory_t>) -> bool {
    // Memory Instances

    t1.same(t2.cast())
}

#[unsafe(export_name = "wasm_memory_set_host_info")]
pub unsafe extern "C" fn wasm_memory_set_host_info_c(p0: *mut wasm_memory_t, p1: *mut rt::c_void) {
    wasm_memory_set_host_info(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_memory_set_host_info(r: Ptr<wasm_memory_t>, info: Ptr<rt::c_void>) {
    // Memory Instances

    r.set_host_info(info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_memory_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_memory_set_host_info_with_finalizer_c(
    p0: *mut wasm_memory_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_memory_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_memory_set_host_info_with_finalizer(
    r: Ptr<wasm_memory_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Memory Instances

    r.set_host_info(info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_memory_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_ref_as_memory")]
pub unsafe extern "C" fn wasm_ref_as_memory_c(p0: *mut wasm_ref_t) -> *mut wasm_memory_t {
    wasm_ref_as_memory(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_memory(r: Ptr<wasm_ref_t>) -> Ptr<wasm_memory_t> {
    // Memory Instances

    hide_memory_mut(reveal_ref_mut(r).cast())
}

#[unsafe(export_name = "wasm_ref_as_memory_const")]
pub unsafe extern "C" fn wasm_ref_as_memory_const_c(p0: *const wasm_ref_t) -> *const wasm_memory_t {
    wasm_ref_as_memory_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_memory_const(r: Ptr<wasm_ref_t>) -> Ptr<wasm_memory_t> {
    // Memory Instances

    hide_memory(reveal_ref(r).cast())
}

rt::derives!(wasm_memory_t as Memory);

#[unsafe(export_name = "wasm_memory_new")]
pub unsafe extern "C" fn wasm_memory_new_c(p0: *mut wasm_store_t, p1: *const wasm_memorytype_t) -> *mut wasm_memory_t {
    wasm_memory_new(Ptr::new(p0), Ptr::new(p1)).raw()
}

pub unsafe fn wasm_memory_new(store: Ptr<wasm_store_t>, type_: Ptr<wasm_memorytype_t>) -> Ptr<wasm_memory_t> {
    release_memory(Ptr::to(&mut rt::scoped(Memory::make(store.cast(), type_.cast())).0))
}

#[unsafe(export_name = "wasm_memory_type")]
pub unsafe extern "C" fn wasm_memory_type_c(p0: *const wasm_memory_t) -> *mut wasm_memorytype_t {
    wasm_memory_type(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_memory_type(memory: Ptr<wasm_memory_t>) -> Ptr<wasm_memorytype_t> {
    release_memorytype(Ptr::to(&mut rt::scoped(memory.type_()).0))
}

#[unsafe(export_name = "wasm_memory_data")]
pub unsafe extern "C" fn wasm_memory_data_c(p0: *mut wasm_memory_t) -> *mut i8 { wasm_memory_data(Ptr::new(p0)).raw() }

pub unsafe fn wasm_memory_data(memory: Ptr<wasm_memory_t>) -> Ptr<i8> { memory.data() }

#[unsafe(export_name = "wasm_memory_data_size")]
pub unsafe extern "C" fn wasm_memory_data_size_c(p0: *const wasm_memory_t) -> usize {
    wasm_memory_data_size(Ptr::new(p0))
}

pub unsafe fn wasm_memory_data_size(memory: Ptr<wasm_memory_t>) -> usize { memory.data_size() }

#[unsafe(export_name = "wasm_memory_size")]
pub unsafe extern "C" fn wasm_memory_size_c(p0: *const wasm_memory_t) -> u32 { wasm_memory_size(Ptr::new(p0)) }

pub unsafe fn wasm_memory_size(memory: Ptr<wasm_memory_t>) -> u32 { memory.size() }

#[unsafe(export_name = "wasm_memory_grow")]
pub unsafe extern "C" fn wasm_memory_grow_c(p0: *mut wasm_memory_t, p1: u32) -> bool {
    wasm_memory_grow(Ptr::new(p0), p1)
}

pub unsafe fn wasm_memory_grow(memory: Ptr<wasm_memory_t>, delta: u32) -> bool { memory.grow(delta) }

// Externals

#[inline]
pub unsafe fn adopt_extern(x: Ptr<wasm_extern_t>) -> unique_ptr<Extern, destroyer> {
    // Externals

    unique_ptr::<Extern, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_own(x)).0))
}

#[inline]
pub unsafe fn hide_extern_mut(x: Ptr<Extern>) -> Ptr<wasm_extern_t> {
    // Externals

    x.cast()
}

#[inline]
pub unsafe fn hide_extern(x: Ptr<Extern>) -> Ptr<wasm_extern_t> {
    // Externals

    x.cast()
}

#[inline]
pub unsafe fn release_extern(x: Ptr<unique_ptr<Extern, destroyer>>) -> Ptr<wasm_extern_t> {
    // Externals

    hide_extern_mut(x.release())
}

#[inline]
pub unsafe fn reveal_extern_mut(x: Ptr<wasm_extern_t>) -> Ptr<Extern> {
    // Externals

    x.cast()
}

#[inline]
pub unsafe fn reveal_extern(x: Ptr<wasm_extern_t>) -> Ptr<Extern> {
    // Externals

    x.cast()
}

#[unsafe(export_name = "wasm_extern_as_ref")]
pub unsafe extern "C" fn wasm_extern_as_ref_c(p0: *mut wasm_extern_t) -> *mut wasm_ref_t {
    wasm_extern_as_ref(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_extern_as_ref(r: Ptr<wasm_extern_t>) -> Ptr<wasm_ref_t> {
    // Externals

    hide_ref_mut(reveal_extern_mut(r).cast())
}

#[unsafe(export_name = "wasm_extern_as_ref_const")]
pub unsafe extern "C" fn wasm_extern_as_ref_const_c(p0: *const wasm_extern_t) -> *const wasm_ref_t {
    wasm_extern_as_ref_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_extern_as_ref_const(r: Ptr<wasm_extern_t>) -> Ptr<wasm_ref_t> {
    // Externals

    hide_ref(reveal_extern(r).cast())
}

#[unsafe(export_name = "wasm_extern_copy")]
pub unsafe extern "C" fn wasm_extern_copy_c(p0: *const wasm_extern_t) -> *mut wasm_extern_t {
    wasm_extern_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_extern_copy(t: Ptr<wasm_extern_t>) -> Ptr<wasm_extern_t> {
    // Externals

    release_extern(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_extern_delete")]
pub unsafe extern "C" fn wasm_extern_delete_c(p0: *mut wasm_extern_t) { wasm_extern_delete(Ptr::new(p0)) }

pub unsafe fn wasm_extern_delete(x: Ptr<wasm_extern_t>) {
    // Externals

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[unsafe(export_name = "wasm_extern_get_host_info")]
pub unsafe extern "C" fn wasm_extern_get_host_info_c(p0: *const wasm_extern_t) -> *mut rt::c_void {
    wasm_extern_get_host_info(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_extern_get_host_info(r: Ptr<wasm_extern_t>) -> Ptr<rt::c_void> {
    // Externals

    r.get_host_info()
}

#[unsafe(export_name = "wasm_extern_same")]
pub unsafe extern "C" fn wasm_extern_same_c(p0: *const wasm_extern_t, p1: *const wasm_extern_t) -> bool {
    wasm_extern_same(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_extern_same(t1: Ptr<wasm_extern_t>, t2: Ptr<wasm_extern_t>) -> bool {
    // Externals

    t1.same(t2.cast())
}

#[unsafe(export_name = "wasm_extern_set_host_info")]
pub unsafe extern "C" fn wasm_extern_set_host_info_c(p0: *mut wasm_extern_t, p1: *mut rt::c_void) {
    wasm_extern_set_host_info(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_extern_set_host_info(r: Ptr<wasm_extern_t>, info: Ptr<rt::c_void>) {
    // Externals

    r.set_host_info(info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_extern_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_extern_set_host_info_with_finalizer_c(
    p0: *mut wasm_extern_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_extern_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_extern_set_host_info_with_finalizer(
    r: Ptr<wasm_extern_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Externals

    r.set_host_info(info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_extern_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_ref_as_extern")]
pub unsafe extern "C" fn wasm_ref_as_extern_c(p0: *mut wasm_ref_t) -> *mut wasm_extern_t {
    wasm_ref_as_extern(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_extern(r: Ptr<wasm_ref_t>) -> Ptr<wasm_extern_t> {
    // Externals

    hide_extern_mut(reveal_ref_mut(r).cast())
}

#[unsafe(export_name = "wasm_ref_as_extern_const")]
pub unsafe extern "C" fn wasm_ref_as_extern_const_c(p0: *const wasm_ref_t) -> *const wasm_extern_t {
    wasm_ref_as_extern_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_extern_const(r: Ptr<wasm_ref_t>) -> Ptr<wasm_extern_t> {
    // Externals

    hide_extern(reveal_ref(r).cast())
}

rt::derives!(wasm_extern_t as Extern);

#[inline]
pub unsafe fn adopt_extern_vec(ret: Ptr<vec<unique_ptr<Extern, destroyer>>>, v: Ptr<wasm_extern_vec_t>) {
    vec::adopt(ret, v.size, reveal_extern_vec(v.data));
}

#[inline]
pub unsafe fn hide_extern_vec(v: Ptr<unique_ptr<Extern, destroyer>>) -> Ptr<Ptr<wasm_extern_t>> { v.cast() }

#[inline]
pub unsafe fn release_extern_vec(v: Ptr<vec<unique_ptr<Extern, destroyer>>>) -> wasm_extern_vec_t {
    let v2 = wasm_extern_vec_t { size: v.size(), data: hide_extern_vec(v.release()) };
    v2
}

#[inline]
pub unsafe fn reveal_extern_vec(v: Ptr<Ptr<wasm_extern_t>>) -> Ptr<unique_ptr<Extern, destroyer>> { v.cast() }

#[unsafe(export_name = "wasm_extern_vec_copy")]
pub unsafe extern "C" fn wasm_extern_vec_copy_c(p0: *mut wasm_extern_vec_t, p1: *const wasm_extern_vec_t) {
    wasm_extern_vec_copy(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_extern_vec_copy(out: Ptr<wasm_extern_vec_t>, v: Ptr<wasm_extern_vec_t>) {
    rt::object!(mut v2 = vec::<unique_ptr<Extern, destroyer>>::make_uninitialized(v.size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<Extern, destroyer>, t = adopt_extern(wasm_extern_copy(*v.data.add(i))));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_extern_vec(v2.p());
}

#[unsafe(export_name = "wasm_extern_vec_delete")]
pub unsafe extern "C" fn wasm_extern_vec_delete_c(p0: *mut wasm_extern_vec_t) { wasm_extern_vec_delete(Ptr::new(p0)) }

pub unsafe fn wasm_extern_vec_delete(v: Ptr<wasm_extern_vec_t>) {
    rt::object!(vec<unique_ptr<Extern, destroyer>>, t = adopt_extern_vec(v));
}

#[unsafe(export_name = "wasm_extern_vec_new")]
pub unsafe extern "C" fn wasm_extern_vec_new_c(p0: *mut wasm_extern_vec_t, p1: usize, p2: *const Ptr<wasm_extern_t>) {
    wasm_extern_vec_new(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe fn wasm_extern_vec_new(out: Ptr<wasm_extern_vec_t>, size: usize, data: Ptr<Ptr<wasm_extern_t>>) {
    rt::object!(mut v2 = vec::<unique_ptr<Extern, destroyer>>::make_uninitialized(size));
    let mut i: usize = 0;
    while i < v2.size() {
        {
            rt::scoped!(unique_ptr<Extern, destroyer>, t = adopt_extern(*data.add(i)));
            v2.index_mut(i).assign_move::<(), (), ()>(t.p());
        }
        i += 1;
    }
    *out.m() = release_extern_vec(v2.p());
}

#[unsafe(export_name = "wasm_extern_vec_new_empty")]
pub unsafe extern "C" fn wasm_extern_vec_new_empty_c(p0: *mut wasm_extern_vec_t) {
    wasm_extern_vec_new_empty(Ptr::new(p0))
}

pub unsafe fn wasm_extern_vec_new_empty(out: Ptr<wasm_extern_vec_t>) { wasm_extern_vec_new_uninitialized(out, 0); }

#[unsafe(export_name = "wasm_extern_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_extern_vec_new_uninitialized_c(p0: *mut wasm_extern_vec_t, p1: usize) {
    wasm_extern_vec_new_uninitialized(Ptr::new(p0), p1)
}

pub unsafe fn wasm_extern_vec_new_uninitialized(out: Ptr<wasm_extern_vec_t>, size: usize) {
    rt::object!(t = vec::<unique_ptr<Extern, destroyer>>::make_uninitialized(size));
    *out.m() = release_extern_vec(t);
}

#[unsafe(export_name = "wasm_extern_kind")]
pub unsafe extern "C" fn wasm_extern_kind_c(p0: *const wasm_extern_t) -> u8 { wasm_extern_kind(Ptr::new(p0)) }

pub unsafe fn wasm_extern_kind(external: Ptr<wasm_extern_t>) -> u8 { hide_externkind(external.kind()) }

#[unsafe(export_name = "wasm_extern_type")]
pub unsafe extern "C" fn wasm_extern_type_c(p0: *const wasm_extern_t) -> *mut wasm_externtype_t {
    wasm_extern_type(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_extern_type(external: Ptr<wasm_extern_t>) -> Ptr<wasm_externtype_t> {
    release_externtype(Ptr::to(&mut rt::scoped(external.type_()).0))
}

#[unsafe(export_name = "wasm_func_as_extern")]
pub unsafe extern "C" fn wasm_func_as_extern_c(p0: *mut wasm_func_t) -> *mut wasm_extern_t {
    wasm_func_as_extern(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_func_as_extern(func: Ptr<wasm_func_t>) -> Ptr<wasm_extern_t> {
    hide_extern_mut(reveal_func_mut(func).cast())
}

#[unsafe(export_name = "wasm_global_as_extern")]
pub unsafe extern "C" fn wasm_global_as_extern_c(p0: *mut wasm_global_t) -> *mut wasm_extern_t {
    wasm_global_as_extern(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_global_as_extern(global: Ptr<wasm_global_t>) -> Ptr<wasm_extern_t> {
    hide_extern_mut(reveal_global_mut(global).cast())
}

#[unsafe(export_name = "wasm_table_as_extern")]
pub unsafe extern "C" fn wasm_table_as_extern_c(p0: *mut wasm_table_t) -> *mut wasm_extern_t {
    wasm_table_as_extern(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_table_as_extern(table: Ptr<wasm_table_t>) -> Ptr<wasm_extern_t> {
    hide_extern_mut(reveal_table_mut(table).cast())
}

#[unsafe(export_name = "wasm_memory_as_extern")]
pub unsafe extern "C" fn wasm_memory_as_extern_c(p0: *mut wasm_memory_t) -> *mut wasm_extern_t {
    wasm_memory_as_extern(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_memory_as_extern(memory: Ptr<wasm_memory_t>) -> Ptr<wasm_extern_t> {
    hide_extern_mut(reveal_memory_mut(memory).cast())
}

#[unsafe(export_name = "wasm_func_as_extern_const")]
pub unsafe extern "C" fn wasm_func_as_extern_const_c(p0: *const wasm_func_t) -> *const wasm_extern_t {
    wasm_func_as_extern_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_func_as_extern_const(func: Ptr<wasm_func_t>) -> Ptr<wasm_extern_t> {
    hide_extern(reveal_func(func).cast())
}

#[unsafe(export_name = "wasm_global_as_extern_const")]
pub unsafe extern "C" fn wasm_global_as_extern_const_c(p0: *const wasm_global_t) -> *const wasm_extern_t {
    wasm_global_as_extern_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_global_as_extern_const(global: Ptr<wasm_global_t>) -> Ptr<wasm_extern_t> {
    hide_extern(reveal_global(global).cast())
}

#[unsafe(export_name = "wasm_table_as_extern_const")]
pub unsafe extern "C" fn wasm_table_as_extern_const_c(p0: *const wasm_table_t) -> *const wasm_extern_t {
    wasm_table_as_extern_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_table_as_extern_const(table: Ptr<wasm_table_t>) -> Ptr<wasm_extern_t> {
    hide_extern(reveal_table(table).cast())
}

#[unsafe(export_name = "wasm_memory_as_extern_const")]
pub unsafe extern "C" fn wasm_memory_as_extern_const_c(p0: *const wasm_memory_t) -> *const wasm_extern_t {
    wasm_memory_as_extern_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_memory_as_extern_const(memory: Ptr<wasm_memory_t>) -> Ptr<wasm_extern_t> {
    hide_extern(reveal_memory(memory).cast())
}

#[unsafe(export_name = "wasm_extern_as_func")]
pub unsafe extern "C" fn wasm_extern_as_func_c(p0: *mut wasm_extern_t) -> *mut wasm_func_t {
    wasm_extern_as_func(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_extern_as_func(external: Ptr<wasm_extern_t>) -> Ptr<wasm_func_t> {
    hide_func_mut(external.func_mut())
}

#[unsafe(export_name = "wasm_extern_as_global")]
pub unsafe extern "C" fn wasm_extern_as_global_c(p0: *mut wasm_extern_t) -> *mut wasm_global_t {
    wasm_extern_as_global(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_extern_as_global(external: Ptr<wasm_extern_t>) -> Ptr<wasm_global_t> {
    hide_global_mut(external.global_mut())
}

#[unsafe(export_name = "wasm_extern_as_table")]
pub unsafe extern "C" fn wasm_extern_as_table_c(p0: *mut wasm_extern_t) -> *mut wasm_table_t {
    wasm_extern_as_table(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_extern_as_table(external: Ptr<wasm_extern_t>) -> Ptr<wasm_table_t> {
    hide_table_mut(external.table_mut())
}

#[unsafe(export_name = "wasm_extern_as_memory")]
pub unsafe extern "C" fn wasm_extern_as_memory_c(p0: *mut wasm_extern_t) -> *mut wasm_memory_t {
    wasm_extern_as_memory(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_extern_as_memory(external: Ptr<wasm_extern_t>) -> Ptr<wasm_memory_t> {
    hide_memory_mut(external.memory_mut())
}

#[unsafe(export_name = "wasm_extern_as_func_const")]
pub unsafe extern "C" fn wasm_extern_as_func_const_c(p0: *const wasm_extern_t) -> *const wasm_func_t {
    wasm_extern_as_func_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_extern_as_func_const(external: Ptr<wasm_extern_t>) -> Ptr<wasm_func_t> { hide_func(external.func()) }

#[unsafe(export_name = "wasm_extern_as_global_const")]
pub unsafe extern "C" fn wasm_extern_as_global_const_c(p0: *const wasm_extern_t) -> *const wasm_global_t {
    wasm_extern_as_global_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_extern_as_global_const(external: Ptr<wasm_extern_t>) -> Ptr<wasm_global_t> {
    hide_global(external.global())
}

#[unsafe(export_name = "wasm_extern_as_table_const")]
pub unsafe extern "C" fn wasm_extern_as_table_const_c(p0: *const wasm_extern_t) -> *const wasm_table_t {
    wasm_extern_as_table_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_extern_as_table_const(external: Ptr<wasm_extern_t>) -> Ptr<wasm_table_t> {
    hide_table(external.table())
}

#[unsafe(export_name = "wasm_extern_as_memory_const")]
pub unsafe extern "C" fn wasm_extern_as_memory_const_c(p0: *const wasm_extern_t) -> *const wasm_memory_t {
    wasm_extern_as_memory_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_extern_as_memory_const(external: Ptr<wasm_extern_t>) -> Ptr<wasm_memory_t> {
    hide_memory(external.memory())
}

// Module Instances

#[inline]
pub unsafe fn hide_instance(x: Ptr<Instance>) -> Ptr<wasm_instance_t> {
    // Module Instances

    x.cast()
}

#[inline]
pub unsafe fn hide_instance_mut(x: Ptr<Instance>) -> Ptr<wasm_instance_t> {
    // Module Instances

    x.cast()
}

#[inline]
pub unsafe fn release_instance(x: Ptr<unique_ptr<Instance, destroyer>>) -> Ptr<wasm_instance_t> {
    // Module Instances

    hide_instance_mut(x.release())
}

#[inline]
pub unsafe fn reveal_instance(x: Ptr<wasm_instance_t>) -> Ptr<Instance> {
    // Module Instances

    x.cast()
}

#[inline]
pub unsafe fn reveal_instance_mut(x: Ptr<wasm_instance_t>) -> Ptr<Instance> {
    // Module Instances

    x.cast()
}

#[unsafe(export_name = "wasm_instance_as_ref")]
pub unsafe extern "C" fn wasm_instance_as_ref_c(p0: *mut wasm_instance_t) -> *mut wasm_ref_t {
    wasm_instance_as_ref(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_instance_as_ref(r: Ptr<wasm_instance_t>) -> Ptr<wasm_ref_t> {
    // Module Instances

    hide_ref_mut(reveal_instance_mut(r).cast())
}

#[unsafe(export_name = "wasm_instance_as_ref_const")]
pub unsafe extern "C" fn wasm_instance_as_ref_const_c(p0: *const wasm_instance_t) -> *const wasm_ref_t {
    wasm_instance_as_ref_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_instance_as_ref_const(r: Ptr<wasm_instance_t>) -> Ptr<wasm_ref_t> {
    // Module Instances

    hide_ref(reveal_instance(r).cast())
}

#[unsafe(export_name = "wasm_instance_copy")]
pub unsafe extern "C" fn wasm_instance_copy_c(p0: *const wasm_instance_t) -> *mut wasm_instance_t {
    wasm_instance_copy(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_instance_copy(t: Ptr<wasm_instance_t>) -> Ptr<wasm_instance_t> {
    // Module Instances

    release_instance(Ptr::to(&mut rt::scoped(t.copy()).0))
}

#[unsafe(export_name = "wasm_instance_delete")]
pub unsafe extern "C" fn wasm_instance_delete_c(p0: *mut wasm_instance_t) { wasm_instance_delete(Ptr::new(p0)) }

pub unsafe fn wasm_instance_delete(x: Ptr<wasm_instance_t>) {
    // Module Instances

    if !x.is_null() {
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

#[unsafe(export_name = "wasm_instance_get_host_info")]
pub unsafe extern "C" fn wasm_instance_get_host_info_c(p0: *const wasm_instance_t) -> *mut rt::c_void {
    wasm_instance_get_host_info(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_instance_get_host_info(r: Ptr<wasm_instance_t>) -> Ptr<rt::c_void> {
    // Module Instances

    r.get_host_info()
}

#[unsafe(export_name = "wasm_instance_same")]
pub unsafe extern "C" fn wasm_instance_same_c(p0: *const wasm_instance_t, p1: *const wasm_instance_t) -> bool {
    wasm_instance_same(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_instance_same(t1: Ptr<wasm_instance_t>, t2: Ptr<wasm_instance_t>) -> bool {
    // Module Instances

    t1.same(t2.cast())
}

#[unsafe(export_name = "wasm_instance_set_host_info")]
pub unsafe extern "C" fn wasm_instance_set_host_info_c(p0: *mut wasm_instance_t, p1: *mut rt::c_void) {
    wasm_instance_set_host_info(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_instance_set_host_info(r: Ptr<wasm_instance_t>, info: Ptr<rt::c_void>) {
    // Module Instances

    r.set_host_info(info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_instance_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_instance_set_host_info_with_finalizer_c(
    p0: *mut wasm_instance_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_instance_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_instance_set_host_info_with_finalizer(
    r: Ptr<wasm_instance_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Module Instances

    r.set_host_info(info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_instance_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_ref_as_instance")]
pub unsafe extern "C" fn wasm_ref_as_instance_c(p0: *mut wasm_ref_t) -> *mut wasm_instance_t {
    wasm_ref_as_instance(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_instance(r: Ptr<wasm_ref_t>) -> Ptr<wasm_instance_t> {
    // Module Instances

    hide_instance_mut(reveal_ref_mut(r).cast())
}

#[unsafe(export_name = "wasm_ref_as_instance_const")]
pub unsafe extern "C" fn wasm_ref_as_instance_const_c(p0: *const wasm_ref_t) -> *const wasm_instance_t {
    wasm_ref_as_instance_const(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_ref_as_instance_const(r: Ptr<wasm_ref_t>) -> Ptr<wasm_instance_t> {
    // Module Instances

    hide_instance(reveal_ref(r).cast())
}

rt::derives!(wasm_instance_t as Instance);

#[unsafe(export_name = "wasm_instance_new")]
pub unsafe extern "C" fn wasm_instance_new_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_module_t,
    p2: *const wasm_extern_vec_t,
    p3: *mut Ptr<wasm_trap_t>,
) -> *mut wasm_instance_t {
    wasm_instance_new(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)).raw()
}

pub unsafe fn wasm_instance_new(
    store: Ptr<wasm_store_t>,
    module: Ptr<wasm_module_t>,
    imports: Ptr<wasm_extern_vec_t>,
    trap: Ptr<Ptr<wasm_trap_t>>,
) -> Ptr<wasm_instance_t> {
    rt::scoped!(unique_ptr<Trap, destroyer>, error = unique_ptr::<Trap, destroyer>::new());
    let mut size: usize = 0;
    if !imports.data.is_null() && imports.size > 0 {
        size = imports.size;
    }
    rt::object!(mut v8_imports = vec::<Ptr<Extern>>::make_uninitialized(size));
    let mut i: usize = 0;
    while i < v8_imports.size() {
        *v8_imports.index_mut_extern(i).m() = reveal_extern_mut(*imports.data.add(i));
        i += 1;
    }
    let instance = release_instance(Ptr::to(
        &mut rt::scoped(Instance::make(store.cast(), module.cast(), v8_imports.p(), error.p())).0,
    ));
    if !trap.is_null() {
        *trap.m() = hide_trap_mut(error.release());
    }
    instance
}

#[unsafe(export_name = "wasm_instance_exports")]
pub unsafe extern "C" fn wasm_instance_exports_c(p0: *const wasm_instance_t, p1: *mut wasm_extern_vec_t) {
    wasm_instance_exports(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn wasm_instance_exports(instance: Ptr<wasm_instance_t>, out: Ptr<wasm_extern_vec_t>) {
    rt::object!(vec<unique_ptr<Extern, destroyer>>, t = instance.exports());
    *out.m() = release_extern_vec(t);
}

#[unsafe(export_name = "wasm_frame_instance")]
pub unsafe extern "C" fn wasm_frame_instance_c(p0: *const wasm_frame_t) -> *mut wasm_instance_t {
    wasm_frame_instance(Ptr::new(p0)).raw()
}

pub unsafe fn wasm_frame_instance(frame: Ptr<wasm_frame_t>) -> Ptr<wasm_instance_t> {
    hide_instance_mut(reveal_frame(frame).instance())
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/c_api.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
