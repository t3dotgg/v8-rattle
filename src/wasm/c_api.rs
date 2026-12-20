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
use crate::include::{v8_local_handle, v8_maybe};
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_debug::StackTrace;
use crate::include::v8_initialization::V8;
use crate::include::v8_internal::{ManagedTypeId, NULL_ADDRESS};
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::Eternal;
use crate::include::v8_platform::{Platform, TracingController};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::memory::{NewWith3T, UniquePtrArray_2, allocator, default_delete, make_shared_0, shared_ptr, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::ostream::print_str;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, unimplemented, unreachable};
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use crate::src::base::numerics::safe_conversions::checked_cast_i32_usize;
use crate::src::base::strong_alias::{SafeHeapObjectSize, SharedFlag};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_with_size};
use crate::src::base::vector::{ConstVector, Vector, vector_of_with_size};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::signature::{FunctionSig, Signature};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationType, MAX_UINT32, MAX_UINT32_STATIC, NewJSObjectType, StoreOrigin};
use crate::src::common::ptr_compr::PtrComprCageAccessScope;
use crate::src::compiler::wasm_compiler::compile_c_wasm_entry;
use crate::src::copies::include::v8_maybe::nothing_should_throw;
use crate::src::execution::isolate;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::StackLimitCheck;
use crate::src::execution::messages::{MessageHandler, MessageLocation};
use crate::src::execution::stack_guard::{InterruptLevel, StackGuard};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::libplatform::default_platform::{new_default_platform, new_single_threaded_default_platform};
use crate::src::objects::{contexts, name};
use crate::src::objects::backing_store::{BackingStore, GrowMode};
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{CastTraitsImpl, cast, is, sbx_cast_union, trusted_cast, try_cast_tagged_union};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::hash_table::{EphemeronHashTable, EphemeronHashTableShape, ObjectHashTableBase};
use crate::src::objects::heap_object::{
    is_js_receiver, is_wasm_func_ref, is_wasm_global_object_heap_object, is_wasm_memory_object_heap_object,
    is_wasm_table_object_heap_object,
};
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakMap};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{
    CastTraitsWasmCapiFunctionData, CastTraitsWasmExportedFunctionData, CastTraitsWasmImportData, Object,
    WriteBarrierMode,
};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{
    is_null_object, is_termination_exception_object, is_the_hole_object, is_wasm_null,
};
use crate::src::objects::property_details::NONE;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{JSAny, Union};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::print_f;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::compilation_environment::CompilationState;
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
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine, max_table_init_entries};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::SPEC_MAX_MEMORY32_PAGES;
use crate::src::wasm::wasm_module::{
    AddressType, WasmExport, WasmFunction, WasmGlobal, WasmImport, WasmMemory, WasmModule, WasmTable, WireBytesRef,
    get_wasm_function_offset,
};
use crate::src::wasm::wasm_objects::{
    WasmCapiFunction, WasmCapiFunctionData, WasmDispatchTable, WasmDispatchTableForImports, WasmExportedFunction,
    WasmExportedFunctionData, WasmExternalFunction, WasmFuncRef, WasmFunctionData, WasmGlobalObject, WasmImportData,
    WasmInstanceObject, WasmInternalFunction, WasmMemoryObject, WasmModuleObject, WasmNull, WasmTableObject,
    WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_serialization::{WasmSerializer, deserialize_native_module};
use crate::third_party::wasm_api::wasm::{
    Config, Destroy, Engine, ExportType, Extern, ExternKind, ExternType, Foreign, Frame, Func, FuncType, Global,
    GlobalType, ImportType, Instance, Limits, Memory, MemoryType, Module, Mutability, Name, Ref, Shared, Store, Table,
    TableType, Trap, Val, ValKind, ValType, WasmValTUnion, destroyer, is_ref, make_own, vec, wasm_byte_vec_t,
    wasm_exporttype_vec_t, wasm_extern_vec_t, wasm_externtype_vec_t, wasm_frame_vec_t, wasm_functype_vec_t,
    wasm_globaltype_vec_t, wasm_importtype_vec_t, wasm_limits_t, wasm_memorytype_vec_t, wasm_tabletype_vec_t,
    wasm_val_t, wasm_val_vec_t, wasm_valtype_vec_t,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::make_shared_0_2;
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::New;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreImpl {
    pub create_params: CreateParams,
    pub isolate: *mut Isolate,
    pub context: Eternal<Context>,
    pub host_info_map: Handle<JSWeakMap>,
}

impl StoreImpl {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut isolate::Isolate { (*this).isolate as *mut isolate::Isolate }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Local<Context> {
        Eternal::<Context>::get(&raw const (*this).context, (*this).isolate)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CreateParams::construct(&raw mut (*this).create_params);
        (*this).isolate = std::ptr::null_mut::<Isolate>();
        (*this).context = Eternal::<Context>::new();
        (*this).host_info_map = Handle::<JSWeakMap>::new();
    }
}

pub unsafe fn read_leb_u64(pos: *mut *const i8) -> usize {
    let mut n: usize = 0;
    let mut shift: usize = 0;
    let mut b: i8 = 0;
    loop {
        b = **pos;
        *pos = (*pos).add(1);
        n = n.wrapping_add(((b & 0x7f) as i32).wrapping_shl(shift as u32) as usize);
        shift = shift.wrapping_add(7);
        if (b as i32 & 0x80) == 0 {
            break;
        }
    }
    n
}

pub unsafe fn v8_value_type_to_wasm_canonical_value_type(v8_valtype: CanonicalValueType) -> ValKind {
    match v8_valtype.base.kind() {
        ValueKind::I32 => ValKind::I32,
        ValueKind::I64 => ValKind::I64,
        ValueKind::F32 => ValKind::F32,
        ValueKind::F64 => ValKind::F64,
        ValueKind::Ref | ValueKind::RefNull => match v8_valtype.base.generic_kind() {
            generic_kind::FUNC => ValKind::FUNCREF,
            generic_kind::EXTERN => ValKind::EXTERNREF,
            _ => unreachable!(),
        },
        _ => unreachable!(),
    }
}

pub unsafe fn v8_value_type_to_wasm_value_type(v8_valtype: ValueType) -> ValKind {
    match v8_valtype.base.kind() {
        ValueKind::I32 => ValKind::I32,
        ValueKind::I64 => ValKind::I64,
        ValueKind::F32 => ValKind::F32,
        ValueKind::F64 => ValKind::F64,
        ValueKind::Ref | ValueKind::RefNull => match v8_valtype.base.generic_kind() {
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
        ValKind::FUNCREF => WASM_FUNC_REF.base.to_value_type(),
        ValKind::EXTERNREF => WASM_EXTERN_REF.base.to_value_type(),
    }
}

pub unsafe fn get_name_from_wire_bytes(ret: *mut Name, ref_: WireBytesRef, wire_bytes: ConstVector<u8>) {
    if ref_.length() == 0 {
        Name::make(ret);
        return;
    }
    Name::make_uninitialized(ret, ref_.length() as usize);
    let _name = rt::guard(ret);
    rt::memcpy(
        Name::get_mut(ret) as *mut rt::c_void,
        wire_bytes.begin().offset(ref_.offset() as isize) as *const rt::c_void,
        ref_.length() as usize,
    );
    core::mem::forget(_name);
}

pub unsafe fn function_sig_to_func_type(sig: *const FunctionSig) -> unique_ptr<FuncType, destroyer> {
    let param_count = FunctionSig::parameter_count(sig);
    let mut params = rt::room!(vec<unique_ptr<ValType, destroyer>>);
    vec::<unique_ptr<ValType, destroyer>>::make_uninitialized(&raw mut params, param_count);
    let _params = rt::guard(&raw mut params);
    for i in 0..param_count {
        {
            rt::temp!(t, unique_ptr<ValType, destroyer>);
            *t.p() = ValType::make(v8_value_type_to_wasm_value_type(FunctionSig::get_param(sig, i)));
            let a = t.live();
            unique_ptr::<ValType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<ValType, destroyer>>::index_mut(&raw mut params, i),
                a,
            );
        }
    }
    let return_count = FunctionSig::return_count(sig);
    let mut results = rt::room!(vec<unique_ptr<ValType, destroyer>>);
    vec::<unique_ptr<ValType, destroyer>>::make_uninitialized(&raw mut results, return_count);
    let _results = rt::guard(&raw mut results);
    for i in 0..return_count {
        {
            rt::temp!(t, unique_ptr<ValType, destroyer>);
            *t.p() = ValType::make(v8_value_type_to_wasm_value_type(FunctionSig::get_return(sig, i)));
            let a = t.live();
            unique_ptr::<ValType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<ValType, destroyer>>::index_mut(&raw mut results, i),
                a,
            );
        }
    }
    FuncType::make(&raw mut params, &raw mut results)
}

pub unsafe fn get_import_export_type(
    module: *const WasmModule,
    kind: ImportExportKindCode,
    index: u32,
) -> unique_ptr<ExternType, destroyer> {
    match kind {
        EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => {
            return unique_ptr::<ExternType, destroyer>::from_unique_ptr::<FuncType>(
                &mut rt::scoped(function_sig_to_func_type(
                    (*vector::<WasmFunction, allocator<WasmFunction>>::index(
                        &raw const (*module).functions,
                        index as usize,
                    ))
                    .sig,
                ))
                .0,
            );
        }
        EXTERNAL_TABLE => {
            let table = vector::<WasmTable, allocator<WasmTable>>::index(&raw const (*module).tables, index as usize);
            rt::scoped!(unique_ptr<ValType, destroyer>, elem = ValType::make(v8_value_type_to_wasm_value_type((*table).type_)));
            let limits = Limits::new(
                (*table).initial_size,
                if (*table).has_maximum_size { checked_cast_i32_usize((*table).maximum_size) } else { -1i32 } as u32,
            );
            return unique_ptr::<ExternType, destroyer>::from_unique_ptr::<TableType>(
                &mut rt::scoped(TableType::make(&raw mut elem, limits)).0,
            );
        }
        EXTERNAL_MEMORY => {
            let memory =
                vector::<WasmMemory, allocator<WasmMemory>>::index(&raw const (*module).memories, index as usize);
            let limits = Limits::new(
                (*memory).initial_pages,
                if (*memory).has_maximum_pages { checked_cast_i32_usize((*memory).maximum_pages) } else { -1i32 }
                    as u32,
            );
            return unique_ptr::<ExternType, destroyer>::from_unique_ptr::<MemoryType>(
                &mut rt::scoped(MemoryType::make(limits)).0,
            );
        }
        EXTERNAL_GLOBAL => {
            let global =
                vector::<WasmGlobal, allocator<WasmGlobal>>::index(&raw const (*module).globals, index as usize);
            rt::scoped!(unique_ptr<ValType, destroyer>, content = ValType::make(v8_value_type_to_wasm_value_type((*global).type_)));
            let mutability: Mutability = if (*global).mutability { Mutability::VAR } else { Mutability::CONST };
            return unique_ptr::<ExternType, destroyer>::from_unique_ptr::<GlobalType>(
                &mut rt::scoped(GlobalType::make(&raw mut content, mutability)).0,
            );
        }
        EXTERNAL_TAG => {
            unreachable!();
        }
        _ => {}
    }
    unreachable!()
}

pub unsafe fn wasm_unimplemented(s: *const i8) -> ! {
    print_str(print_str(print_str(cerr.p(), c"Wasm API: ".as_ptr()), s), c" not supported yet!\n".as_ptr());
    exit(1)
}

pub unsafe fn ignore(p1: MaybeHandle<Object>) {}

pub unsafe fn impl_mut<C: Copy, T: Copy>(x: *mut C) -> *mut T { x as *mut T }

pub unsafe fn impl_<C: Copy, T: Copy>(x: *const C) -> *const T { x as *const T }

pub unsafe fn seal_mut<T: Copy, C: Copy>(x: *mut T) -> *mut C { x as *mut C }

pub unsafe fn seal<T: Copy, C: Copy>(x: *const T) -> *const C { x as *const C }

//
// Runtime Environment

// Configuration

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConfigImpl {
    pub _empty: u8,
}

impl Config {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, ConfigImpl>(this);
        if !p.is_null() {
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(Config as Destroy: destroy(this: *mut Self) = Self::destroy);

impl Config {
    pub unsafe fn make() -> unique_ptr<Self, destroyer> {
        unique_ptr::with_p(seal_mut::<ConfigImpl, Self>(
            rt::operator_new_nothrow(size_of::<ConfigImpl>()) as *mut ConfigImpl
        ))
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
        let this = Self { platform: unique_ptr::<Platform, default_delete<Platform>>::new() };
        *ENGINE_IMPL_CREATED.p() = true;
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        V8::dispose();
        V8::dispose_platform();
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
    }
}

pub static ENGINE_IMPL_CREATED: rt::Global<bool> = rt::Global::new(false);

impl Engine {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, EngineImpl>(this);
        if !p.is_null() {
            EngineImpl::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(Engine as Destroy: destroy(this: *mut Self) = Self::destroy);

#[cfg(not(feature = "libv8.so"))]
impl Engine {
    pub unsafe fn make(config: *mut unique_ptr<Config, destroyer>) -> unique_ptr<Self, destroyer> {
        let engine = rt::operator_new_nothrow(size_of::<EngineImpl>()) as *mut EngineImpl;
        if !engine.is_null() {
            *engine = EngineImpl::new();
        }
        if engine.is_null() {
            return unique_ptr::new();
        }
        unique_ptr::<Platform, default_delete<Platform>>::assign_move::<(), (), ()>(
            &raw mut (*engine).platform,
            &mut rt::scoped(if V8_FLAGS.single_threaded.to_bool() {
                new_single_threaded_default_platform(
                    IdleTaskSupport::Disabled,
                    InProcessStackDumping::Disabled,
                    unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                )
            } else {
                new_default_platform(
                    V8_FLAGS.wasm_capi_thread_pool_size.to_i32(),
                    IdleTaskSupport::Disabled,
                    InProcessStackDumping::Disabled,
                    unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                    PriorityMode::DontApply,
                )
            })
            .0,
        );
        V8::initialize_platform((*engine).platform.get());
        V8::initialize();
        if V8_FLAGS.prof.to_bool() {
            print_f(c"--prof is currently unreliable for V8's Wasm-C-API due to fast-c-calls.\n".as_ptr(), rt::va!());
        }
        make_own::<Self>(seal_mut::<EngineImpl, Self>(engine))
    }
}

/// This should be called somewhat regularly, especially on potentially hot
/// sections of pure C++ execution. To achieve that, we call it on API entry
/// points that heap-allocate but don't call into generated code.
/// For example, finalization of incremental marking is relying on it.
pub unsafe fn check_and_handle_interrupts(isolate: *mut isolate::Isolate) {
    let mut check = StackLimitCheck::new(isolate);
    if StackLimitCheck::interrupt_requested(&raw mut check, InterruptLevel::AnyEffect) {
        StackGuard::handle_interrupts(isolate::Isolate::stack_guard(isolate), InterruptLevel::AnyEffect);
    }
}

impl StoreImpl {
    // Stores

    pub unsafe fn dispose(this: *mut Self) {
        if !this.is_null() {
            Self::destroy(this);
            rt::operator_delete(this as *mut rt::c_void);
        }
    }
}

rt::forward!(StoreImpl as Destroy: destroy(this: *mut Self) = Self::dispose);

#[cfg(not(feature = "libv8.so"))]
impl StoreImpl {
    pub unsafe fn destroy(this: *mut Self) {
        {
            let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
            Context::exit(Local::<Context>::arrow(&Self::context(this)));
        }
        Isolate::dispose((*this).isolate);
        if !(*this).create_params.array_buffer_allocator.is_null() {
            ArrayBufferAllocator::delete((*this).create_params.array_buffer_allocator);
        }
        CreateParams::destroy(&raw mut (*this).create_params);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedData {
    pub info: *mut rt::c_void,
    pub finalizer: Option<unsafe fn(*mut rt::c_void)>,
}

impl ManagedData {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::WasmManagedData;

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(info: *mut rt::c_void, finalizer: Option<unsafe fn(*mut rt::c_void)>) -> Self {
        Self { info, finalizer }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).finalizer.is_some() {
            rt::known((*this).finalizer)((*this).info);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ManagedData as New<*mut rt::c_void, Option<unsafe fn(*mut rt::c_void)>>: new(info: *mut rt::c_void, finalizer: Option<unsafe fn(*mut rt::c_void)>) -> Self = Self::new);
rt::forward!(ManagedData as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl StoreImpl {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_host_info(
        this: *mut Self,
        object: DirectHandle<Object>,
        info: *mut rt::c_void,
        finalizer: Option<unsafe fn(*mut rt::c_void)>,
    ) {
        let _isolate_scope = rt::scoped(IsolateScope::new(Self::isolate(this)));
        let _scope = rt::scoped(HandleScope::new(Self::i_isolate(this)));
        // Ideally we would specify the total size kept alive by {info} here,
        // but all we get from the embedder is a {void*}, so our best estimate
        // is the size of the metadata.
        let estimated_size: usize = size_of::<ManagedData>();
        let wrapper = DirectHandle::<Object>::from_handle_managed_data(CppGCManaged::<ManagedData>::create(
            Self::i_isolate(this),
            estimated_size,
            make_shared_0_2::<
                *mut rt::c_void,
                Option<unsafe fn(*mut rt::c_void)>,
                ManagedData,
                *mut *mut rt::c_void,
                *mut Option<unsafe fn(*mut rt::c_void)>,
            >(info, finalizer),
            AllocationType::Young,
        ));
        let hash = Object::get_or_create_hash(object.deref_object(), Self::i_isolate(this)).value();
        JSWeakCollection::set(
            DirectHandle::<JSWeakCollection>::from_handle_js_weak_map((*this).host_info_map),
            object,
            wrapper,
            hash,
        );
    }

    pub unsafe fn get_host_info(
        this: *mut Self,
        key: DirectHandle<Object>,
        no_gc: *const DisallowGarbageCollection,
    ) -> *mut rt::c_void {
        let _isolate_scope = rt::scoped(IsolateScope::new(Self::isolate(this)));
        let raw = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::lookup(
            cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                (*this).host_info_map.arrow().arrow() as *const JSWeakCollection,
            ))
            .arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
            key,
        );
        if is_the_hole_object(raw) {
            return std::ptr::null_mut::<rt::c_void>();
        }
        (*CppGCManaged::<ManagedData>::raw::<{ TypeIdForManaged::<ManagedData>::VALUE as u32 }>(
            cast::<TaggedObject, Tagged<CppGCManaged<ManagedData>>, CppGCManaged<ManagedData>, Object>(raw).arrow(),
            *no_gc,
        ))
        .info
    }
}

impl Store {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, StoreImpl>(this);
        if !p.is_null() {
            StoreImpl::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(Store as Destroy: destroy(this: *mut Self) = Self::destroy);

impl Store {
    pub unsafe fn make(p1: *mut Engine) -> unique_ptr<Self, destroyer> {
        let p = rt::operator_new_nothrow(size_of::<StoreImpl>()) as *mut StoreImpl;
        if !p.is_null() {
            *p = rt::zeroed!(StoreImpl);
            StoreImpl::construct(p);
        }
        rt::scoped!(unique_ptr<StoreImpl, destroyer>, store = make_own::<StoreImpl>(p));
        if !store.to_bool() {
            return unique_ptr::new();
        }
        // Create isolate.
        (*store.arrow()).create_params.array_buffer_allocator = ArrayBufferAllocator::new_default_allocator();
        let isolate = Isolate::make(&raw const (*store.arrow()).create_params);
        if isolate.is_null() {
            return unique_ptr::new();
        }
        (*store.arrow()).isolate = isolate;
        Isolate::set_data(isolate, 0, store.get() as *mut rt::c_void);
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
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            if context.base.base.is_empty() {
                return unique_ptr::new();
            }
            Context::enter(Local::<Context>::arrow(&raw const context)); // The Exit() call is in ~StoreImpl.
            {
                rt::local!(t = Eternal::<Context>::construct(isolate, context));
                (*store.arrow()).context = *t;
            }
            // Create weak map for Refs with host info.
            let i_isolate = isolate as *mut isolate::Isolate;
            (*store.arrow()).host_info_map = GlobalHandles::create::<JSWeakMap>(
                isolate::Isolate::global_handles(i_isolate),
                Factory::new_js_weak_map(isolate::Isolate::factory(i_isolate)).deref(),
            );
        }
        // We want stack traces for traps.
        let stack_limit: i32 = 10;
        Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, stack_limit, StackTrace::OVERVIEW);
        make_own::<Self>(seal_mut::<StoreImpl, Self>(unique_ptr::<StoreImpl, destroyer>::release(&raw mut store)))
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

pub static VALTYPE_I32: rt::Global<*mut ValTypeImpl> = rt::Global::zeroed();

pub unsafe fn start_valtype_i32() {
    *VALTYPE_I32.p() =
        rt::new_at(rt::operator_new(size_of::<ValTypeImpl>()) as *mut ValTypeImpl, ValTypeImpl::new(ValKind::I32));
}

pub static VALTYPE_I64: rt::Global<*mut ValTypeImpl> = rt::Global::zeroed();

pub unsafe fn start_valtype_i64() {
    *VALTYPE_I64.p() =
        rt::new_at(rt::operator_new(size_of::<ValTypeImpl>()) as *mut ValTypeImpl, ValTypeImpl::new(ValKind::I64));
}

pub static VALTYPE_F32: rt::Global<*mut ValTypeImpl> = rt::Global::zeroed();

pub unsafe fn start_valtype_f32() {
    *VALTYPE_F32.p() =
        rt::new_at(rt::operator_new(size_of::<ValTypeImpl>()) as *mut ValTypeImpl, ValTypeImpl::new(ValKind::F32));
}

pub static VALTYPE_F64: rt::Global<*mut ValTypeImpl> = rt::Global::zeroed();

pub unsafe fn start_valtype_f64() {
    *VALTYPE_F64.p() =
        rt::new_at(rt::operator_new(size_of::<ValTypeImpl>()) as *mut ValTypeImpl, ValTypeImpl::new(ValKind::F64));
}

pub static VALTYPE_EXTERNREF: rt::Global<*mut ValTypeImpl> = rt::Global::zeroed();

pub unsafe fn start_valtype_externref() {
    *VALTYPE_EXTERNREF.p() = rt::new_at(
        rt::operator_new(size_of::<ValTypeImpl>()) as *mut ValTypeImpl,
        ValTypeImpl::new(ValKind::EXTERNREF),
    );
}

pub static VALTYPE_FUNCREF: rt::Global<*mut ValTypeImpl> = rt::Global::zeroed();

pub unsafe fn start_valtype_funcref() {
    *VALTYPE_FUNCREF.p() =
        rt::new_at(rt::operator_new(size_of::<ValTypeImpl>()) as *mut ValTypeImpl, ValTypeImpl::new(ValKind::FUNCREF));
}

impl ValType {
    pub unsafe fn destroy(this: *mut Self) {}
}

rt::forward!(ValType as Destroy: destroy(this: *mut Self) = Self::destroy);

impl ValType {
    pub unsafe fn make(k: ValKind) -> unique_ptr<Self, destroyer> {
        let valtype: *mut ValTypeImpl = match k {
            ValKind::I32 => *VALTYPE_I32.p(),
            ValKind::I64 => *VALTYPE_I64.p(),
            ValKind::F32 => *VALTYPE_F32.p(),
            ValKind::F64 => *VALTYPE_F64.p(),
            ValKind::EXTERNREF => *VALTYPE_EXTERNREF.p(),
            ValKind::FUNCREF => *VALTYPE_FUNCREF.p(),
        };
        unique_ptr::with_p(seal_mut::<ValTypeImpl, Self>(valtype))
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> { Self::make(Self::kind(this)) }

    pub unsafe fn kind(this: *const Self) -> ValKind { (*impl_::<Self, ValTypeImpl>(this)).kind }
}

// Extern Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternTypeImpl {
    pub vptr: *const rt::Table,
    pub kind: ExternKind,
}

impl ExternTypeImpl {
    #[inline]
    pub unsafe fn new(kind: ExternKind) -> Self { Self { vptr: rt::table!(EXTERN_TYPE_IMPL_VTABLE), kind } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ExternTypeImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternTypeImplVtable {
    pub destroy: unsafe fn(*mut ExternTypeImpl),
    pub delete: unsafe fn(*mut ExternTypeImpl),
}

pub static EXTERN_TYPE_IMPL_VTABLE: rt::Const<(rt::VTable<ExternTypeImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExternTypeImplVtable {
        destroy: ExternTypeImpl::destroy,
        delete: |p0| unsafe {
            ExternTypeImpl::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ExternType {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, ExternTypeImpl>(this);
        if !p.is_null() {
            ExternTypeImpl::delete(p);
        }
    }
}

rt::forward!(ExternType as Destroy: destroy(this: *mut Self) = Self::destroy);

impl ExternType {
    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        match Self::kind(this) {
            ExternKind::FUNC => unique_ptr::<Self, destroyer>::from_unique_ptr::<FuncType>(
                &mut rt::scoped(FuncType::copy(Self::func(this))).0,
            ),
            ExternKind::GLOBAL => unique_ptr::<Self, destroyer>::from_unique_ptr::<GlobalType>(
                &mut rt::scoped(GlobalType::copy(Self::global(this))).0,
            ),
            ExternKind::TABLE => unique_ptr::<Self, destroyer>::from_unique_ptr::<TableType>(
                &mut rt::scoped(TableType::copy(Self::table(this))).0,
            ),
            ExternKind::MEMORY => unique_ptr::<Self, destroyer>::from_unique_ptr::<MemoryType>(
                &mut rt::scoped(MemoryType::copy(Self::memory(this))).0,
            ),
        }
    }

    pub unsafe fn kind(this: *const Self) -> ExternKind { (*impl_::<Self, ExternTypeImpl>(this)).kind }
}

// Function Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncTypeImpl {
    pub base: ExternTypeImpl,
    pub params: vec<unique_ptr<ValType, destroyer>>,
    pub results: vec<unique_ptr<ValType, destroyer>>,
}

impl FuncTypeImpl {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const FuncTypeImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(FUNC_TYPE_IMPL_VTABLE);
        vec::<unique_ptr<ValType, destroyer>>::destroy(&raw mut (*this).results);
        vec::<unique_ptr<ValType, destroyer>>::destroy(&raw mut (*this).params);
        ExternTypeImpl::destroy(this as *mut ExternTypeImpl);
    }

    #[inline]
    pub unsafe fn new(
        params: *mut vec<unique_ptr<ValType, destroyer>>,
        results: *mut vec<unique_ptr<ValType, destroyer>>,
    ) -> Self {
        let mut this = Self {
            base: ExternTypeImpl::new(ExternKind::FUNC),
            params: vec::<unique_ptr<ValType, destroyer>>::new_move(params),
            results: vec::<unique_ptr<ValType, destroyer>>::new_move(results),
        };
        this.base.vptr = rt::table!(FUNC_TYPE_IMPL_VTABLE);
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
    type_info: std::ptr::null(),
    slots: FuncTypeImplVtable {
        destroy: FuncTypeImpl::destroy,
        delete: |p0| unsafe {
            FuncTypeImpl::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl FuncType {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, FuncTypeImpl>(this);
        if !p.is_null() {
            FuncTypeImpl::delete(p);
        }
    }
}

rt::forward!(FuncType as Destroy: destroy(this: *mut Self) = Self::destroy);

impl FuncType {
    pub unsafe fn make(
        params: *mut vec<unique_ptr<ValType, destroyer>>,
        results: *mut vec<unique_ptr<ValType, destroyer>>,
    ) -> unique_ptr<Self, destroyer> {
        if vec::<unique_ptr<ValType, destroyer>>::to_bool(params)
            && vec::<unique_ptr<ValType, destroyer>>::to_bool(results)
        {
            let p = rt::operator_new_nothrow(size_of::<FuncTypeImpl>()) as *mut FuncTypeImpl;
            if !p.is_null() {
                *p = FuncTypeImpl::new(params, results);
            }
            unique_ptr::<Self, destroyer>::with_p(seal_mut::<FuncTypeImpl, Self>(p))
        } else {
            unique_ptr::<Self, destroyer>::new()
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        rt::temp!(t, vec<unique_ptr<ValType, destroyer>>);
        rt::temp!(t_2, vec<unique_ptr<ValType, destroyer>>);
        vec::<unique_ptr<ValType, destroyer>>::deep_copy(t.p(), Self::params(this));
        Self::make(t.live(), {
            vec::<unique_ptr<ValType, destroyer>>::deep_copy(t_2.p(), Self::results(this));
            t_2.live()
        })
    }

    pub unsafe fn params(this: *const Self) -> *const vec<unique_ptr<ValType, destroyer>> {
        &raw const (*impl_::<Self, FuncTypeImpl>(this)).params
    }

    pub unsafe fn results(this: *const Self) -> *const vec<unique_ptr<ValType, destroyer>> {
        &raw const (*impl_::<Self, FuncTypeImpl>(this)).results
    }
}

impl ExternType {
    pub unsafe fn func_mut(this: *mut Self) -> *mut FuncType {
        if matches!(Self::kind(this), ExternKind::FUNC) {
            seal_mut::<FuncTypeImpl, FuncType>(impl_mut::<Self, ExternTypeImpl>(this) as *mut FuncTypeImpl)
        } else {
            std::ptr::null_mut::<FuncType>()
        }
    }

    pub unsafe fn func(this: *const Self) -> *const FuncType {
        if matches!(Self::kind(this), ExternKind::FUNC) {
            seal::<FuncTypeImpl, FuncType>(impl_::<Self, ExternTypeImpl>(this) as *const FuncTypeImpl)
        } else {
            std::ptr::null::<FuncType>()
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

impl GlobalTypeImpl {
    #[inline]
    pub unsafe fn new(content: *mut unique_ptr<ValType, destroyer>, mutability: Mutability) -> Self {
        let mut this = Self {
            base: ExternTypeImpl::new(ExternKind::GLOBAL),
            content: unique_ptr::<ValType, destroyer>::new_move(content),
            mutability,
        };
        this.base.vptr = rt::table!(GLOBAL_TYPE_IMPL_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const GlobalTypeImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(GLOBAL_TYPE_IMPL_VTABLE);
        unique_ptr::<ValType, destroyer>::destroy::<(), (), ()>(&raw mut (*this).content);
        ExternTypeImpl::destroy(this as *mut ExternTypeImpl);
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
    type_info: std::ptr::null(),
    slots: GlobalTypeImplVtable {
        destroy: GlobalTypeImpl::destroy,
        delete: |p0| unsafe {
            GlobalTypeImpl::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl GlobalType {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, GlobalTypeImpl>(this);
        if !p.is_null() {
            GlobalTypeImpl::delete(p);
        }
    }
}

rt::forward!(GlobalType as Destroy: destroy(this: *mut Self) = Self::destroy);

impl GlobalType {
    pub unsafe fn make(
        content: *mut unique_ptr<ValType, destroyer>,
        mutability: Mutability,
    ) -> unique_ptr<Self, destroyer> {
        if (*content).to_bool() {
            let p = rt::operator_new_nothrow(size_of::<GlobalTypeImpl>()) as *mut GlobalTypeImpl;
            if !p.is_null() {
                *p = GlobalTypeImpl::new(content, mutability);
            }
            unique_ptr::<Self, destroyer>::with_p(seal_mut::<GlobalTypeImpl, Self>(p))
        } else {
            unique_ptr::<Self, destroyer>::new()
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        Self::make(&mut rt::scoped(ValType::copy(Self::content(this))).0, Self::mutability(this))
    }

    pub unsafe fn content(this: *const Self) -> *const ValType { (*impl_::<Self, GlobalTypeImpl>(this)).content.get() }

    pub unsafe fn mutability(this: *const Self) -> Mutability { (*impl_::<Self, GlobalTypeImpl>(this)).mutability }
}

impl ExternType {
    pub unsafe fn global_mut(this: *mut Self) -> *mut GlobalType {
        if matches!(Self::kind(this), ExternKind::GLOBAL) {
            seal_mut::<GlobalTypeImpl, GlobalType>(impl_mut::<Self, ExternTypeImpl>(this) as *mut GlobalTypeImpl)
        } else {
            std::ptr::null_mut::<GlobalType>()
        }
    }

    pub unsafe fn global(this: *const Self) -> *const GlobalType {
        if matches!(Self::kind(this), ExternKind::GLOBAL) {
            seal::<GlobalTypeImpl, GlobalType>(impl_::<Self, ExternTypeImpl>(this) as *const GlobalTypeImpl)
        } else {
            std::ptr::null::<GlobalType>()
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

impl TableTypeImpl {
    #[inline]
    pub unsafe fn new(element: *mut unique_ptr<ValType, destroyer>, limits: Limits) -> Self {
        let mut this = Self {
            base: ExternTypeImpl::new(ExternKind::TABLE),
            element: unique_ptr::<ValType, destroyer>::new_move(element),
            limits,
        };
        this.base.vptr = rt::table!(TABLE_TYPE_IMPL_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TableTypeImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TABLE_TYPE_IMPL_VTABLE);
        unique_ptr::<ValType, destroyer>::destroy::<(), (), ()>(&raw mut (*this).element);
        ExternTypeImpl::destroy(this as *mut ExternTypeImpl);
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
    type_info: std::ptr::null(),
    slots: TableTypeImplVtable {
        destroy: TableTypeImpl::destroy,
        delete: |p0| unsafe {
            TableTypeImpl::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl TableType {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, TableTypeImpl>(this);
        if !p.is_null() {
            TableTypeImpl::delete(p);
        }
    }
}

rt::forward!(TableType as Destroy: destroy(this: *mut Self) = Self::destroy);

impl TableType {
    pub unsafe fn make(element: *mut unique_ptr<ValType, destroyer>, limits: Limits) -> unique_ptr<Self, destroyer> {
        if (*element).to_bool() {
            let p = rt::operator_new_nothrow(size_of::<TableTypeImpl>()) as *mut TableTypeImpl;
            if !p.is_null() {
                *p = TableTypeImpl::new(element, limits);
            }
            unique_ptr::<Self, destroyer>::with_p(seal_mut::<TableTypeImpl, Self>(p))
        } else {
            unique_ptr::<Self, destroyer>::new()
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        Self::make(&mut rt::scoped(ValType::copy(Self::element(this))).0, *Self::limits(this))
    }

    pub unsafe fn element(this: *const Self) -> *const ValType { (*impl_::<Self, TableTypeImpl>(this)).element.get() }

    pub unsafe fn limits(this: *const Self) -> *const Limits { &raw const (*impl_::<Self, TableTypeImpl>(this)).limits }
}

impl ExternType {
    pub unsafe fn table_mut(this: *mut Self) -> *mut TableType {
        if matches!(Self::kind(this), ExternKind::TABLE) {
            seal_mut::<TableTypeImpl, TableType>(impl_mut::<Self, ExternTypeImpl>(this) as *mut TableTypeImpl)
        } else {
            std::ptr::null_mut::<TableType>()
        }
    }

    pub unsafe fn table(this: *const Self) -> *const TableType {
        if matches!(Self::kind(this), ExternKind::TABLE) {
            seal::<TableTypeImpl, TableType>(impl_::<Self, ExternTypeImpl>(this) as *const TableTypeImpl)
        } else {
            std::ptr::null::<TableType>()
        }
    }
}

// Memory Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryTypeImpl {
    pub vptr: *const rt::Table,
    pub kind: ExternKind,
    pub limits: Limits,
}

impl MemoryTypeImpl {
    #[inline]
    pub unsafe fn new(limits: Limits) -> Self {
        let mut this = Self { vptr: std::ptr::null::<rt::Table>(), kind: ExternKind::FUNC, limits: rt::room!(Limits) };
        *(&raw mut this as *mut ExternTypeImpl) = ExternTypeImpl::new(ExternKind::MEMORY);
        this.vptr = rt::table!(MEMORY_TYPE_IMPL_VTABLE);
        this.limits = limits;
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MemoryTypeImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExternTypeImpl::destroy(this as *mut ExternTypeImpl); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryTypeImplVtable {
    pub destroy: unsafe fn(*mut MemoryTypeImpl),
    pub delete: unsafe fn(*mut MemoryTypeImpl),
}

pub static MEMORY_TYPE_IMPL_VTABLE: rt::Const<(rt::VTable<MemoryTypeImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryTypeImplVtable {
        destroy: MemoryTypeImpl::destroy,
        delete: |p0| unsafe {
            MemoryTypeImpl::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl MemoryType {
    pub unsafe fn make(limits: Limits) -> unique_ptr<Self, destroyer> {
        let p = rt::operator_new_nothrow(size_of::<MemoryTypeImpl>()) as *mut MemoryTypeImpl;
        if !p.is_null() {
            *p = MemoryTypeImpl::new(limits);
        }
        unique_ptr::with_p(seal_mut::<MemoryTypeImpl, Self>(p))
    }

    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, MemoryTypeImpl>(this);
        if !p.is_null() {
            MemoryTypeImpl::delete(p);
        }
    }
}

rt::forward!(MemoryType as Destroy: destroy(this: *mut Self) = Self::destroy);

impl MemoryType {
    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> { Self::make(*Self::limits(this)) }

    pub unsafe fn limits(this: *const Self) -> *const Limits {
        &raw const (*impl_::<Self, MemoryTypeImpl>(this)).limits
    }
}

impl ExternType {
    pub unsafe fn memory_mut(this: *mut Self) -> *mut MemoryType {
        if matches!(Self::kind(this), ExternKind::MEMORY) {
            seal_mut::<MemoryTypeImpl, MemoryType>(impl_mut::<Self, ExternTypeImpl>(this) as *mut MemoryTypeImpl)
        } else {
            std::ptr::null_mut::<MemoryType>()
        }
    }

    pub unsafe fn memory(this: *const Self) -> *const MemoryType {
        if matches!(Self::kind(this), ExternKind::MEMORY) {
            seal::<MemoryTypeImpl, MemoryType>(impl_::<Self, ExternTypeImpl>(this) as *const MemoryTypeImpl)
        } else {
            std::ptr::null::<MemoryType>()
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
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ExternType, destroyer>::destroy::<(), (), ()>(&raw mut (*this).type_);
        Name::destroy_2(&raw mut (*this).name);
        Name::destroy_2(&raw mut (*this).module);
    }

    #[inline]
    pub unsafe fn new(module: *mut Name, name: *mut Name, type_: *mut unique_ptr<ExternType, destroyer>) -> Self {
        Self {
            module: Name::new_move(module),
            name: Name::new_move(name),
            type_: unique_ptr::<ExternType, destroyer>::new_move(type_),
        }
    }
}

impl ImportType {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, ImportTypeImpl>(this);
        if !p.is_null() {
            ImportTypeImpl::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(ImportType as Destroy: destroy(this: *mut Self) = Self::destroy);

impl ImportType {
    pub unsafe fn make(
        module: *mut Name,
        name: *mut Name,
        type_: *mut unique_ptr<ExternType, destroyer>,
    ) -> unique_ptr<Self, destroyer> {
        if Name::to_bool(module) && Name::to_bool(name) && (*type_).to_bool() {
            let p = rt::operator_new_nothrow(size_of::<ImportTypeImpl>()) as *mut ImportTypeImpl;
            if !p.is_null() {
                *p = ImportTypeImpl::new(module, name, type_);
            }
            unique_ptr::<Self, destroyer>::with_p(seal_mut::<ImportTypeImpl, Self>(p))
        } else {
            unique_ptr::<Self, destroyer>::new()
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        rt::temp!(t, Name);
        rt::temp!(t_2, Name);
        rt::temp!(t_3, unique_ptr<ExternType, destroyer>);
        Name::copy(t.p(), Self::module(this));
        Self::make(
            t.live(),
            {
                Name::copy(t_2.p(), Self::name(this));
                t_2.live()
            },
            {
                *t_3.p() = ExternType::copy(Self::type_(this));
                t_3.live()
            },
        )
    }

    pub unsafe fn module(this: *const Self) -> *const Name { &raw const (*impl_::<Self, ImportTypeImpl>(this)).module }

    pub unsafe fn name(this: *const Self) -> *const Name { &raw const (*impl_::<Self, ImportTypeImpl>(this)).name }

    pub unsafe fn type_(this: *const Self) -> *const ExternType { (*impl_::<Self, ImportTypeImpl>(this)).type_.get() }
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
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ExternType, destroyer>::destroy::<(), (), ()>(&raw mut (*this).type_);
        Name::destroy_2(&raw mut (*this).name);
    }

    #[inline]
    pub unsafe fn new(name: *mut Name, type_: *mut unique_ptr<ExternType, destroyer>) -> Self {
        Self { name: Name::new_move(name), type_: unique_ptr::<ExternType, destroyer>::new_move(type_) }
    }
}

impl ExportType {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, ExportTypeImpl>(this);
        if !p.is_null() {
            ExportTypeImpl::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(ExportType as Destroy: destroy(this: *mut Self) = Self::destroy);

impl ExportType {
    pub unsafe fn make(name: *mut Name, type_: *mut unique_ptr<ExternType, destroyer>) -> unique_ptr<Self, destroyer> {
        if Name::to_bool(name) && (*type_).to_bool() {
            let p = rt::operator_new_nothrow(size_of::<ExportTypeImpl>()) as *mut ExportTypeImpl;
            if !p.is_null() {
                *p = ExportTypeImpl::new(name, type_);
            }
            unique_ptr::<Self, destroyer>::with_p(seal_mut::<ExportTypeImpl, Self>(p))
        } else {
            unique_ptr::<Self, destroyer>::new()
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        rt::temp!(t, Name);
        rt::temp!(t_2, unique_ptr<ExternType, destroyer>);
        Name::copy(t.p(), Self::name(this));
        Self::make(t.live(), {
            *t_2.p() = ExternType::copy(Self::type_(this));
            t_2.live()
        })
    }

    pub unsafe fn name(this: *const Self) -> *const Name { &raw const (*impl_::<Self, ExportTypeImpl>(this)).name }

    pub unsafe fn type_(this: *const Self) -> *const ExternType { (*impl_::<Self, ExportTypeImpl>(this)).type_.get() }
}

pub unsafe fn vec_to_string(isolate: *mut isolate::Isolate, chars: *const Name) -> DirectHandle<String> {
    let mut length = Name::size(chars);
    // Some, but not all, {chars} vectors we get here are null-terminated,
    // so let's be robust to that.
    if length > 0 && *Name::index_2(chars, length - 1) == 0 {
        length -= 1;
    }
    DirectHandle::from_handle(
        Factory::new_string_from_utf8(
            isolate::Isolate::factory(isolate),
            string_view::with_s(Name::get(chars), length),
            AllocationType::Young,
        )
        .to_handle_checked(),
    )
}

// References

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefImpl<Ref, JSType> {
    pub val: Handle<JSReceiver>,
    pub store: *mut StoreImpl,
    pub _of: std::marker::PhantomData<(Ref, JSType)>,
}

impl<Ref: Copy> RefImpl<Ref, JSReceiver> {
    #[inline]
    pub unsafe fn make_js_receiver(store: *mut StoreImpl, obj: DirectHandle<JSReceiver>) -> unique_ptr<Ref, destroyer> {
        let self_ = rt::operator_new_nothrow(size_of::<Self>()) as *mut Self;
        if !self_.is_null() {
            *self_ = Self::new();
        }
        if self_.is_null() {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        (*self_).store = store;
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(store)));
        (*self_).val = GlobalHandles::create::<JSReceiver>(
            isolate::Isolate::global_handles(StoreImpl::i_isolate(store)),
            obj.deref(),
        );
        make_own::<Ref>(seal_mut::<RefImpl<Ref, JSReceiver>, Ref>(self_))
    }

    #[inline]
    pub unsafe fn copy_2(this: *const Self) -> unique_ptr<Ref, destroyer> {
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(Self::store(this))));
        Self::make_js_receiver(Self::store(this), Self::v8_object(this))
    }
}

impl<Ref: Copy, JSType: Copy> RefImpl<Ref, JSType> {
    #[inline]
    pub unsafe fn make(store: *mut StoreImpl, obj: DirectHandle<JSType>) -> unique_ptr<Ref, destroyer> {
        let self_ = rt::operator_new_nothrow(size_of::<Self>()) as *mut Self;
        if !self_.is_null() {
            *self_ = Self::new();
        }
        if self_.is_null() {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        (*self_).store = store;
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(store)));
        (*self_).val = Handle::<JSReceiver>::from_handle::<JSType>(GlobalHandles::create::<JSType>(
            isolate::Isolate::global_handles(StoreImpl::i_isolate(store)),
            obj.deref(),
        ));
        make_own::<Ref>(seal_mut::<RefImpl<Ref, JSType>, Ref>(self_))
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandles::destroy_with_location(Self::location(this)); }

    #[inline]
    pub unsafe fn copy(this: *const Self) -> unique_ptr<Ref, destroyer> {
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(Self::store(this))));
        Self::make(Self::store(this), Self::v8_object(this))
    }

    #[inline]
    pub unsafe fn store(this: *const Self) -> *mut StoreImpl { (*this).store }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut isolate::Isolate { StoreImpl::i_isolate(Self::store(this)) }

    #[inline]
    pub unsafe fn v8_object(this: *const Self) -> DirectHandle<JSType> {
        DirectHandle::<JSType>::from_handle(cast::<Handle<JSReceiver>, Handle<JSType>, JSType, JSReceiver>((*this).val))
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            val: Handle::<JSReceiver>::new(),
            store: std::ptr::null_mut::<StoreImpl>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn location(this: *const Self) -> *mut usize { (*this).val.base.address() as *mut usize }
}

impl RefImpl<Ref, JSReceiver> {
    #[inline]
    pub unsafe fn get_host_info(this: *const Self) -> *mut rt::c_void {
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(Self::store(this))));
        let no_gc = DisallowGarbageCollection::new();
        StoreImpl::get_host_info(
            Self::store(this),
            DirectHandle::<Object>::from_direct_handle_js_receiver(Self::v8_object(this)),
            &raw const no_gc,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_host_info(this: *mut Self, info: *mut rt::c_void, finalizer: Option<unsafe fn(*mut rt::c_void)>) {
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(Self::store(this))));
        StoreImpl::set_host_info(
            Self::store(this),
            DirectHandle::<Object>::from_direct_handle_js_receiver(Self::v8_object(this)),
            info,
            finalizer,
        );
    }
}

impl Ref {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, RefImpl<Self, JSReceiver>>(this);
        if !p.is_null() {
            RefImpl::<Self, JSReceiver>::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(Ref as Destroy: destroy(this: *mut Self) = Self::destroy);

impl Ref {
    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        RefImpl::<Self, JSReceiver>::copy_2(impl_::<Self, RefImpl<Self, JSReceiver>>(this))
    }

    pub unsafe fn same(this: *const Self, that: *const Self) -> bool {
        let isolate = RefImpl::<Self, JSReceiver>::isolate(impl_::<Self, RefImpl<Self, JSReceiver>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        Object::same_value(
            TaggedObject::from_tagged_impl(
                RefImpl::<Self, JSReceiver>::v8_object(impl_::<Self, RefImpl<Self, JSReceiver>>(this))
                    .deref()
                    .base
                    .base,
            ),
            TaggedObject::from_tagged_impl(
                RefImpl::<Self, JSReceiver>::v8_object(impl_::<Self, RefImpl<Self, JSReceiver>>(that))
                    .deref()
                    .base
                    .base,
            ),
        )
    }

    pub unsafe fn get_host_info(this: *const Self) -> *mut rt::c_void {
        RefImpl::<Self, JSReceiver>::get_host_info(impl_::<Self, RefImpl<Self, JSReceiver>>(this))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_host_info(this: *mut Self, info: *mut rt::c_void, finalizer: Option<unsafe fn(*mut rt::c_void)>) {
        RefImpl::<Self, JSReceiver>::set_host_info(impl_mut::<Self, RefImpl<Self, JSReceiver>>(this), info, finalizer);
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
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<Instance, destroyer>::destroy::<(), (), ()>(&raw mut (*this).instance);
    }

    #[inline]
    pub unsafe fn new(
        instance: *mut unique_ptr<Instance, destroyer>,
        func_index: u32,
        func_offset: usize,
        module_offset: usize,
    ) -> Self {
        Self { instance: unique_ptr::<Instance, destroyer>::new_move(instance), func_index, func_offset, module_offset }
    }
}

impl Frame {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, FrameImpl>(this);
        if !p.is_null() {
            FrameImpl::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(Frame as Destroy: destroy(this: *mut Self) = Self::destroy);

impl Frame {
    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        let self_ = impl_::<Self, FrameImpl>(this);
        {
            rt::temp!(t, unique_ptr<Instance, destroyer>);
            let p = rt::operator_new_nothrow(size_of::<FrameImpl>()) as *mut FrameImpl;
            if !p.is_null() {
                *t.p() = Instance::copy((*self_).instance.arrow());
                *p = FrameImpl::new(t.live(), (*self_).func_index, (*self_).func_offset, (*self_).module_offset);
            }
            unique_ptr::<Self, destroyer>::with_p(seal_mut::<FrameImpl, Self>(p))
        }
    }

    pub unsafe fn instance(this: *const Self) -> *mut Instance { (*impl_::<Self, FrameImpl>(this)).instance.get() }

    pub unsafe fn func_index(this: *const Self) -> u32 { (*impl_::<Self, FrameImpl>(this)).func_index }

    pub unsafe fn func_offset(this: *const Self) -> usize { (*impl_::<Self, FrameImpl>(this)).func_offset }

    pub unsafe fn module_offset(this: *const Self) -> usize { (*impl_::<Self, FrameImpl>(this)).module_offset }
}

impl Trap {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, RefImpl<Self, JSReceiver>>(this);
        if !p.is_null() {
            RefImpl::<Self, JSReceiver>::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(Trap as Destroy: destroy(this: *mut Self) = Self::destroy);

impl Trap {
    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        RefImpl::<Self, JSReceiver>::copy_2(impl_::<Self, RefImpl<Self, JSReceiver>>(this))
    }

    pub unsafe fn make(store_abs: *mut Store, message: *const Name) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<Store, StoreImpl>(store_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(store)));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let string = vec_to_string(isolate, message);
        let exception = DirectHandle::<JSObject>::from_handle(Factory::new_error_js_function_string_2(
            isolate::Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(isolate::Isolate::error_function(isolate)),
            string,
            DirectHandle::<Object>::new(),
        ));
        JSObject::add_property(
            isolate,
            exception,
            DirectHandle::<name::Name>::from_handle_symbol(FactoryBase::<Factory>::wasm_uncatchable_symbol::<
                isolate::Isolate,
            >(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            DirectHandle::<Object>::from_handle_true(FactoryBase::<Factory>::true_value(isolate::Isolate::factory(
                isolate,
            )
                as *mut FactoryBase<Factory>)),
            NONE,
        );
        RefImpl::<Self, JSReceiver>::make_js_receiver(
            store,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(exception),
        )
    }

    pub unsafe fn message(ret: *mut Name, this: *const Self) {
        let isolate = RefImpl::<Self, JSReceiver>::isolate(impl_::<Self, RefImpl<Self, JSReceiver>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let message =
            DirectHandle::<JSMessageObject>::from_handle(isolate::Isolate::create_message(
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_receiver(RefImpl::<Self, JSReceiver>::v8_object(
                    impl_::<Self, RefImpl<Self, JSReceiver>>(this),
                )),
                std::ptr::null_mut::<MessageLocation>(),
            ));
        let mut result =
            MessageHandler::get_message(isolate, DirectHandle::<Object>::from_direct_handle_js_message_object(message));
        result = String::flatten_isolate_string_direct_handle(isolate, result, AllocationType::Young);
        let mut length: usize = 0;
        rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, utf8 = String::to_c_string(result.arrow().arrow().arrow(), &raw mut length));
        Name::adopt(ret, length, UniquePtrArray_2::<[i8; 0], *mut i8>::release(&raw mut utf8));
    }
}

pub unsafe fn create_frame_from_internal(
    frames: DirectHandle<FixedArray>,
    index: u32,
    isolate: *mut isolate::Isolate,
    store: *mut StoreImpl,
) -> unique_ptr<Frame, destroyer> {
    let frame = DirectHandle::<CallSiteInfo>::with_object(
        cast::<TaggedObject, Tagged<CallSiteInfo>, CallSiteInfo, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            frames.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            index,
        )),
        isolate,
    );
    let instance = DirectHandle::<WasmInstanceObject>::with_object(
        CallSiteInfo::get_wasm_instance(frame.arrow().arrow().arrow()),
        isolate,
    );
    let func_index = CallSiteInfo::get_wasm_function_index(frame.arrow().arrow().arrow());
    let module_offset = CallSiteInfo::get_source_position(frame) as usize;
    let module = WasmTrustedInstanceData::module(
        WasmInstanceObject::trusted_data(
            instance.arrow().arrow().arrow(),
            IsolateForSandbox::new::<isolate::Isolate>(isolate),
        )
        .arrow(),
    );
    let func_offset = module_offset.wrapping_sub(get_wasm_function_offset(module, func_index) as usize);
    {
        rt::temp!(t, unique_ptr<Instance, destroyer>);
        let p = rt::operator_new_nothrow(size_of::<FrameImpl>()) as *mut FrameImpl;
        if !p.is_null() {
            *t.p() = get_instance(store, instance);
            *p = FrameImpl::new(t.live(), func_index, func_offset, module_offset);
        }
        unique_ptr::<Frame, destroyer>::with_p(seal_mut::<FrameImpl, Frame>(p))
    }
}

impl Trap {
    /// may be null
    pub unsafe fn origin(this: *const Self) -> unique_ptr<Frame, destroyer> {
        let isolate = RefImpl::<Self, JSReceiver>::isolate(impl_::<Self, RefImpl<Self, JSReceiver>>(this));
        PtrComprCageAccessScope::new(RefImpl::<Self, JSReceiver>::isolate(impl_::<Self, RefImpl<Self, JSReceiver>>(
            this,
        )));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let frames = DirectHandle::<FixedArray>::from_handle(isolate::Isolate::get_simple_stack_trace(
            isolate,
            RefImpl::<Self, JSReceiver>::v8_object(impl_::<Self, RefImpl<Self, JSReceiver>>(this)),
        ));
        if *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            frames.arrow().arrow().arrow() as *const FixedArrayBase
        )) == 0
        {
            return unique_ptr::new();
        }
        create_frame_from_internal(
            frames,
            0,
            isolate,
            RefImpl::<Self, JSReceiver>::store(impl_::<Self, RefImpl<Self, JSReceiver>>(this)),
        )
    }

    /// may be empty, origin first
    pub unsafe fn trace(ret: *mut vec<unique_ptr<Frame, destroyer>>, this: *const Self) {
        let isolate = RefImpl::<Self, JSReceiver>::isolate(impl_::<Self, RefImpl<Self, JSReceiver>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let frames = DirectHandle::<FixedArray>::from_handle(isolate::Isolate::get_simple_stack_trace(
            isolate,
            RefImpl::<Self, JSReceiver>::v8_object(impl_::<Self, RefImpl<Self, JSReceiver>>(this)),
        ));
        let num_frames = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            frames.arrow().arrow().arrow() as *const FixedArrayBase
        ));
        // {num_frames} can be 0; the code below can handle that case.
        vec::<unique_ptr<Frame, destroyer>>::make_uninitialized(ret, num_frames as usize);
        let _result = rt::guard(ret);
        for i in 0..num_frames {
            {
                rt::temp!(t, unique_ptr<Frame, destroyer>);
                *t.p() = create_frame_from_internal(
                    frames,
                    i,
                    isolate,
                    RefImpl::<Self, JSReceiver>::store(impl_::<Self, RefImpl<Self, JSReceiver>>(this)),
                );
                let a = t.live();
                unique_ptr::<Frame, destroyer>::assign_move::<(), (), ()>(
                    vec::<unique_ptr<Frame, destroyer>>::index_mut(ret, i as usize),
                    a,
                );
            }
        }
        core::mem::forget(_result);
    }
}

impl Foreign {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, RefImpl<Self, JSReceiver>>(this);
        if !p.is_null() {
            RefImpl::<Self, JSReceiver>::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(Foreign as Destroy: destroy(this: *mut Self) = Self::destroy);

impl Foreign {
    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        RefImpl::<Self, JSReceiver>::copy_2(impl_::<Self, RefImpl<Self, JSReceiver>>(this))
    }

    pub unsafe fn make(store_abs: *mut Store) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<Store, StoreImpl>(store_abs);
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(store)));
        let isolate = StoreImpl::i_isolate(store);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let obj = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            isolate::Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(isolate::Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        RefImpl::<Self, JSReceiver>::make_js_receiver(
            store,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(obj),
        )
    }
}

impl Module {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, RefImpl<Self, WasmModuleObject>>(this);
        if !p.is_null() {
            RefImpl::<Self, WasmModuleObject>::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(Module as Destroy: destroy(this: *mut Self) = Self::destroy);

impl Module {
    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        RefImpl::<Self, WasmModuleObject>::copy(impl_::<Self, RefImpl<Self, WasmModuleObject>>(this))
    }

    pub unsafe fn validate(store_abs: *mut Store, binary: *const Name) -> bool {
        let isolate = StoreImpl::i_isolate(impl_mut::<Store, StoreImpl>(store_abs));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let bytes =
            vector_of_with_size::<*const u8, ConstVector<u8>>(Name::get(binary) as *const u8, Name::size(binary));
        let features = WasmEnabledFeatures::from_isolate(isolate);
        rt::scoped!(CompileTimeImports, imports = CompileTimeImports::new());
        {
            rt::temp!(t, CompileTimeImports);
            WasmEngine::sync_validate(
                get_wasm_engine(),
                isolate,
                features,
                {
                    CompileTimeImports::construct_move(t.p(), &raw mut imports);
                    t.live()
                },
                bytes,
            )
        }
    }

    pub unsafe fn make(store_abs: *mut Store, binary: *const Name) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<Store, StoreImpl>(store_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(store)));
        let _scope = rt::scoped(HandleScope::new(isolate));
        check_and_handle_interrupts(isolate);
        rt::local!(bytes, UniqueArray<u8, *const u8>);
        {
            rt::temp!(t, UniqueArray<u8>);
            unique_copy_of_with_size::<u8>(t.p(), Name::get(binary) as *const u8, Name::size(binary));
            UniqueArray::<u8, *const u8>::construct_2(bytes, t.live());
        }
        let _bytes = rt::guard(bytes);
        let features = WasmEnabledFeatures::from_isolate(isolate);
        rt::scoped!(CompileTimeImports, imports = CompileTimeImports::new());
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"ignored".as_ptr()));
        let mut module = DirectHandle::<WasmModuleObject>::new();
        if {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            !WasmEngine::sync_compile(
                get_wasm_engine(),
                isolate,
                features,
                {
                    CompileTimeImports::construct_move(t.p(), &raw mut imports);
                    t.live()
                },
                &raw mut thrower,
                {
                    UniqueArray::<u8, *const u8>::construct(t_2.p(), bytes);
                    t_2.live()
                },
                string_view::new(),
                MaybeDirectHandle::<Map>::new(),
            )
            .to_handle(&raw mut module)
        } {
            ErrorThrower::reset(&raw mut thrower); // The API provides no way to expose the error.
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        RefImpl::<Self, WasmModuleObject>::make(store, module)
    }

    pub unsafe fn imports(ret: *mut vec<unique_ptr<ImportType, destroyer>>, this: *const Self) {
        let isolate = RefImpl::<Self, WasmModuleObject>::isolate(impl_::<Self, RefImpl<Self, WasmModuleObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = WasmModuleObject::native_module(
                RefImpl::<Self, WasmModuleObject>::v8_object(impl_::<Self, RefImpl<Self, WasmModuleObject>>(this))
                    .arrow()
                    .arrow()
                    .arrow()
            )
        );
        let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        let wire_bytes = NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        let import_table = &raw const (*module).import_table;
        let size = vector::<WasmImport, allocator<WasmImport>>::size(import_table);
        vec::<unique_ptr<ImportType, destroyer>>::make_uninitialized(ret, size);
        let _imports = rt::guard(ret);
        let mut i: u32 = 0;
        while (i as usize) < size {
            {
                let imp = vector::<WasmImport, allocator<WasmImport>>::index(import_table, i as usize);
                rt::object!(Name, module_name = get_name_from_wire_bytes((*imp).module_name, wire_bytes));
                rt::object!(Name, name = get_name_from_wire_bytes((*imp).field_name, wire_bytes));
                rt::scoped!(unique_ptr<ExternType, destroyer>, type_ = get_import_export_type(module, (*imp).kind, (*imp).index));
                {
                    rt::temp!(t, unique_ptr<ImportType, destroyer>);
                    *t.p() = ImportType::make(module_name, name, &raw mut type_);
                    let a = t.live();
                    unique_ptr::<ImportType, destroyer>::assign_move::<(), (), ()>(
                        vec::<unique_ptr<ImportType, destroyer>>::index_mut(ret, i as usize),
                        a,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        core::mem::forget(_imports);
    }
}

pub unsafe fn exports_impl(
    ret: *mut vec<unique_ptr<ExportType, destroyer>>,
    module_obj: DirectHandle<WasmModuleObject>,
) {
    rt::scoped!(
        CppGCManagedPtr<NativeModule>,
        native_module = WasmModuleObject::native_module(module_obj.arrow().arrow().arrow())
    );
    let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
    let wire_bytes = NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
    let export_table = &raw const (*module).export_table;
    let size = vector::<WasmExport, allocator<WasmExport>>::size(export_table);
    vec::<unique_ptr<ExportType, destroyer>>::make_uninitialized(ret, size);
    let _exports = rt::guard(ret);
    let mut i: u32 = 0;
    while (i as usize) < size {
        {
            let exp = vector::<WasmExport, allocator<WasmExport>>::index(export_table, i as usize);
            rt::object!(Name, name = get_name_from_wire_bytes((*exp).name, wire_bytes));
            rt::scoped!(unique_ptr<ExternType, destroyer>, type_ = get_import_export_type(module, (*exp).kind, (*exp).index));
            {
                rt::temp!(t, unique_ptr<ExportType, destroyer>);
                *t.p() = ExportType::make(name, &raw mut type_);
                let a = t.live();
                unique_ptr::<ExportType, destroyer>::assign_move::<(), (), ()>(
                    vec::<unique_ptr<ExportType, destroyer>>::index_mut(ret, i as usize),
                    a,
                );
            }
        }
        i = i.wrapping_add(1);
    }
    core::mem::forget(_exports);
}

impl Module {
    pub unsafe fn exports(ret: *mut vec<unique_ptr<ExportType, destroyer>>, this: *const Self) {
        let isolate = RefImpl::<Self, WasmModuleObject>::isolate(impl_::<Self, RefImpl<Self, WasmModuleObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        exports_impl(
            ret,
            RefImpl::<Self, WasmModuleObject>::v8_object(impl_::<Self, RefImpl<Self, WasmModuleObject>>(this)),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn serialize(ret: *mut Name, this: *const Self) {
        let isolate = RefImpl::<Self, WasmModuleObject>::isolate(impl_::<Self, RefImpl<Self, WasmModuleObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = WasmModuleObject::native_module(
                RefImpl::<Self, WasmModuleObject>::v8_object(impl_::<Self, RefImpl<Self, WasmModuleObject>>(this))
                    .arrow()
                    .arrow()
                    .arrow()
            )
        );
        CompilationState::tier_up_all_functions(NativeModule::compilation_state(
            CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module),
        ));
        let wire_bytes = NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        let binary_size = wire_bytes.size();
        rt::object!(
            serializer = WasmSerializer::construct(CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module))
        );
        let serial_size = WasmSerializer::get_serialized_native_module_size(serializer);
        let size_size = LEBHelper::sizeof_u64v(binary_size);
        Name::make_uninitialized(ret, size_size.wrapping_add(binary_size).wrapping_add(serial_size));
        let _buffer = rt::guard(ret);
        let mut ptr = Name::get_mut(ret);
        LEBHelper::write_u64v(&raw mut ptr as *mut *mut u8, binary_size);
        rt::memcpy(ptr as *mut rt::c_void, wire_bytes.begin() as *const rt::c_void, binary_size);
        ptr = ptr.add(binary_size);
        if !WasmSerializer::serialize_native_module(serializer, Vector::<u8>::with_data(ptr as *mut u8, serial_size)) {
            // Serialization fails if no TurboFan code is present. This may happen
            // because the module does not have any functions, or because another thread
            // modifies the {NativeModule} concurrently. In this case, the serialized
            // module just contains the wire bytes.
            {
                rt::temp!(t, Name);
                Name::make_uninitialized(t.p(), size_size.wrapping_add(binary_size));
                Name::assign_move(ret, t.live());
            }
            let mut pointer = Name::get_mut(ret);
            LEBHelper::write_u64v(&raw mut pointer as *mut *mut u8, binary_size);
            rt::memcpy(pointer as *mut rt::c_void, wire_bytes.begin() as *const rt::c_void, binary_size);
        }
        core::mem::forget(_buffer);
    }

    pub unsafe fn deserialize(store_abs: *mut Store, serialized: *const Name) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<Store, StoreImpl>(store_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(store)));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut ptr = Name::get(serialized);
        let binary_size = read_leb_u64(&raw mut ptr);
        let size_size: isize = rt::ptr_diff(ptr, Name::get(serialized));
        let serial_size = Name::size(serialized).wrapping_sub(size_size as usize).wrapping_sub(binary_size);
        rt::local!(wire_bytes, UniqueArray<u8, *const u8>);
        {
            rt::temp!(t, UniqueArray<u8>);
            unique_copy_of_with_size::<u8>(t.p(), ptr as *const u8, binary_size);
            UniqueArray::<u8, *const u8>::construct_2(wire_bytes, t.live());
        }
        let _wire_bytes = rt::guard(wire_bytes);
        let mut module_obj = DirectHandle::<WasmModuleObject>::new();
        if serial_size > 0 {
            // The C-API does not allow passing compile imports.
            // We thus use an empty `CompileTimeImports` object, analogous to module
            // creation.
            rt::scoped!(CompileTimeImports, compile_imports = CompileTimeImports::new());
            let features = WasmEnabledFeatures::from_isolate(isolate);
            if !deserialize_native_module(
                isolate,
                features,
                ConstVector::<u8>::with_data(ptr.add(binary_size) as *const u8, serial_size),
                wire_bytes,
                &raw const compile_imports,
                string_view::new(),
            )
            .to_handle(&raw mut module_obj)
            {
                // We were given a serialized module, but failed to deserialize. Report
                // this as an error.
                return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
        } else {
            // No serialized module was given. This is fine, just create a module from
            // scratch.
            let mut binary = rt::room!(Name);
            Name::make_uninitialized(&raw mut binary, binary_size);
            let _binary = rt::guard(&raw mut binary);
            rt::memcpy(Name::get_mut(&raw mut binary) as *mut rt::c_void, ptr as *const rt::c_void, binary_size);
            return Self::make(store_abs, &raw const binary);
        }
        RefImpl::<Self, WasmModuleObject>::make(store, module_obj)
    }
}

impl Shared {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, Name>(this);
        if !p.is_null() {
            Name::destroy_2(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(Shared as Destroy: destroy(this: *mut Self) = Self::destroy);

impl Module {
    pub unsafe fn share(this: *const Self) -> unique_ptr<Shared, destroyer> {
        let p = rt::operator_new(size_of::<Name>()) as *mut Name;
        Self::serialize(p, this);
        let shared = seal_mut::<Name, Shared>(p);
        make_own::<Shared>(shared)
    }

    pub unsafe fn obtain(store: *mut Store, shared: *const Shared) -> unique_ptr<Self, destroyer> {
        Self::deserialize(store, impl_::<Shared, Name>(shared))
    }
}

impl Extern {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, RefImpl<Self, JSReceiver>>(this);
        if !p.is_null() {
            RefImpl::<Self, JSReceiver>::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(Extern as Destroy: destroy(this: *mut Self) = Self::destroy);

impl Extern {
    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        RefImpl::<Self, JSReceiver>::copy_2(impl_::<Self, RefImpl<Self, JSReceiver>>(this))
    }

    pub unsafe fn kind(this: *const Self) -> ExternKind {
        let isolate = RefImpl::<Self, JSReceiver>::isolate(impl_::<Self, RefImpl<Self, JSReceiver>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let obj = RefImpl::<Self, JSReceiver>::v8_object(impl_::<Self, RefImpl<Self, JSReceiver>>(this));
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

    pub unsafe fn type_(this: *const Self) -> unique_ptr<ExternType, destroyer> {
        match Self::kind(this) {
            ExternKind::FUNC => unique_ptr::<ExternType, destroyer>::from_unique_ptr::<FuncType>(
                &mut rt::scoped(Func::type_(Self::func(this))).0,
            ),
            ExternKind::GLOBAL => unique_ptr::<ExternType, destroyer>::from_unique_ptr::<GlobalType>(
                &mut rt::scoped(Global::type_(Self::global(this))).0,
            ),
            ExternKind::TABLE => unique_ptr::<ExternType, destroyer>::from_unique_ptr::<TableType>(
                &mut rt::scoped(Table::type_(Self::table(this))).0,
            ),
            ExternKind::MEMORY => unique_ptr::<ExternType, destroyer>::from_unique_ptr::<MemoryType>(
                &mut rt::scoped(Memory::type_(Self::memory(this))).0,
            ),
        }
    }

    pub unsafe fn func_mut(this: *mut Self) -> *mut Func {
        if matches!(Self::kind(this), ExternKind::FUNC) { this as *mut Func } else { std::ptr::null_mut::<Func>() }
    }

    pub unsafe fn global_mut(this: *mut Self) -> *mut Global {
        if matches!(Self::kind(this), ExternKind::GLOBAL) {
            this as *mut Global
        } else {
            std::ptr::null_mut::<Global>()
        }
    }

    pub unsafe fn table_mut(this: *mut Self) -> *mut Table {
        if matches!(Self::kind(this), ExternKind::TABLE) { this as *mut Table } else { std::ptr::null_mut::<Table>() }
    }

    pub unsafe fn memory_mut(this: *mut Self) -> *mut Memory {
        if matches!(Self::kind(this), ExternKind::MEMORY) {
            this as *mut Memory
        } else {
            std::ptr::null_mut::<Memory>()
        }
    }

    pub unsafe fn func(this: *const Self) -> *const Func {
        if matches!(Self::kind(this), ExternKind::FUNC) { this as *const Func } else { std::ptr::null::<Func>() }
    }

    pub unsafe fn global(this: *const Self) -> *const Global {
        if matches!(Self::kind(this), ExternKind::GLOBAL) { this as *const Global } else { std::ptr::null::<Global>() }
    }

    pub unsafe fn table(this: *const Self) -> *const Table {
        if matches!(Self::kind(this), ExternKind::TABLE) { this as *const Table } else { std::ptr::null::<Table>() }
    }

    pub unsafe fn memory(this: *const Self) -> *const Memory {
        if matches!(Self::kind(this), ExternKind::MEMORY) { this as *const Memory } else { std::ptr::null::<Memory>() }
    }
}

pub unsafe fn extern_to_v8(ex: *const Extern) -> DirectHandle<JSReceiver> {
    RefImpl::<Extern, JSReceiver>::v8_object(impl_::<Extern, RefImpl<Extern, JSReceiver>>(ex))
}

impl Func {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, RefImpl<Self, JSFunction>>(this);
        if !p.is_null() {
            RefImpl::<Self, JSFunction>::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(Func as Destroy: destroy(this: *mut Self) = Self::destroy);

impl Func {
    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        RefImpl::<Self, JSFunction>::copy(impl_::<Self, RefImpl<Self, JSFunction>>(this))
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncData {
    pub store: *mut Store,
    pub type_: unique_ptr<FuncType, destroyer>,
    pub kind: FuncDataKind,
    pub callback: Option<unsafe fn(*const vec<Val>, *mut vec<Val>) -> unique_ptr<Trap, destroyer>>,
    pub finalizer: Option<unsafe fn(*mut rt::c_void)>,
    pub env: *mut rt::c_void,
}

#[cfg(not(feature = "libv8.so"))]
impl FuncData {
    #[inline(always)]
    pub unsafe fn callback_with_env(
        &self,
    ) -> *mut Option<unsafe fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> unique_ptr<Trap, destroyer>> {
        &raw const self.callback
            as *mut Option<unsafe fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> unique_ptr<Trap, destroyer>>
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
    pub unsafe fn new(store: *mut Store, type_: *const FuncType, kind: FuncDataKind) -> Self {
        Self {
            store,
            type_: FuncType::copy(type_),
            kind,
            callback: None,
            finalizer: None,
            env: std::ptr::null_mut::<rt::c_void>(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).finalizer.is_some() {
            rt::known((*this).finalizer)((*this).env);
        }
        unique_ptr::<FuncType, destroyer>::destroy::<(), (), ()>(&raw mut (*this).type_);
    }
}

rt::forward!(FuncData as NewWith3T<*mut Store, *const FuncType, FuncDataKind, (), ()>: new(store: *mut Store, type_: *const FuncType, kind: FuncDataKind) -> Self = Self::new);
rt::forward!(FuncData as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureHelper {
    pub _empty: u8,
}

impl SignatureHelper {
    #[inline]
    pub unsafe fn canonicalize(type_: *mut FuncType) -> CanonicalTypeIndex {
        rt::scoped!(vector<ValueType, allocator<ValueType>>, types = vector::<ValueType, allocator<ValueType>>::new());
        vector::<ValueType, allocator<ValueType>>::reserve(
            &raw mut types,
            vec::<unique_ptr<ValType, destroyer>>::size(FuncType::results(type_)).wrapping_add(vec::<
                unique_ptr<ValType, destroyer>,
            >::size(
                FuncType::params(type_),
            )),
        );
        // TODO(jkummerow): Consider making vec<> range-based for-iterable.
        let mut i: usize = 0;
        while i < vec::<unique_ptr<ValType, destroyer>>::size(FuncType::results(type_)) {
            vector::<ValueType, allocator<ValueType>>::push_back_move(
                &raw mut types,
                wasm_val_kind_to_v8(ValType::kind(
                    (*vec::<unique_ptr<ValType, destroyer>>::index(FuncType::results(type_), i)).arrow(),
                )),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < vec::<unique_ptr<ValType, destroyer>>::size(FuncType::params(type_)) {
            vector::<ValueType, allocator<ValueType>>::push_back_move(
                &raw mut types,
                wasm_val_kind_to_v8(ValType::kind(
                    (*vec::<unique_ptr<ValType, destroyer>>::index(FuncType::params(type_), i)).arrow(),
                )),
            );
            i += 1;
        }
        let non_canonical_sig = FunctionSig::new(
            vec::<unique_ptr<ValType, destroyer>>::size(FuncType::results(type_)),
            vec::<unique_ptr<ValType, destroyer>>::size(FuncType::params(type_)),
            vector::<ValueType, allocator<ValueType>>::data_mut(&raw mut types),
        );
        TypeCanonicalizer::add_recursive_group(get_type_canonicalizer(), &raw const non_canonical_sig)
    }

    #[inline]
    pub unsafe fn from_v8_sig(sig: *const CanonicalSig) -> unique_ptr<FuncType, destroyer> {
        let result_arity =
            Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) as i32;
        let param_arity =
            Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) as i32;
        let mut results = rt::room!(vec<unique_ptr<ValType, destroyer>>);
        vec::<unique_ptr<ValType, destroyer>>::make_uninitialized(&raw mut results, result_arity as usize);
        let _results = rt::guard(&raw mut results);
        let mut params = rt::room!(vec<unique_ptr<ValType, destroyer>>);
        vec::<unique_ptr<ValType, destroyer>>::make_uninitialized(&raw mut params, param_arity as usize);
        let _params = rt::guard(&raw mut params);
        for i in 0..result_arity {
            {
                rt::temp!(t, unique_ptr<ValType, destroyer>);
                *t.p() = ValType::make(v8_value_type_to_wasm_canonical_value_type(
                    Signature::<CanonicalValueType>::get_return(
                        sig as *const Signature<CanonicalValueType>,
                        i as usize,
                    ),
                ));
                let a = t.live();
                unique_ptr::<ValType, destroyer>::assign_move::<(), (), ()>(
                    vec::<unique_ptr<ValType, destroyer>>::index_mut(&raw mut results, i as usize),
                    a,
                );
            }
        }
        for i in 0..param_arity {
            {
                rt::temp!(t, unique_ptr<ValType, destroyer>);
                *t.p() = ValType::make(v8_value_type_to_wasm_canonical_value_type(
                    Signature::<CanonicalValueType>::get_param(sig as *const Signature<CanonicalValueType>, i as usize),
                ));
                let a = t.live();
                unique_ptr::<ValType, destroyer>::assign_move::<(), (), ()>(
                    vec::<unique_ptr<ValType, destroyer>>::index_mut(&raw mut params, i as usize),
                    a,
                );
            }
        }
        FuncType::make(&raw mut params, &raw mut results)
    }

    #[inline]
    pub unsafe fn get_sig(function: DirectHandle<JSFunction>) -> *const CanonicalSig {
        WasmCapiFunction::sig(
            cast::<Tagged<JSFunction>, Tagged<WasmCapiFunction>, WasmCapiFunction, JSFunction>(function.deref())
                .arrow(),
        )
    }
}

pub unsafe fn make_func(store_abs: *mut Store, mut data: shared_ptr<FuncData>) -> unique_ptr<Func, destroyer> {
    let _data = rt::guard(&raw mut data);
    let store = impl_mut::<Store, StoreImpl>(store_abs);
    let isolate = StoreImpl::i_isolate(store);
    let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(store)));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    check_and_handle_interrupts(isolate);
    let embedder_data = DirectHandle::<CppGCManaged<FuncData>>::from_handle(CppGCManaged::<FuncData>::create(
        isolate,
        size_of::<FuncData>(),
        <shared_ptr<FuncData>>::new_copy(data),
        AllocationType::Young,
    ));
    let sig_index = SignatureHelper::canonicalize((*data.arrow()).type_.get());
    let sig = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), sig_index);
    let function = WasmCapiFunction::make(
        isolate,
        rt::fn_address(FuncData::v8_callback as unsafe fn(usize, usize) -> usize),
        DirectHandle::<CppGCManagedBase>::from_direct_handle_func_data(embedder_data),
        sig,
    );
    WasmImportData::set_callable(
        trusted_cast::<
            TaggedUnion<Union<WasmTrustedInstanceData, WasmImportData>>,
            Tagged<WasmImportData>,
            WasmImportData,
            Union<WasmTrustedInstanceData, WasmImportData>,
        >(WasmInternalFunction::implicit_arg(
            WasmFunctionData::internal(
                SharedFunctionInfo::wasm_capi_function_data(
                    JSFunction::shared(function.arrow().arrow().arrow() as *const JSFunction).arrow(),
                )
                .arrow() as *const WasmFunctionData,
            )
            .arrow(),
        ))
        .arrow(),
        <TaggedUnion<Union<JSReceiver, Undefined>>>::from_tagged::<WasmCapiFunction>(function.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    let mut func = RefImpl::<Func, JSFunction>::make(
        store,
        DirectHandle::<JSFunction>::from_direct_handle_wasm_capi_function(function),
    );
    let _func = rt::guard(&raw mut func);
    core::mem::forget(_func);
    func
}

impl Func {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make(
        store: *mut Store,
        type_: *const FuncType,
        callback: Option<unsafe fn(*const vec<Val>, *mut vec<Val>) -> unique_ptr<Trap, destroyer>>,
    ) -> unique_ptr<Self, destroyer> {
        rt::scoped!(
            shared_ptr<FuncData>,
            data = make_shared_0::<
                *mut Store,
                *const FuncType,
                FuncDataKind,
                FuncData,
                *mut *mut Store,
                *mut *const FuncType,
                FuncDataKind,
            >(store, type_, FuncDataKind::Callback)
        );
        (*data.arrow()).callback = callback;
        make_func(store, <shared_ptr<FuncData>>::new_copy(data))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_with_env(
        store: *mut Store,
        type_: *const FuncType,
        callback: Option<unsafe fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> unique_ptr<Trap, destroyer>>,
        env: *mut rt::c_void,
        finalizer: Option<unsafe fn(*mut rt::c_void)>,
    ) -> unique_ptr<Self, destroyer> {
        rt::scoped!(
            shared_ptr<FuncData>,
            data = make_shared_0::<
                *mut Store,
                *const FuncType,
                FuncDataKind,
                FuncData,
                *mut *mut Store,
                *mut *const FuncType,
                FuncDataKind,
            >(store, type_, FuncDataKind::CallbackWithEnv)
        );
        *(*data.arrow()).callback_with_env() = callback;
        (*data.arrow()).env = env;
        (*data.arrow()).finalizer = finalizer;
        make_func(store, <shared_ptr<FuncData>>::new_copy(data))
    }

    pub unsafe fn type_(this: *const Self) -> unique_ptr<FuncType, destroyer> {
        let isolate = RefImpl::<Self, JSFunction>::isolate(impl_::<Self, RefImpl<Self, JSFunction>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let func = RefImpl::<Self, JSFunction>::v8_object(impl_::<Self, RefImpl<Self, JSFunction>>(this));
        if WasmCapiFunction::is_wasm_capi_function(TaggedObject::from_tagged_impl(func.deref().base.base)) {
            return SignatureHelper::from_v8_sig(SignatureHelper::get_sig(func));
        }
        let function =
            cast::<DirectHandle<JSFunction>, DirectHandle<WasmExportedFunction>, WasmExportedFunction, JSFunction>(
                func,
            );
        let data = SharedFunctionInfo::wasm_exported_function_data(
            JSFunction::shared(function.arrow().arrow().arrow() as *const JSFunction).arrow(),
        );
        function_sig_to_func_type(
            (*vector::<WasmFunction, allocator<WasmFunction>>::index(
                &raw const (*WasmTrustedInstanceData::module(
                    WasmExportedFunctionData::instance_data(data.arrow()).arrow(),
                ))
                .functions,
                WasmExportedFunctionData::function_index(data.arrow()) as usize,
            ))
            .sig,
        )
    }

    pub unsafe fn param_arity(this: *const Self) -> usize {
        let isolate = RefImpl::<Self, JSFunction>::isolate(impl_::<Self, RefImpl<Self, JSFunction>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let func = RefImpl::<Self, JSFunction>::v8_object(impl_::<Self, RefImpl<Self, JSFunction>>(this));
        if WasmCapiFunction::is_wasm_capi_function(TaggedObject::from_tagged_impl(func.deref().base.base)) {
            return Signature::<CanonicalValueType>::parameter_count(
                SignatureHelper::get_sig(func) as *const Signature<CanonicalValueType>
            );
        }
        let function =
            cast::<DirectHandle<JSFunction>, DirectHandle<WasmExportedFunction>, WasmExportedFunction, JSFunction>(
                func,
            );
        let data = SharedFunctionInfo::wasm_exported_function_data(
            JSFunction::shared(function.arrow().arrow().arrow() as *const JSFunction).arrow(),
        );
        let sig = (*vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*WasmTrustedInstanceData::module(
                WasmExportedFunctionData::instance_data(data.arrow()).arrow(),
            ))
            .functions,
            WasmExportedFunctionData::function_index(data.arrow()) as usize,
        ))
        .sig;
        FunctionSig::parameter_count(sig)
    }

    pub unsafe fn result_arity(this: *const Self) -> usize {
        let isolate = RefImpl::<Self, JSFunction>::isolate(impl_::<Self, RefImpl<Self, JSFunction>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let func = RefImpl::<Self, JSFunction>::v8_object(impl_::<Self, RefImpl<Self, JSFunction>>(this));
        if WasmCapiFunction::is_wasm_capi_function(TaggedObject::from_tagged_impl(func.deref().base.base)) {
            return Signature::<CanonicalValueType>::return_count(
                SignatureHelper::get_sig(func) as *const Signature<CanonicalValueType>
            );
        }
        let function =
            cast::<DirectHandle<JSFunction>, DirectHandle<WasmExportedFunction>, WasmExportedFunction, JSFunction>(
                func,
            );
        let data = SharedFunctionInfo::wasm_exported_function_data(
            JSFunction::shared(function.arrow().arrow().arrow() as *const JSFunction).arrow(),
        );
        let sig = (*vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*WasmTrustedInstanceData::module(
                WasmExportedFunctionData::instance_data(data.arrow()).arrow(),
            ))
            .functions,
            WasmExportedFunctionData::function_index(data.arrow()) as usize,
        ))
        .sig;
        FunctionSig::return_count(sig)
    }
}

pub unsafe fn v8_ref_value_to_wasm(
    store: *mut StoreImpl,
    mut value: DirectHandle<Object>,
) -> unique_ptr<Ref, destroyer> {
    if is_null_object(value.deref_object()) || is_wasm_null(value.deref_object()) {
        return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    if is_wasm_func_ref(value.deref_object()) {
        let isolate = StoreImpl::i_isolate(store);
        value = DirectHandle::<Object>::from_direct_handle_js_function(WasmInternalFunction::get_or_create_external(
            direct_handle_tagged::<Tagged<WasmInternalFunction>, WasmInternalFunction>(
                WasmFuncRef::internal(
                    cast::<TaggedObject, Tagged<WasmFuncRef>, WasmFuncRef, Object>(value.deref_object()).arrow(),
                    IsolateForSandbox::new::<isolate::Isolate>(isolate),
                ),
                isolate,
            ),
        ));
    }
    RefImpl::<Ref, JSReceiver>::make_js_receiver(
        store,
        cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(value),
    )
}

pub unsafe fn wasm_ref_to_wasm_value(
    isolate: *mut isolate::Isolate,
    ref_: *const Ref,
    use_wasm_null: bool,
) -> TaggedObject {
    if ref_.is_null() {
        return if use_wasm_null {
            cast::<Tagged<WasmNull>, TaggedObject, Object, WasmNull>(
                FactoryBase::<Factory>::wasm_null(isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                    .deref(),
            )
        } else {
            cast::<Tagged<Null>, TaggedObject, Object, Null>(
                FactoryBase::<Factory>::null_value(isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                    .deref(),
            )
        };
    }
    let obj = RefImpl::<Ref, JSReceiver>::v8_object(impl_::<Ref, RefImpl<Ref, JSReceiver>>(ref_)).deref();
    if use_wasm_null {
        check!(
            WasmExternalFunction::is_wasm_external_function(TaggedObject::from_tagged_impl(obj.base.base)),
            c"i::WasmExternalFunction::IsWasmExternalFunction(obj)"
        );
        return TaggedObject::from_tagged_impl(
            WasmExternalFunction::func_ref(
                cast::<Tagged<JSReceiver>, Tagged<WasmExternalFunction>, WasmExternalFunction, JSReceiver>(obj).arrow(),
            )
            .base
            .base,
        );
    }
    TaggedObject::from_tagged_impl(obj.base.base)
}

pub unsafe fn prepare_function_data(
    isolate: *mut isolate::Isolate,
    function_data: DirectHandle<WasmExportedFunctionData>,
    sig: *const CanonicalSig,
) {
    // If the data is already populated, return immediately.
    // TODO(saelo): We need to use full pointer comparison here while not all Code
    // objects have migrated into trusted space.
    if !WasmExportedFunctionData::c_wrapper_code(
        function_data.arrow().arrow().arrow(),
        IsolateForSandbox::new::<isolate::Isolate>(isolate),
    )
    .base
    .base
    .safe_equals(Builtins::code_handle(isolate::Isolate::builtins(isolate), builtin::Illegal).deref().base.base)
    {
        return;
    }
    // Compile wrapper code.
    let wrapper_code = DirectHandle::<Code>::from_handle(compile_c_wasm_entry(isolate, sig));
    WasmExportedFunctionData::set_c_wrapper_code(
        function_data.arrow().arrow().arrow(),
        wrapper_code.deref(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // Compute packed args size.
    WasmExportedFunctionData::set_packed_args_size(
        function_data.arrow().arrow().arrow(),
        CWasmArgumentsPacker::total_size(sig),
    );
}

pub unsafe fn push_args(
    sig: *const CanonicalSig,
    args: *const vec<Val>,
    packer: *mut CWasmArgumentsPacker,
    store: *mut StoreImpl,
) {
    let mut i: usize = 0;
    while i < Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) {
        let type_ = Signature::<CanonicalValueType>::get_param(sig as *const Signature<CanonicalValueType>, i);
        match type_.base.kind() {
            ValueKind::I32 => {
                CWasmArgumentsPacker::push::<i32>(packer, Val::i32(vec::<Val>::index(args, i)));
            }
            ValueKind::I64 => {
                CWasmArgumentsPacker::push::<isize>(packer, Val::i64(vec::<Val>::index(args, i)));
            }
            ValueKind::F32 => {
                CWasmArgumentsPacker::push::<f32>(packer, Val::f32(vec::<Val>::index(args, i)));
            }
            ValueKind::F64 => {
                CWasmArgumentsPacker::push::<f64>(packer, Val::f64(vec::<Val>::index(args, i)));
            }
            ValueKind::Ref | ValueKind::RefNull => {
                // TODO(14034): Make sure this works for all heap types.
                CWasmArgumentsPacker::push::<usize>(
                    packer,
                    wasm_ref_to_wasm_value(
                        StoreImpl::i_isolate(store),
                        Val::ref_(vec::<Val>::index(args, i)),
                        type_.base.use_wasm_null(),
                    )
                    .base
                    .ptr(),
                );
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
    sig: *const CanonicalSig,
    results: *mut vec<Val>,
    packer: *mut CWasmArgumentsPacker,
    store: *mut StoreImpl,
) {
    CWasmArgumentsPacker::reset(packer);
    let isolate = StoreImpl::i_isolate(store);
    rt::scoped!(DirectHandleVector<Object>, ref_values = DirectHandleVector::<Object>::new(isolate));
    let mut i: usize = 0;
    while i < Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) {
        let type_ = Signature::<CanonicalValueType>::get_return(sig as *const Signature<CanonicalValueType>, i);
        match type_.base.kind() {
            ValueKind::I32 => {
                rt::temp!(t, Val);
                *t.p() = Val::with_i(CWasmArgumentsPacker::pop::<i32>(packer));
                let a = t.live();
                Val::assign_move(vec::<Val>::index_mut(results, i), a);
            }
            ValueKind::I64 => {
                rt::temp!(t, Val);
                *t.p() = Val::with_i_isize(CWasmArgumentsPacker::pop::<isize>(packer));
                let a = t.live();
                Val::assign_move(vec::<Val>::index_mut(results, i), a);
            }
            ValueKind::F32 => {
                rt::temp!(t, Val);
                *t.p() = Val::with_z(CWasmArgumentsPacker::pop::<f32>(packer));
                let a = t.live();
                Val::assign_move(vec::<Val>::index_mut(results, i), a);
            }
            ValueKind::F64 => {
                rt::temp!(t, Val);
                *t.p() = Val::with_z_f64(CWasmArgumentsPacker::pop::<f64>(packer));
                let a = t.live();
                Val::assign_move(vec::<Val>::index_mut(results, i), a);
            }
            ValueKind::Ref | ValueKind::RefNull => {
                let raw = CWasmArgumentsPacker::pop::<usize>(packer);
                DirectHandleVector::<Object>::emplace_back::<TaggedObject>(
                    &raw mut ref_values,
                    TaggedObject::with_o(raw),
                    isolate,
                );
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
    if DirectHandleVector::<Object>::empty(&raw const ref_values) {
        return;
    }
    let mut ref_index: usize = 0;
    let mut i: usize = 0;
    while i < Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) {
        if Signature::<CanonicalValueType>::get_return(sig as *const Signature<CanonicalValueType>, i).base.is_ref() {
            // TODO(14034): Make sure this works for all heap types.
            {
                rt::temp!(t, unique_ptr<Ref, destroyer>);
                rt::temp!(t_2, Val);
                *t.p() = v8_ref_value_to_wasm(
                    store,
                    *DirectHandleVector::<Object>::index_mut(&raw mut ref_values, ref_index),
                );
                *t_2.p() = Val::with_r(t.live());
                let a = t_2.live();
                Val::assign_move(vec::<Val>::index_mut(results, i), a);
            }
            ref_index = ref_index.wrapping_add(1);
        }
        i += 1;
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn call_wasm_capi_function(
    data: Tagged<WasmCapiFunctionData>,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    rt::scoped!(
        CppGCManagedPtr<FuncData>,
        func_data = CppGCManaged::<FuncData>::ptr::<{ TypeIdForManaged::<FuncData>::VALUE as u32 }>(
            cast::<Tagged<CppGCManagedBase>, Tagged<CppGCManaged<FuncData>>, CppGCManaged<FuncData>, CppGCManagedBase>(
                WasmCapiFunctionData::embedder_data(data.arrow())
            )
            .arrow()
        )
    );
    if matches!((*CppGCManagedPtr::<FuncData>::arrow_mut(&raw mut func_data)).kind, FuncDataKind::Callback) {
        return rt::known((*CppGCManagedPtr::<FuncData>::arrow_mut(&raw mut func_data)).callback)(args, results);
    }
    rt::known(*(*CppGCManagedPtr::<FuncData>::arrow_mut(&raw mut func_data)).callback_with_env())(
        (*CppGCManagedPtr::<FuncData>::arrow_mut(&raw mut func_data)).env,
        args,
        results,
    )
}

pub unsafe fn get_proper_exception(
    isolate: *mut isolate::Isolate,
    maybe_exception: DirectHandle<Object>,
) -> DirectHandle<JSReceiver> {
    if is_js_receiver(maybe_exception.deref_object()) {
        return cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(maybe_exception);
    }
    if is_termination_exception_object(maybe_exception.deref_object()) {
        let mut string = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"TerminationException".as_ptr(),
            AllocationType::Young,
        ));
        return DirectHandle::from_handle_js_object(Factory::new_error_js_function_string_2(
            isolate::Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(isolate::Isolate::error_function(isolate)),
            string,
            DirectHandle::<Object>::new(),
        ));
    }
    let maybe_string = Object::to_string_object_direct_handle(isolate, maybe_exception);
    let mut string = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
        isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    if !maybe_string.to_handle(&raw mut string) {
        // If converting the {maybe_exception} to string threw another exception,
        // just give up and leave {string} as the empty string.
        isolate::Isolate::clear_exception(isolate);
    }
    // {new_error} cannot fail when its input is a plain String, so we always
    // get an Error object here.
    DirectHandle::from_handle(cast::<Handle<JSObject>, Handle<JSReceiver>, JSReceiver, JSObject>(
        Factory::new_error_js_function_string_2(
            isolate::Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(isolate::Isolate::error_function(isolate)),
            string,
            DirectHandle::<Object>::new(),
        ),
    ))
}

impl Func {
    pub unsafe fn call(
        this: *const Self,
        args: *const vec<Val>,
        results: *mut vec<Val>,
    ) -> unique_ptr<Trap, destroyer> {
        let func = impl_::<Self, RefImpl<Self, JSFunction>>(this);
        let store = RefImpl::<Self, JSFunction>::store(func);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(store)));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let raw_function_data = SharedFunctionInfo::get_trusted_data(
            JSFunction::shared(RefImpl::<Self, JSFunction>::v8_object(func).arrow().arrow().arrow()).arrow(),
            IsolateForSandbox::new::<isolate::Isolate>(isolate),
        );
        // WasmCapiFunctions can be called directly.
        let mut data = <Tagged<WasmCapiFunctionData>>::new();
        if try_cast_tagged_union::<
            Union<Smi, TrustedObject>,
            TaggedObject,
            Tagged<WasmCapiFunctionData>,
            WasmCapiFunctionData,
            CastTraitsWasmCapiFunctionData,
            (),
        >(raw_function_data, &raw mut data)
        {
            return call_wasm_capi_function(data, args, results);
        }
        let function_data = DirectHandle::<WasmExportedFunctionData>::with_object(
            sbx_cast_union::<
                Smi,
                TrustedObject,
                TaggedObject,
                WasmExportedFunctionData,
                CastTraitsWasmExportedFunctionData,
            >(raw_function_data),
            isolate,
        );
        let instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
            WasmExportedFunctionData::instance_data(function_data.arrow().arrow().arrow()),
            isolate,
        );
        let function_index = WasmExportedFunctionData::function_index(function_data.arrow().arrow().arrow());
        let module = WasmTrustedInstanceData::module(instance_data.arrow().arrow().arrow());
        // Caching {sig} would reduce overhead substantially.
        let sig = TypeCanonicalizer::lookup_function_signature(
            get_type_canonicalizer(),
            WasmModule::canonical_sig_id(
                module,
                (*vector::<WasmFunction, allocator<WasmFunction>>::index(
                    &raw const (*module).functions,
                    function_index as usize,
                ))
                .sig_index,
            ),
        );
        prepare_function_data(isolate, function_data, sig);
        let wrapper_code = DirectHandle::<Code>::with_object(
            WasmExportedFunctionData::c_wrapper_code(
                function_data.arrow().arrow().arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(isolate),
            ),
            isolate,
        );
        let call_target = WasmInternalFunction::call_target(
            WasmFunctionData::internal(function_data.arrow().arrow().arrow() as *const WasmFunctionData).arrow(),
        );
        rt::object!(
            packer = CWasmArgumentsPacker::construct(WasmExportedFunctionData::packed_args_size(
                function_data.arrow().arrow().arrow()
            ) as usize)
        );
        push_args(sig, args, packer, store);
        let object_ref: DirectHandle<Object>;
        if function_index < (*module).num_imported_functions as i32 {
            object_ref = direct_handle_tagged::<TaggedObject, Object>(
                WasmDispatchTableForImports::implicit_arg(
                    WasmTrustedInstanceData::dispatch_table_for_imports(instance_data.arrow().arrow().arrow()).arrow(),
                    function_index,
                ),
                isolate,
            );
            if is::<
                TaggedObject,
                CastTraitsImpl<WasmImportData>,
                Object,
                CastTraitsWasmImportData,
                (),
                false,
                (),
                CastTraitsWasmImportData,
                (),
                false,
                (),
                (),
                (),
                (),
            >(object_ref.deref_object())
            {
                let import_data = trusted_cast::<TaggedObject, Tagged<WasmImportData>, WasmImportData, Object>(
                    object_ref.deref_object(),
                );
                let jsfunc = cast::<
                    TaggedUnion<Union<JSReceiver, Undefined>>,
                    Tagged<JSFunction>,
                    JSFunction,
                    Union<JSReceiver, Undefined>,
                >(WasmImportData::callable(import_data.arrow()));
                let mut data = SharedFunctionInfo::get_trusted_data(
                    JSFunction::shared(jsfunc.arrow()).arrow(),
                    IsolateForSandbox::new::<isolate::Isolate>(isolate),
                );
                let mut trusted_data = <Tagged<WasmCapiFunctionData>>::new();
                if try_cast_tagged_union::<
                    Union<Smi, TrustedObject>,
                    TaggedObject,
                    Tagged<WasmCapiFunctionData>,
                    WasmCapiFunctionData,
                    CastTraitsWasmCapiFunctionData,
                    (),
                >(data, &raw mut trusted_data)
                {
                    return call_wasm_capi_function(trusted_data, args, results);
                }
                // TODO(jkummerow): Imported and then re-exported JavaScript functions
                // are not supported yet. If we support C-API + JavaScript, we'll need
                // to call those here.
                unimplemented!();
            } else {
                // A WasmFunction from another module.
            }
        } else {
            // TODO(42204563): Avoid crashing if the instance object is not available.
            check!(
                WasmTrustedInstanceData::has_instance_object(instance_data.arrow().arrow().arrow()),
                c"instance_data->has_instance_object()"
            );
            object_ref = DirectHandle::<Object>::from_direct_handle_wasm_instance_object(direct_handle_tagged::<
                Tagged<WasmInstanceObject>,
                WasmInstanceObject,
            >(
                WasmTrustedInstanceData::instance_object(instance_data.arrow().arrow().arrow()),
                isolate,
            ));
        }
        Execution::call_wasm(isolate, wrapper_code, call_target, object_ref, CWasmArgumentsPacker::argv(packer));
        if isolate::Isolate::has_exception(isolate) {
            let exception = DirectHandle::<Object>::with_object_object(isolate::Isolate::exception(isolate), isolate);
            isolate::Isolate::clear_exception(isolate);
            return RefImpl::<Trap, JSReceiver>::make_js_receiver(store, get_proper_exception(isolate, exception));
        }
        pop_args(sig, results, packer, store);
        unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FuncData {
    pub unsafe fn v8_callback(host_data_foreign: usize, argv: usize) -> usize {
        rt::scoped!(
            CppGCManagedPtr<Self>,
            self_ = CppGCManaged::<Self>::ptr::<{ TypeIdForManaged::<Self>::VALUE as u32 }>(
                cast::<TaggedObject, Tagged<CppGCManaged<Self>>, CppGCManaged<Self>, Object>(TaggedObject::with_o(
                    host_data_foreign
                ))
                .arrow()
            )
        );
        let store = impl_mut::<Store, StoreImpl>((*CppGCManagedPtr::<Self>::arrow_mut(&raw mut self_)).store);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(store)));
        let _scope = rt::scoped(HandleScope::new(isolate));
        isolate::Isolate::set_context(
            isolate,
            <Tagged<contexts::Context>>::from_tagged::<NativeContext>(
                Utils::open_direct_handle_context(Local::<Context>::deref(&StoreImpl::context(store))).deref(),
            ),
        );
        let param_types = FuncType::params((*CppGCManagedPtr::<Self>::arrow_mut(&raw mut self_)).type_.arrow());
        let result_types = FuncType::results((*CppGCManagedPtr::<Self>::arrow_mut(&raw mut self_)).type_.arrow());
        let num_param_types = vec::<unique_ptr<ValType, destroyer>>::size(param_types) as i32;
        let num_result_types = vec::<unique_ptr<ValType, destroyer>>::size(result_types) as i32;
        let mut params = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut params, num_param_types as usize);
        let _params = rt::guard(&raw mut params);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut results, num_result_types as usize);
        let _results = rt::guard(&raw mut results);
        rt::scoped!(DirectHandleVector<Object>, ref_params = DirectHandleVector::<Object>::new(isolate));
        let mut p = argv;
        for i in 0..num_param_types {
            match ValType::kind((*vec::<unique_ptr<ValType, destroyer>>::index(param_types, i as usize)).arrow()) {
                ValKind::I32 => {
                    {
                        rt::temp!(t, Val);
                        *t.p() = Val::with_i(read_unaligned_value::<i32>(p));
                        let a = t.live();
                        Val::assign_move(vec::<Val>::index_mut(&raw mut params, i as usize), a);
                    }
                    p = p.wrapping_add(4);
                }
                ValKind::I64 => {
                    {
                        rt::temp!(t, Val);
                        *t.p() = Val::with_i_isize(read_unaligned_value::<isize>(p));
                        let a = t.live();
                        Val::assign_move(vec::<Val>::index_mut(&raw mut params, i as usize), a);
                    }
                    p = p.wrapping_add(8);
                }
                ValKind::F32 => {
                    {
                        rt::temp!(t, Val);
                        *t.p() = Val::with_z(read_unaligned_value::<f32>(p));
                        let a = t.live();
                        Val::assign_move(vec::<Val>::index_mut(&raw mut params, i as usize), a);
                    }
                    p = p.wrapping_add(4);
                }
                ValKind::F64 => {
                    {
                        rt::temp!(t, Val);
                        *t.p() = Val::with_z_f64(read_unaligned_value::<f64>(p));
                        let a = t.live();
                        Val::assign_move(vec::<Val>::index_mut(&raw mut params, i as usize), a);
                    }
                    p = p.wrapping_add(8);
                }
                ValKind::EXTERNREF | ValKind::FUNCREF => {
                    let raw = read_unaligned_value::<usize>(p);
                    p = p.wrapping_add(size_of::<usize>());
                    DirectHandleVector::<Object>::emplace_back::<TaggedObject>(
                        &raw mut ref_params,
                        TaggedObject::with_o(raw),
                        isolate,
                    );
                }
            }
        }
        if !DirectHandleVector::<Object>::empty(&raw const ref_params) {
            let mut ref_index: usize = 0;
            for i in 0..num_param_types {
                if ValType::is_ref((*vec::<unique_ptr<ValType, destroyer>>::index(param_types, i as usize)).arrow()) {
                    {
                        rt::temp!(t, unique_ptr<Ref, destroyer>);
                        rt::temp!(t_2, Val);
                        *t.p() = v8_ref_value_to_wasm(
                            store,
                            *DirectHandleVector::<Object>::index_mut(&raw mut ref_params, ref_index),
                        );
                        *t_2.p() = Val::with_r(t.live());
                        let a = t_2.live();
                        Val::assign_move(vec::<Val>::index_mut(&raw mut params, i as usize), a);
                    }
                    ref_index = ref_index.wrapping_add(1);
                }
            }
        }
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = unique_ptr::<Trap, destroyer>::new());
        if matches!((*CppGCManagedPtr::<Self>::arrow_mut(&raw mut self_)).kind, FuncDataKind::CallbackWithEnv) {
            unique_ptr::<Trap, destroyer>::assign_move::<(), (), ()>(
                &raw mut trap,
                &mut rt::scoped(rt::known(*(*CppGCManagedPtr::<Self>::arrow_mut(&raw mut self_)).callback_with_env())(
                    (*CppGCManagedPtr::<Self>::arrow_mut(&raw mut self_)).env,
                    &raw const params,
                    &raw mut results,
                ))
                .0,
            );
        } else {
            unique_ptr::<Trap, destroyer>::assign_move::<(), (), ()>(
                &raw mut trap,
                &mut rt::scoped(rt::known((*CppGCManagedPtr::<Self>::arrow_mut(&raw mut self_)).callback)(
                    &raw const params,
                    &raw mut results,
                ))
                .0,
            );
        }
        if trap.to_bool() {
            isolate::Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    RefImpl::<Trap, JSReceiver>::v8_object(impl_mut::<Trap, RefImpl<Trap, JSReceiver>>(trap.get()))
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            let ex = isolate::Isolate::exception(isolate);
            isolate::Isolate::clear_exception(isolate);
            return ex.base.ptr();
        }
        let mut p = argv;
        for i in 0..num_result_types {
            match ValType::kind((*vec::<unique_ptr<ValType, destroyer>>::index(result_types, i as usize)).arrow()) {
                ValKind::I32 => {
                    write_unaligned_value::<i32>(p, Val::i32(vec::<Val>::index_mut(&raw mut results, i as usize)));
                    p = p.wrapping_add(4);
                }
                ValKind::I64 => {
                    write_unaligned_value::<isize>(p, Val::i64(vec::<Val>::index_mut(&raw mut results, i as usize)));
                    p = p.wrapping_add(8);
                }
                ValKind::F32 => {
                    write_unaligned_value::<f32>(p, Val::f32(vec::<Val>::index_mut(&raw mut results, i as usize)));
                    p = p.wrapping_add(4);
                }
                ValKind::F64 => {
                    write_unaligned_value::<f64>(p, Val::f64(vec::<Val>::index_mut(&raw mut results, i as usize)));
                    p = p.wrapping_add(8);
                }
                ValKind::EXTERNREF | ValKind::FUNCREF => {
                    let use_wasm_null = matches!(
                        ValType::kind(
                            (*vec::<unique_ptr<ValType, destroyer>>::index(result_types, i as usize)).arrow()
                        ),
                        ValKind::FUNCREF
                    );
                    write_unaligned_value::<usize>(
                        p,
                        wasm_ref_to_wasm_value(
                            isolate,
                            Val::ref_(vec::<Val>::index_mut(&raw mut results, i as usize)),
                            use_wasm_null,
                        )
                        .base
                        .ptr(),
                    );
                    p = p.wrapping_add(size_of::<usize>());
                }
            }
        }
        NULL_ADDRESS
    }
}

impl Global {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, RefImpl<Self, WasmGlobalObject>>(this);
        if !p.is_null() {
            RefImpl::<Self, WasmGlobalObject>::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(Global as Destroy: destroy(this: *mut Self) = Self::destroy);

impl Global {
    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        RefImpl::<Self, WasmGlobalObject>::copy(impl_::<Self, RefImpl<Self, WasmGlobalObject>>(this))
    }

    pub unsafe fn make(
        store_abs: *mut Store,
        type_: *const GlobalType,
        val: *const Val,
    ) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<Store, StoreImpl>(store_abs);
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(store)));
        let isolate = StoreImpl::i_isolate(store);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        check_and_handle_interrupts(isolate);
        let i_type = wasm_val_kind_to_v8(ValType::kind(GlobalType::content(type_)));
        let is_mutable = matches!(GlobalType::mutability(type_), Mutability::VAR);
        let offset: i32 = 0;
        let obj = WasmGlobalObject::make(
            isolate,
            DirectHandle::<WasmTrustedInstanceData>::new(),
            MaybeDirectHandle::<Union<ByteArray, FixedArray>>::new(),
            i_type,
            offset,
            is_mutable,
            MaybeDirectHandle::<Map>::new(),
        )
        .to_handle_checked();
        let mut global = RefImpl::<Self, WasmGlobalObject>::make(store, obj);
        let _global = rt::guard(&raw mut global);
        Self::set(global.arrow(), val);
        core::mem::forget(_global);
        global
    }

    pub unsafe fn type_(this: *const Self) -> unique_ptr<GlobalType, destroyer> {
        let v8_global =
            RefImpl::<Self, WasmGlobalObject>::v8_object(impl_::<Self, RefImpl<Self, WasmGlobalObject>>(this));
        let kind = v8_value_type_to_wasm_value_type(WasmGlobalObject::unsafe_type(v8_global.arrow().arrow().arrow()));
        let mutability: Mutability = if WasmGlobalObject::is_mutable(v8_global.arrow().arrow().arrow()) != 0 {
            Mutability::VAR
        } else {
            Mutability::CONST
        };
        GlobalType::make(&mut rt::scoped(ValType::make(kind)).0, mutability)
    }

    pub unsafe fn get(ret: *mut Val, this: *const Self) {
        let isolate = RefImpl::<Self, WasmGlobalObject>::isolate(impl_::<Self, RefImpl<Self, WasmGlobalObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let v8_global =
            RefImpl::<Self, WasmGlobalObject>::v8_object(impl_::<Self, RefImpl<Self, WasmGlobalObject>>(this));
        match WasmGlobalObject::unsafe_type(v8_global.arrow().arrow().arrow()).base.kind() {
            ValueKind::I32 => {
                *ret = Val::with_i(WasmGlobalObject::get_i32(v8_global.arrow().arrow().arrow()));
            }
            ValueKind::I64 => {
                *ret = Val::with_i_isize(WasmGlobalObject::get_i64(v8_global.arrow().arrow().arrow()));
            }
            ValueKind::F32 => {
                *ret = Val::with_z(WasmGlobalObject::get_f32(v8_global.arrow().arrow().arrow()));
            }
            ValueKind::F64 => {
                *ret = Val::with_z_f64(WasmGlobalObject::get_f64(v8_global.arrow().arrow().arrow()));
            }
            ValueKind::Ref | ValueKind::RefNull => {
                // TODO(14034): Handle types other than funcref and externref if needed.
                let store =
                    RefImpl::<Self, WasmGlobalObject>::store(impl_::<Self, RefImpl<Self, WasmGlobalObject>>(this));
                let _scope = rt::scoped(HandleScope::new(StoreImpl::i_isolate(store)));
                *ret = {
                    Val::with_r(
                        &mut rt::scoped(v8_ref_value_to_wasm(
                            store,
                            WasmGlobalObject::get_ref(v8_global.arrow().arrow().arrow()),
                        ))
                        .0,
                    )
                };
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

    pub unsafe fn set(this: *mut Self, val: *const Val) {
        let _isolate_scope =
            rt::scoped(IsolateScope::new(StoreImpl::isolate(RefImpl::<Self, WasmGlobalObject>::store(impl_mut::<
                Self,
                RefImpl<Self, WasmGlobalObject>,
            >(
                this
            )))));
        let v8_global =
            RefImpl::<Self, WasmGlobalObject>::v8_object(impl_mut::<Self, RefImpl<Self, WasmGlobalObject>>(this));
        match Val::kind(val) {
            ValKind::I32 => {
                WasmGlobalObject::set_i32(v8_global.arrow().arrow().arrow(), Val::i32(val));
            }
            ValKind::I64 => {
                WasmGlobalObject::set_i64(v8_global.arrow().arrow().arrow(), Val::i64(val));
            }
            ValKind::F32 => {
                WasmGlobalObject::set_f32(v8_global.arrow().arrow().arrow(), Val::f32(val));
            }
            ValKind::F64 => {
                WasmGlobalObject::set_f64(v8_global.arrow().arrow().arrow(), Val::f64(val));
            }
            ValKind::EXTERNREF | ValKind::FUNCREF => {
                let isolate = StoreImpl::i_isolate(RefImpl::<Self, WasmGlobalObject>::store(impl_mut::<
                    Self,
                    RefImpl<Self, WasmGlobalObject>,
                >(this)));
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                let internal = DirectHandle::<Object>::with_object_object(
                    wasm_ref_to_wasm_value(
                        isolate,
                        Val::ref_(val),
                        WasmGlobalObject::unsafe_type(v8_global.arrow().arrow().arrow()).base.use_wasm_null(),
                    ),
                    isolate,
                );
                WasmGlobalObject::set_ref(v8_global.arrow().arrow().arrow(), internal);
            }
        }
    }
}

impl Table {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, RefImpl<Self, WasmTableObject>>(this);
        if !p.is_null() {
            RefImpl::<Self, WasmTableObject>::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(Table as Destroy: destroy(this: *mut Self) = Self::destroy);

impl Table {
    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        RefImpl::<Self, WasmTableObject>::copy(impl_::<Self, RefImpl<Self, WasmTableObject>>(this))
    }

    pub unsafe fn make(
        store_abs: *mut Store,
        type_: *const TableType,
        ref_: *const Ref,
    ) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<Store, StoreImpl>(store_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(store)));
        let _scope = rt::scoped(HandleScope::new(isolate));
        check_and_handle_interrupts(isolate);
        // Get "element".
        let i_type: ValueType;
        let canonical_type: CanonicalValueType;
        match ValType::kind(TableType::element(type_)) {
            ValKind::FUNCREF => {
                i_type = WASM_FUNC_REF.base.to_value_type();
                canonical_type = WASM_FUNC_REF.base.to_canonical_value_type();
            }
            ValKind::EXTERNREF => {
                // See Engine::make().
                i_type = WASM_EXTERN_REF.base.to_value_type();
                canonical_type = WASM_EXTERN_REF.base.to_canonical_value_type();
            }
            _ => {
                unreachable!();
            }
        }
        let limits = TableType::limits(type_);
        let minimum = (*limits).min;
        if minimum > max_table_init_entries() {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let maximum = (*limits).max;
        let mut has_maximum = false;
        if maximum != Limits::new(0, u32::MAX).max {
            has_maximum = true;
            if maximum < minimum {
                return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            if maximum > max_table_init_entries() {
                return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
        }
        let initial_value = DirectHandle::<Object>::with_object_object(
            wasm_ref_to_wasm_value(isolate, ref_, i_type.base.use_wasm_null()),
            isolate,
        );
        let table_obj = WasmTableObject::make(
            isolate,
            DirectHandle::<WasmTrustedInstanceData>::new(),
            i_type,
            canonical_type,
            minimum,
            has_maximum,
            maximum as usize,
            initial_value,
            AddressType::I32,
            std::ptr::null_mut::<DirectHandle<WasmDispatchTable>>(),
            MaybeDirectHandle::<Map>::new(),
        );
        RefImpl::<Self, WasmTableObject>::make(store, table_obj)
    }

    pub unsafe fn type_(this: *const Self) -> unique_ptr<TableType, destroyer> {
        let table = RefImpl::<Self, WasmTableObject>::v8_object(impl_::<Self, RefImpl<Self, WasmTableObject>>(this));
        let min = WasmTableObject::current_length(table.arrow().arrow().arrow()) as u32;
        // Note: The C-API is not updated for memory64 yet; limits use uint32_t. Thus
        // truncate the actual declared maximum to kMaxUint32.
        let max = (MAX_UINT32 as usize).min(optional::<usize>::value_or_move_usize(
            &mut WasmTableObject::maximum_length_u64(table.arrow().arrow().arrow()),
            MAX_UINT32_STATIC.p(),
        )) as u32;
        let mut kind = ValKind::I32;
        match WasmTableObject::unsafe_type(table.arrow().arrow().arrow()).base.raw_bit_field() {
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
        TableType::make(&mut rt::scoped(ValType::make(kind)).0, Limits::new(min, max))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get(this: *const Self, index: u32) -> unique_ptr<Ref, destroyer> {
        let isolate = RefImpl::<Self, WasmTableObject>::isolate(impl_::<Self, RefImpl<Self, WasmTableObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let table = RefImpl::<Self, WasmTableObject>::v8_object(impl_::<Self, RefImpl<Self, WasmTableObject>>(this));
        if index >= WasmTableObject::current_length(table.arrow().arrow().arrow()) as u32 {
            return unique_ptr::new();
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let result = WasmTableObject::get(isolate, table, index);
        v8_ref_value_to_wasm(
            RefImpl::<Self, WasmTableObject>::store(impl_::<Self, RefImpl<Self, WasmTableObject>>(this)),
            result,
        )
    }

    pub unsafe fn set(this: *mut Self, index: u32, ref_: *const Ref) -> bool {
        let isolate = RefImpl::<Self, WasmTableObject>::isolate(impl_mut::<Self, RefImpl<Self, WasmTableObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let table = RefImpl::<Self, WasmTableObject>::v8_object(impl_mut::<Self, RefImpl<Self, WasmTableObject>>(this));
        if index >= WasmTableObject::current_length(table.arrow().arrow().arrow()) as u32 {
            return false;
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let obj_as_wasm = DirectHandle::<Object>::with_object_object(
            wasm_ref_to_wasm_value(
                isolate,
                ref_,
                WasmTableObject::unsafe_type(table.arrow().arrow().arrow()).base.use_wasm_null(),
            ),
            isolate,
        );
        let dispatch_table = DirectHandle::<WasmDispatchTable>::with_object(
            WasmTableObject::trusted_dispatch_table(
                table.arrow().arrow().arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(isolate),
            ),
            isolate,
        );
        WasmTableObject::set(isolate, table, dispatch_table, index, obj_as_wasm);
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn size(this: *const Self) -> u32 {
        let isolate = RefImpl::<Self, WasmTableObject>::isolate(impl_::<Self, RefImpl<Self, WasmTableObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        WasmTableObject::current_length(
            RefImpl::<Self, WasmTableObject>::v8_object(impl_::<Self, RefImpl<Self, WasmTableObject>>(this))
                .arrow()
                .arrow()
                .arrow(),
        ) as u32
    }

    pub unsafe fn grow(this: *mut Self, delta: u32, ref_: *const Ref) -> bool {
        let isolate = RefImpl::<Self, WasmTableObject>::isolate(impl_mut::<Self, RefImpl<Self, WasmTableObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let table = RefImpl::<Self, WasmTableObject>::v8_object(impl_mut::<Self, RefImpl<Self, WasmTableObject>>(this));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let obj_as_wasm = DirectHandle::<Object>::with_object_object(
            wasm_ref_to_wasm_value(
                isolate,
                ref_,
                WasmTableObject::unsafe_type(table.arrow().arrow().arrow()).base.use_wasm_null(),
            ),
            isolate,
        );
        let dispatch_table = DirectHandle::<WasmDispatchTable>::with_object(
            WasmTableObject::trusted_dispatch_table(
                table.arrow().arrow().arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(isolate),
            ),
            isolate,
        );
        let result = WasmTableObject::grow(isolate, table, dispatch_table, delta, obj_as_wasm);
        result >= 0
    }
}

impl Memory {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, RefImpl<Self, WasmMemoryObject>>(this);
        if !p.is_null() {
            RefImpl::<Self, WasmMemoryObject>::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(Memory as Destroy: destroy(this: *mut Self) = Self::destroy);

impl Memory {
    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        RefImpl::<Self, WasmMemoryObject>::copy(impl_::<Self, RefImpl<Self, WasmMemoryObject>>(this))
    }

    pub unsafe fn make(store_abs: *mut Store, type_: *const MemoryType) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<Store, StoreImpl>(store_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(store)));
        let _scope = rt::scoped(HandleScope::new(isolate));
        check_and_handle_interrupts(isolate);
        let limits = MemoryType::limits(type_);
        let minimum = (*limits).min;
        // The max_mem_pages limit is only spec'ed for JS embeddings, so we'll
        // directly use the maximum pages limit here.
        if minimum as usize > SPEC_MAX_MEMORY32_PAGES {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let maximum = (*limits).max;
        if maximum != Limits::new(0, u32::MAX).max {
            if maximum < minimum {
                return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            if maximum as usize > SPEC_MAX_MEMORY32_PAGES {
                return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
        }
        // TODO(wasm+): Support shared memory and memory64.
        let shared = SharedFlag::new(false);
        let address_type = AddressType::I32;
        let mut memory_obj = DirectHandle::<WasmMemoryObject>::new();
        if !WasmMemoryObject::make_i32(
            isolate,
            minimum as i32,
            maximum as i32,
            shared,
            address_type,
            MaybeDirectHandle::<Map>::new(),
        )
        .to_handle(&raw mut memory_obj)
        {
            return unique_ptr::new();
        }
        RefImpl::<Self, WasmMemoryObject>::make(store, memory_obj)
    }

    pub unsafe fn type_(this: *const Self) -> unique_ptr<MemoryType, destroyer> {
        let isolate = RefImpl::<Self, WasmMemoryObject>::isolate(impl_::<Self, RefImpl<Self, WasmMemoryObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let memory = RefImpl::<Self, WasmMemoryObject>::v8_object(impl_::<Self, RefImpl<Self, WasmMemoryObject>>(this));
        let min = (BackingStore::byte_length(
            CppGCManagedPtr::<BackingStore>::arrow_mut(
                &mut rt::scoped(WasmMemoryObject::backing_store(memory.arrow().arrow().arrow())).0,
            ),
            MEMORY_ORDER_RELAXED,
        ) / WASM_PAGE_SIZE) as u32;
        let max: u32 = if WasmMemoryObject::has_maximum_pages(memory.arrow().arrow().arrow()) {
            WasmMemoryObject::maximum_pages(memory.arrow().arrow().arrow()) as u32
        } else {
            0xFFFFFFFF
        };
        MemoryType::make(Limits::new(min, max))
    }

    pub unsafe fn data(this: *const Self) -> *mut i8 {
        let isolate = RefImpl::<Self, WasmMemoryObject>::isolate(impl_::<Self, RefImpl<Self, WasmMemoryObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        BackingStore::buffer_start(CppGCManagedPtr::<BackingStore>::arrow_mut(
            &mut rt::scoped(WasmMemoryObject::backing_store(
                RefImpl::<Self, WasmMemoryObject>::v8_object(impl_::<Self, RefImpl<Self, WasmMemoryObject>>(this))
                    .arrow()
                    .arrow()
                    .arrow(),
            ))
            .0,
        )) as *mut i8
    }

    pub unsafe fn data_size(this: *const Self) -> usize {
        let isolate = RefImpl::<Self, WasmMemoryObject>::isolate(impl_::<Self, RefImpl<Self, WasmMemoryObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        BackingStore::byte_length(
            CppGCManagedPtr::<BackingStore>::arrow_mut(
                &mut rt::scoped(WasmMemoryObject::backing_store(
                    RefImpl::<Self, WasmMemoryObject>::v8_object(impl_::<Self, RefImpl<Self, WasmMemoryObject>>(this))
                        .arrow()
                        .arrow()
                        .arrow(),
                ))
                .0,
            ),
            MEMORY_ORDER_RELAXED,
        )
    }

    pub unsafe fn size(this: *const Self) -> u32 {
        let isolate = RefImpl::<Self, WasmMemoryObject>::isolate(impl_::<Self, RefImpl<Self, WasmMemoryObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        (BackingStore::byte_length(
            CppGCManagedPtr::<BackingStore>::arrow_mut(
                &mut rt::scoped(WasmMemoryObject::backing_store(
                    RefImpl::<Self, WasmMemoryObject>::v8_object(impl_::<Self, RefImpl<Self, WasmMemoryObject>>(this))
                        .arrow()
                        .arrow()
                        .arrow(),
                ))
                .0,
            ),
            MEMORY_ORDER_RELAXED,
        ) / WASM_PAGE_SIZE) as u32
    }

    pub unsafe fn grow(this: *mut Self, delta: u32) -> bool {
        let isolate =
            RefImpl::<Self, WasmMemoryObject>::isolate(impl_mut::<Self, RefImpl<Self, WasmMemoryObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let memory =
            RefImpl::<Self, WasmMemoryObject>::v8_object(impl_mut::<Self, RefImpl<Self, WasmMemoryObject>>(this));
        let old = WasmMemoryObject::grow(isolate, memory, delta, GrowMode::GrowBy);
        old != -1
    }
}

impl Instance {
    pub unsafe fn destroy(this: *mut Self) {
        let p = impl_mut::<Self, RefImpl<Self, WasmInstanceObject>>(this);
        if !p.is_null() {
            RefImpl::<Self, WasmInstanceObject>::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
}

rt::forward!(Instance as Destroy: destroy(this: *mut Self) = Self::destroy);

impl Instance {
    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, destroyer> {
        RefImpl::<Self, WasmInstanceObject>::copy(impl_::<Self, RefImpl<Self, WasmInstanceObject>>(this))
    }

    pub unsafe fn make(
        store_abs: *mut Store,
        module_abs: *const Module,
        imports: *const vec<*mut Extern>,
        trap: *mut unique_ptr<Trap, destroyer>,
    ) -> unique_ptr<Self, destroyer> {
        let store = impl_mut::<Store, StoreImpl>(store_abs);
        let module = impl_::<Module, RefImpl<Module, WasmModuleObject>>(module_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(store)));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        check_and_handle_interrupts(isolate);
        if !trap.is_null() {
            unique_ptr::<Trap, destroyer>::assign_mutrtcvoid(trap, std::ptr::null_mut::<rt::c_void>());
        }
        rt::object!(vec<unique_ptr<ImportType, destroyer>>, import_types = Module::imports(module_abs));
        let imports_obj = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            isolate::Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(isolate::Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut i: usize = 0;
        while i < vec::<unique_ptr<ImportType, destroyer>>::size(import_types) {
            {
                let type_ = (*vec::<unique_ptr<ImportType, destroyer>>::index_mut(import_types, i)).get();
                let module_str = vec_to_string(isolate, ImportType::module(type_));
                let name_str = vec_to_string(isolate, ImportType::name(type_));
                rt::local!(
                    module_it = LookupIterator::construct(
                        isolate,
                        DirectHandle::<JSAny>::from_direct_handle_js_object(imports_obj),
                        DirectHandle::<name::Name>::from_direct_handle(module_str),
                        LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                    )
                );
                let module_obj: DirectHandle<JSObject>;
                if Maybe::<bool>::to_checked(&JSReceiver::has_property(module_it)) {
                    module_obj =
                        DirectHandle::<JSObject>::from_handle(
                            cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(
                                Object::get_property(module_it, false).to_handle_checked(),
                            ),
                        );
                } else {
                    module_obj = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
                        isolate::Isolate::factory(isolate),
                        DirectHandle::<JSFunction>::from_handle(isolate::Isolate::object_function(isolate)),
                        AllocationType::Young,
                        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                    ));
                    ignore(Object::set_property_isolate(
                        isolate,
                        DirectHandle::<JSAny>::from_direct_handle_js_object(imports_obj),
                        DirectHandle::<name::Name>::from_direct_handle(module_str),
                        DirectHandle::<Object>::from_direct_handle_js_object(module_obj),
                        StoreOrigin::MaybeKeyed,
                        nothing_should_throw(),
                    ));
                }
                ignore(Object::set_property_isolate(
                    isolate,
                    DirectHandle::<JSAny>::from_direct_handle_js_object(module_obj),
                    DirectHandle::<name::Name>::from_direct_handle(name_str),
                    DirectHandle::<Object>::from_direct_handle_js_receiver(RefImpl::<Extern, JSReceiver>::v8_object(
                        impl_mut::<Extern, RefImpl<Extern, JSReceiver>>(*vec::<*mut Extern>::index_2(imports, i)),
                    )),
                    StoreOrigin::MaybeKeyed,
                    nothing_should_throw(),
                ));
            }
            i += 1;
        }
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"instantiation".as_ptr()));
        let instance_obj = WasmEngine::sync_instantiate(
            get_wasm_engine(),
            isolate,
            &raw mut thrower,
            RefImpl::<Module, WasmModuleObject>::v8_object(module),
            MaybeDirectHandle::<JSReceiver>::from_direct_handle_js_object(imports_obj),
            MaybeDirectHandle::<Map>::new(),
        );
        if !trap.is_null() {
            if ErrorThrower::error(&raw const thrower) {
                unique_ptr::<Trap, destroyer>::assign_move::<(), (), ()>(
                    trap,
                    &mut rt::scoped(RefImpl::<Trap, JSReceiver>::make_js_receiver(
                        store,
                        get_proper_exception(
                            isolate,
                            DirectHandle::<Object>::from_direct_handle_js_object(ErrorThrower::reify(&raw mut thrower)),
                        ),
                    ))
                    .0,
                );
                return unique_ptr::new();
            } else if isolate::Isolate::has_exception(isolate) {
                let maybe_exception =
                    DirectHandle::<Object>::with_object_object(isolate::Isolate::exception(isolate), isolate);
                unique_ptr::<Trap, destroyer>::assign_move::<(), (), ()>(
                    trap,
                    &mut rt::scoped(RefImpl::<Trap, JSReceiver>::make_js_receiver(
                        store,
                        get_proper_exception(isolate, maybe_exception),
                    ))
                    .0,
                );
                isolate::Isolate::clear_exception(isolate);
                return unique_ptr::new();
            }
        } else if instance_obj.is_null() {
            // If no {trap} output is specified, silently swallow all errors.
            ErrorThrower::reset(&raw mut thrower);
            isolate::Isolate::clear_exception(isolate);
            return unique_ptr::new();
        }
        RefImpl::<Self, WasmInstanceObject>::make(store, instance_obj.to_handle_checked())
    }
}

pub unsafe fn get_instance(
    store: *mut StoreImpl,
    instance: DirectHandle<WasmInstanceObject>,
) -> unique_ptr<Instance, destroyer> {
    RefImpl::<Instance, WasmInstanceObject>::make(store, instance)
}

impl Instance {
    pub unsafe fn exports(ret: *mut vec<unique_ptr<Extern, destroyer>>, this: *const Self) {
        let instance = impl_::<Self, RefImpl<Self, WasmInstanceObject>>(this);
        let store = RefImpl::<Self, WasmInstanceObject>::store(instance);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(store)));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        check_and_handle_interrupts(isolate);
        let instance_obj = RefImpl::<Self, WasmInstanceObject>::v8_object(instance);
        let module_obj = DirectHandle::<WasmModuleObject>::with_object(
            WasmInstanceObject::module_object(instance_obj.arrow().arrow().arrow()),
            isolate,
        );
        let exports_obj = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSObject>, Tagged<JSObject>, JSObject, JSObject>(WasmInstanceObject::exports_object(
                instance_obj.arrow().arrow().arrow(),
            )),
            isolate,
        );
        rt::object!(vec<unique_ptr<ExportType, destroyer>>, export_types = exports_impl(module_obj));
        let mut exports = rt::room!(vec<unique_ptr<Extern, destroyer>>);
        vec::<unique_ptr<Extern, destroyer>>::make_uninitialized(
            &raw mut exports,
            vec::<unique_ptr<ExportType, destroyer>>::size(export_types),
        );
        let _exports = rt::guard(&raw mut exports);
        if !vec::<unique_ptr<Extern, destroyer>>::to_bool(&raw const exports) {
            vec::<unique_ptr<Extern, destroyer>>::invalid(ret);
            return;
        }
        let mut i: usize = 0;
        while i < vec::<unique_ptr<ExportType, destroyer>>::size(export_types) {
            let name =
                ExportType::name((*vec::<unique_ptr<ExportType, destroyer>>::index_mut(export_types, i)).arrow());
            let name_str = vec_to_string(isolate, name);
            let obj = DirectHandle::<Object>::from_handle(
                Object::get_property_isolate(
                    isolate,
                    DirectHandle::<JSAny>::from_direct_handle_js_object(exports_obj),
                    DirectHandle::<name::Name>::from_direct_handle(name_str),
                )
                .to_handle_checked(),
            );
            let type_ =
                ExportType::type_((*vec::<unique_ptr<ExportType, destroyer>>::index_mut(export_types, i)).arrow());
            match ExternType::kind(type_) {
                ExternKind::FUNC => {
                    rt::temp!(t, unique_ptr<Func, destroyer>);
                    *t.p() = RefImpl::<Func, JSFunction>::make(
                        store,
                        DirectHandle::<JSFunction>::from_direct_handle_wasm_external_function(cast::<
                            DirectHandle<Object>,
                            DirectHandle<WasmExternalFunction>,
                            WasmExternalFunction,
                            Object,
                        >(
                            obj
                        )),
                    );
                    let a = t.live();
                    unique_ptr::<Extern, destroyer>::assign::<Func, destroyer>(
                        vec::<unique_ptr<Extern, destroyer>>::index_mut(&raw mut exports, i),
                        a,
                    );
                }
                ExternKind::GLOBAL => {
                    rt::temp!(t, unique_ptr<Global, destroyer>);
                    *t.p() = RefImpl::<Global, WasmGlobalObject>::make(
                        store,
                        cast::<DirectHandle<Object>, DirectHandle<WasmGlobalObject>, WasmGlobalObject, Object>(obj),
                    );
                    let a = t.live();
                    unique_ptr::<Extern, destroyer>::assign::<Global, destroyer>(
                        vec::<unique_ptr<Extern, destroyer>>::index_mut(&raw mut exports, i),
                        a,
                    );
                }
                ExternKind::TABLE => {
                    rt::temp!(t, unique_ptr<Table, destroyer>);
                    *t.p() = RefImpl::<Table, WasmTableObject>::make(
                        store,
                        cast::<DirectHandle<Object>, DirectHandle<WasmTableObject>, WasmTableObject, Object>(obj),
                    );
                    let a = t.live();
                    unique_ptr::<Extern, destroyer>::assign::<Table, destroyer>(
                        vec::<unique_ptr<Extern, destroyer>>::index_mut(&raw mut exports, i),
                        a,
                    );
                }
                ExternKind::MEMORY => {
                    rt::temp!(t, unique_ptr<Memory, destroyer>);
                    *t.p() = RefImpl::<Memory, WasmMemoryObject>::make(
                        store,
                        cast::<DirectHandle<Object>, DirectHandle<WasmMemoryObject>, WasmMemoryObject, Object>(obj),
                    );
                    let a = t.live();
                    unique_ptr::<Extern, destroyer>::assign::<Memory, destroyer>(
                        vec::<unique_ptr<Extern, destroyer>>::index_mut(&raw mut exports, i),
                        a,
                    );
                }
            }
            i += 1;
        }
        *ret = vec::<unique_ptr<Extern, destroyer>>::new_move(&raw mut exports);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct borrowed_vec {
    pub it: Name,
}

impl borrowed_vec {
    #[inline]
    pub unsafe fn new(v: *mut Name) -> Self { Self { it: Name::new_move(v) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Name::release(&raw mut (*this).it);
        Name::destroy_2(&raw mut (*this).it);
    }
}

impl rt::Destroy for borrowed_vec {
    #[inline(always)]
    unsafe fn destroy(this: *mut borrowed_vec) { borrowed_vec::destroy(this) }
}

// Byte vectors

#[inline]
pub unsafe fn adopt_byte_vec(ret: *mut Name, v: *mut wasm_byte_vec_t) {
    // Byte vectors

    Name::adopt(ret, (*v).size, reveal_byte_vec((*v).data));
}

#[inline]
pub unsafe fn borrow_byte_vec(ret: *mut borrowed_vec, v: *const wasm_byte_vec_t) {
    // Byte vectors

    *ret = {
        rt::temp!(t, Name);
        Name::adopt(t.p(), (*v).size, reveal_byte_vec((*v).data));
        borrowed_vec::new(t.live())
    };
}

#[inline]
pub unsafe fn hide_byte_vec_name(v: *const Name) -> *const wasm_byte_vec_t {
    // Byte vectors

    v as *const wasm_byte_vec_t
}

#[inline]
pub unsafe fn hide_byte_vec(v: *mut i8) -> *mut i8 {
    // Byte vectors

    v
}

#[inline]
pub unsafe fn release_byte_vec(v: *mut Name) -> wasm_byte_vec_t {
    // Byte vectors

    let v2 = wasm_byte_vec_t { size: Name::size(v), data: hide_byte_vec(Name::release(v)) };
    v2
}

#[inline]
pub unsafe fn reveal_byte_vec(v: *mut i8) -> *mut i8 {
    // Byte vectors

    v
}

#[unsafe(export_name = "wasm_byte_vec_copy")]
pub unsafe extern "C" fn wasm_byte_vec_copy_c(p0: *mut wasm_byte_vec_t, p1: *const wasm_byte_vec_t) {
    wasm_byte_vec_copy(p0, p1)
}

pub unsafe fn wasm_byte_vec_copy(out: *mut wasm_byte_vec_t, v: *const wasm_byte_vec_t) {
    // Byte vectors

    wasm_byte_vec_new(out, (*v).size, (*v).data);
}

#[unsafe(export_name = "wasm_byte_vec_delete")]
pub unsafe extern "C" fn wasm_byte_vec_delete_c(p0: *mut wasm_byte_vec_t) { wasm_byte_vec_delete(p0) }

pub unsafe fn wasm_byte_vec_delete(v: *mut wasm_byte_vec_t) {
    // Byte vectors

    {
        rt::temp!(t, Name);
        adopt_byte_vec(t.p(), v);
        t.live();
    }
}

#[unsafe(export_name = "wasm_byte_vec_new")]
pub unsafe extern "C" fn wasm_byte_vec_new_c(p0: *mut wasm_byte_vec_t, p1: usize, p2: *const i8) {
    wasm_byte_vec_new(p0, p1, p2)
}

pub unsafe fn wasm_byte_vec_new(out: *mut wasm_byte_vec_t, size: usize, data: *const i8) {
    // Byte vectors

    let mut v2 = rt::room!(Name);
    Name::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    if Name::size(&raw const v2) != 0 {
        rt::memcpy(Name::get_mut(&raw mut v2) as *mut rt::c_void, data as *const rt::c_void, size * size_of::<i8>());
    }
    *out = release_byte_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_byte_vec_new_empty")]
pub unsafe extern "C" fn wasm_byte_vec_new_empty_c(p0: *mut wasm_byte_vec_t) { wasm_byte_vec_new_empty(p0) }

pub unsafe fn wasm_byte_vec_new_empty(out: *mut wasm_byte_vec_t) {
    // Byte vectors

    wasm_byte_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_byte_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_byte_vec_new_uninitialized_c(p0: *mut wasm_byte_vec_t, p1: usize) {
    wasm_byte_vec_new_uninitialized(p0, p1)
}

pub unsafe fn wasm_byte_vec_new_uninitialized(out: *mut wasm_byte_vec_t, size: usize) {
    // Byte vectors

    {
        rt::temp!(t, Name);
        Name::make_uninitialized(t.p(), size);
        *out = release_byte_vec(t.live());
    }
}

// Byte vectors
const _: () = assert!(size_of::<wasm_byte_vec_t>() == size_of::<Name>(), "C/C++ incompatibility");

//
// Runtime Environment

// Configuration

#[inline]
pub unsafe fn adopt_config(x: *mut wasm_config_t) -> unique_ptr<Config, destroyer> {
    //
    // Runtime Environment

    // Configuration

    unique_ptr::<Config, destroyer>::from_unique_ptr::<wasm_config_t>(&mut rt::scoped(make_own::<wasm_config_t>(x)).0)
}

#[inline]
pub unsafe fn hide_config(x: *mut Config) -> *mut wasm_config_t {
    //
    // Runtime Environment

    // Configuration

    x as *mut wasm_config_t
}

#[inline]
pub unsafe fn release_config(x: *mut unique_ptr<Config, destroyer>) -> *mut wasm_config_t {
    //
    // Runtime Environment

    // Configuration

    hide_config(unique_ptr::<Config, destroyer>::release(x))
}

#[unsafe(export_name = "wasm_config_delete")]
pub unsafe extern "C" fn wasm_config_delete_c(p0: *mut wasm_config_t) { wasm_config_delete(p0) }

pub unsafe fn wasm_config_delete(x: *mut wasm_config_t) {
    //
    // Runtime Environment

    // Configuration

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_config_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_config_new")]
pub unsafe extern "C" fn wasm_config_new_c() -> *mut wasm_config_t { wasm_config_new() }

pub unsafe fn wasm_config_new() -> *mut wasm_config_t { release_config(&mut rt::scoped(Config::make()).0) }

// Engine

#[inline]
pub unsafe fn hide_engine(x: *mut Engine) -> *mut wasm_engine_t {
    // Engine

    x as *mut wasm_engine_t
}

#[inline]
pub unsafe fn release_engine(x: *mut unique_ptr<Engine, destroyer>) -> *mut wasm_engine_t {
    // Engine

    hide_engine(unique_ptr::<Engine, destroyer>::release(x))
}

#[unsafe(export_name = "wasm_engine_delete")]
pub unsafe extern "C" fn wasm_engine_delete_c(p0: *mut wasm_engine_t) { wasm_engine_delete(p0) }

pub unsafe fn wasm_engine_delete(x: *mut wasm_engine_t) {
    // Engine

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_engine_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_engine_new")]
pub unsafe extern "C" fn wasm_engine_new_c() -> *mut wasm_engine_t { wasm_engine_new() }

pub unsafe fn wasm_engine_new() -> *mut wasm_engine_t {
    release_engine(&mut rt::scoped(Engine::make(&mut rt::scoped(Config::make()).0)).0)
}

#[unsafe(export_name = "wasm_engine_new_with_config")]
pub unsafe extern "C" fn wasm_engine_new_with_config_c(p0: *mut wasm_config_t) -> *mut wasm_engine_t {
    wasm_engine_new_with_config(p0)
}

pub unsafe fn wasm_engine_new_with_config(config: *mut wasm_config_t) -> *mut wasm_engine_t {
    release_engine(&mut rt::scoped(Engine::make(&mut rt::scoped(adopt_config(config)).0)).0)
}

// Stores

#[inline]
pub unsafe fn hide_store(x: *mut Store) -> *mut wasm_store_t {
    // Stores

    x as *mut wasm_store_t
}

#[inline]
pub unsafe fn release_store(x: *mut unique_ptr<Store, destroyer>) -> *mut wasm_store_t {
    // Stores

    hide_store(unique_ptr::<Store, destroyer>::release(x))
}

#[unsafe(export_name = "wasm_store_delete")]
pub unsafe extern "C" fn wasm_store_delete_c(p0: *mut wasm_store_t) { wasm_store_delete(p0) }

pub unsafe fn wasm_store_delete(x: *mut wasm_store_t) {
    // Stores

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_store_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_store_new")]
pub unsafe extern "C" fn wasm_store_new_c(p0: *mut wasm_engine_t) -> *mut wasm_store_t { wasm_store_new(p0) }

pub unsafe fn wasm_store_new(engine: *mut wasm_engine_t) -> *mut wasm_store_t {
    release_store(&mut rt::scoped(Store::make(engine as *mut Engine)).0)
}

#[inline]
pub unsafe fn hide_mutability(mutability: Mutability) -> u8 { mutability as u8 }

#[inline]
pub unsafe fn reveal_mutability(mutability: u8) -> Mutability { Mutability::from_raw(mutability) }

#[inline]
pub unsafe fn hide_limits(limits: *const Limits) -> *const wasm_limits_t { limits as *const wasm_limits_t }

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
pub unsafe fn adopt_valtype(x: *mut wasm_valtype_t) -> unique_ptr<ValType, destroyer> {
    // Value Types

    unique_ptr::<ValType, destroyer>::from_unique_ptr::<wasm_valtype_t>(
        &mut rt::scoped(make_own::<wasm_valtype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_valtype_vec(ret: *mut vec<unique_ptr<ValType, destroyer>>, v: *mut wasm_valtype_vec_t) {
    // Value Types

    vec::<unique_ptr<ValType, destroyer>>::adopt(ret, (*v).size, reveal_valtype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_valtype(x: *const ValType) -> *const wasm_valtype_t {
    // Value Types

    x as *const wasm_valtype_t
}

#[inline]
pub unsafe fn hide_valtype_mut(x: *mut ValType) -> *mut wasm_valtype_t {
    // Value Types

    x as *mut wasm_valtype_t
}

#[inline]
pub unsafe fn hide_valtype_vec_vec(v: *const vec<unique_ptr<ValType, destroyer>>) -> *const wasm_valtype_vec_t {
    // Value Types

    v as *const wasm_valtype_vec_t
}

#[inline]
pub unsafe fn hide_valtype_vec(v: *mut unique_ptr<ValType, destroyer>) -> *mut *mut wasm_valtype_t {
    // Value Types

    v as *mut *mut wasm_valtype_t
}

#[inline]
pub unsafe fn release_valtype(x: *mut unique_ptr<ValType, destroyer>) -> *mut wasm_valtype_t {
    // Value Types

    hide_valtype_mut(unique_ptr::<ValType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_valtype_vec(v: *mut vec<unique_ptr<ValType, destroyer>>) -> wasm_valtype_vec_t {
    // Value Types

    let v2 = wasm_valtype_vec_t {
        size: vec::<unique_ptr<ValType, destroyer>>::size(v),
        data: hide_valtype_vec(vec::<unique_ptr<ValType, destroyer>>::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_valtype_vec(v: *mut *mut wasm_valtype_t) -> *mut unique_ptr<ValType, destroyer> {
    // Value Types

    v as *mut unique_ptr<ValType, destroyer>
}

#[unsafe(export_name = "wasm_valtype_copy")]
pub unsafe extern "C" fn wasm_valtype_copy_c(p0: *const wasm_valtype_t) -> *mut wasm_valtype_t { wasm_valtype_copy(p0) }

pub unsafe fn wasm_valtype_copy(t: *const wasm_valtype_t) -> *mut wasm_valtype_t {
    // Value Types

    release_valtype(&mut rt::scoped(ValType::copy(t as *const ValType)).0)
}

#[unsafe(export_name = "wasm_valtype_delete")]
pub unsafe extern "C" fn wasm_valtype_delete_c(p0: *mut wasm_valtype_t) { wasm_valtype_delete(p0) }

pub unsafe fn wasm_valtype_delete(x: *mut wasm_valtype_t) {
    // Value Types

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_valtype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_valtype_vec_copy")]
pub unsafe extern "C" fn wasm_valtype_vec_copy_c(p0: *mut wasm_valtype_vec_t, p1: *const wasm_valtype_vec_t) {
    wasm_valtype_vec_copy(p0, p1)
}

pub unsafe fn wasm_valtype_vec_copy(out: *mut wasm_valtype_vec_t, v: *const wasm_valtype_vec_t) {
    // Value Types

    let mut v2 = rt::room!(vec<unique_ptr<ValType, destroyer>>);
    vec::<unique_ptr<ValType, destroyer>>::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<ValType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<ValType, destroyer>);
            *t.p() = adopt_valtype(wasm_valtype_copy(*(*v).data.add(i)));
            let a = t.live();
            unique_ptr::<ValType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<ValType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_valtype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_valtype_vec_delete")]
pub unsafe extern "C" fn wasm_valtype_vec_delete_c(p0: *mut wasm_valtype_vec_t) { wasm_valtype_vec_delete(p0) }

pub unsafe fn wasm_valtype_vec_delete(v: *mut wasm_valtype_vec_t) {
    // Value Types

    {
        rt::temp!(t, vec<unique_ptr<ValType, destroyer>>);
        adopt_valtype_vec(t.p(), v);
        t.live();
    }
}

#[unsafe(export_name = "wasm_valtype_vec_new")]
pub unsafe extern "C" fn wasm_valtype_vec_new_c(
    p0: *mut wasm_valtype_vec_t,
    p1: usize,
    p2: *const *mut wasm_valtype_t,
) {
    wasm_valtype_vec_new(p0, p1, p2)
}

pub unsafe fn wasm_valtype_vec_new(out: *mut wasm_valtype_vec_t, size: usize, data: *const *mut wasm_valtype_t) {
    // Value Types

    let mut v2 = rt::room!(vec<unique_ptr<ValType, destroyer>>);
    vec::<unique_ptr<ValType, destroyer>>::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<ValType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<ValType, destroyer>);
            *t.p() = adopt_valtype(*data.add(i));
            let a = t.live();
            unique_ptr::<ValType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<ValType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_valtype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_valtype_vec_new_empty")]
pub unsafe extern "C" fn wasm_valtype_vec_new_empty_c(p0: *mut wasm_valtype_vec_t) { wasm_valtype_vec_new_empty(p0) }

pub unsafe fn wasm_valtype_vec_new_empty(out: *mut wasm_valtype_vec_t) {
    // Value Types

    wasm_valtype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_valtype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_valtype_vec_new_uninitialized_c(p0: *mut wasm_valtype_vec_t, p1: usize) {
    wasm_valtype_vec_new_uninitialized(p0, p1)
}

pub unsafe fn wasm_valtype_vec_new_uninitialized(out: *mut wasm_valtype_vec_t, size: usize) {
    // Value Types

    {
        rt::temp!(t, vec<unique_ptr<ValType, destroyer>>);
        vec::<unique_ptr<ValType, destroyer>>::make_uninitialized(t.p(), size);
        *out = release_valtype_vec(t.live());
    }
}

#[unsafe(export_name = "wasm_valtype_new")]
pub unsafe extern "C" fn wasm_valtype_new_c(p0: u8) -> *mut wasm_valtype_t { wasm_valtype_new(p0) }

pub unsafe fn wasm_valtype_new(k: u8) -> *mut wasm_valtype_t {
    release_valtype(&mut rt::scoped(ValType::make(reveal_valkind(k))).0)
}

#[unsafe(export_name = "wasm_valtype_kind")]
pub unsafe extern "C" fn wasm_valtype_kind_c(p0: *const wasm_valtype_t) -> u8 { wasm_valtype_kind(p0) }

pub unsafe fn wasm_valtype_kind(t: *const wasm_valtype_t) -> u8 { hide_valkind(ValType::kind(t as *const ValType)) }

// Function Types

#[inline]
pub unsafe fn adopt_functype(x: *mut wasm_functype_t) -> unique_ptr<FuncType, destroyer> {
    // Function Types

    unique_ptr::<FuncType, destroyer>::from_unique_ptr::<wasm_functype_t>(
        &mut rt::scoped(make_own::<wasm_functype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_functype_vec(ret: *mut vec<unique_ptr<FuncType, destroyer>>, v: *mut wasm_functype_vec_t) {
    // Function Types

    vec::<unique_ptr<FuncType, destroyer>>::adopt(ret, (*v).size, reveal_functype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_functype(x: *const FuncType) -> *const wasm_functype_t {
    // Function Types

    x as *const wasm_functype_t
}

#[inline]
pub unsafe fn hide_functype_mut(x: *mut FuncType) -> *mut wasm_functype_t {
    // Function Types

    x as *mut wasm_functype_t
}

#[inline]
pub unsafe fn hide_functype_vec(v: *mut unique_ptr<FuncType, destroyer>) -> *mut *mut wasm_functype_t {
    // Function Types

    v as *mut *mut wasm_functype_t
}

#[inline]
pub unsafe fn release_functype(x: *mut unique_ptr<FuncType, destroyer>) -> *mut wasm_functype_t {
    // Function Types

    hide_functype_mut(unique_ptr::<FuncType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_functype_vec(v: *mut vec<unique_ptr<FuncType, destroyer>>) -> wasm_functype_vec_t {
    // Function Types

    let v2 = wasm_functype_vec_t {
        size: vec::<unique_ptr<FuncType, destroyer>>::size(v),
        data: hide_functype_vec(vec::<unique_ptr<FuncType, destroyer>>::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_functype_vec(v: *mut *mut wasm_functype_t) -> *mut unique_ptr<FuncType, destroyer> {
    // Function Types

    v as *mut unique_ptr<FuncType, destroyer>
}

#[unsafe(export_name = "wasm_functype_copy")]
pub unsafe extern "C" fn wasm_functype_copy_c(p0: *const wasm_functype_t) -> *mut wasm_functype_t {
    wasm_functype_copy(p0)
}

pub unsafe fn wasm_functype_copy(t: *const wasm_functype_t) -> *mut wasm_functype_t {
    // Function Types

    release_functype(&mut rt::scoped(FuncType::copy(t as *const FuncType)).0)
}

#[unsafe(export_name = "wasm_functype_delete")]
pub unsafe extern "C" fn wasm_functype_delete_c(p0: *mut wasm_functype_t) { wasm_functype_delete(p0) }

pub unsafe fn wasm_functype_delete(x: *mut wasm_functype_t) {
    // Function Types

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_functype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_functype_vec_copy")]
pub unsafe extern "C" fn wasm_functype_vec_copy_c(p0: *mut wasm_functype_vec_t, p1: *const wasm_functype_vec_t) {
    wasm_functype_vec_copy(p0, p1)
}

pub unsafe fn wasm_functype_vec_copy(out: *mut wasm_functype_vec_t, v: *const wasm_functype_vec_t) {
    // Function Types

    let mut v2 = rt::room!(vec<unique_ptr<FuncType, destroyer>>);
    vec::<unique_ptr<FuncType, destroyer>>::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<FuncType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<FuncType, destroyer>);
            *t.p() = adopt_functype(wasm_functype_copy(*(*v).data.add(i)));
            let a = t.live();
            unique_ptr::<FuncType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<FuncType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_functype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_functype_vec_delete")]
pub unsafe extern "C" fn wasm_functype_vec_delete_c(p0: *mut wasm_functype_vec_t) { wasm_functype_vec_delete(p0) }

pub unsafe fn wasm_functype_vec_delete(v: *mut wasm_functype_vec_t) {
    // Function Types

    {
        rt::temp!(t, vec<unique_ptr<FuncType, destroyer>>);
        adopt_functype_vec(t.p(), v);
        t.live();
    }
}

#[unsafe(export_name = "wasm_functype_vec_new")]
pub unsafe extern "C" fn wasm_functype_vec_new_c(
    p0: *mut wasm_functype_vec_t,
    p1: usize,
    p2: *const *mut wasm_functype_t,
) {
    wasm_functype_vec_new(p0, p1, p2)
}

pub unsafe fn wasm_functype_vec_new(out: *mut wasm_functype_vec_t, size: usize, data: *const *mut wasm_functype_t) {
    // Function Types

    let mut v2 = rt::room!(vec<unique_ptr<FuncType, destroyer>>);
    vec::<unique_ptr<FuncType, destroyer>>::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<FuncType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<FuncType, destroyer>);
            *t.p() = adopt_functype(*data.add(i));
            let a = t.live();
            unique_ptr::<FuncType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<FuncType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_functype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_functype_vec_new_empty")]
pub unsafe extern "C" fn wasm_functype_vec_new_empty_c(p0: *mut wasm_functype_vec_t) { wasm_functype_vec_new_empty(p0) }

pub unsafe fn wasm_functype_vec_new_empty(out: *mut wasm_functype_vec_t) {
    // Function Types

    wasm_functype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_functype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_functype_vec_new_uninitialized_c(p0: *mut wasm_functype_vec_t, p1: usize) {
    wasm_functype_vec_new_uninitialized(p0, p1)
}

pub unsafe fn wasm_functype_vec_new_uninitialized(out: *mut wasm_functype_vec_t, size: usize) {
    // Function Types

    {
        rt::temp!(t, vec<unique_ptr<FuncType, destroyer>>);
        vec::<unique_ptr<FuncType, destroyer>>::make_uninitialized(t.p(), size);
        *out = release_functype_vec(t.live());
    }
}

#[unsafe(export_name = "wasm_functype_new")]
pub unsafe extern "C" fn wasm_functype_new_c(
    p0: *mut wasm_valtype_vec_t,
    p1: *mut wasm_valtype_vec_t,
) -> *mut wasm_functype_t {
    wasm_functype_new(p0, p1)
}

pub unsafe fn wasm_functype_new(
    params: *mut wasm_valtype_vec_t,
    results: *mut wasm_valtype_vec_t,
) -> *mut wasm_functype_t {
    rt::temp!(t, vec<unique_ptr<ValType, destroyer>>);
    rt::temp!(t_2, vec<unique_ptr<ValType, destroyer>>);
    rt::temp!(t_3, unique_ptr<FuncType, destroyer>);
    adopt_valtype_vec(t.p(), params);
    *t_3.p() = FuncType::make(t.live(), {
        adopt_valtype_vec(t_2.p(), results);
        t_2.live()
    });
    release_functype(t_3.live())
}

#[unsafe(export_name = "wasm_functype_params")]
pub unsafe extern "C" fn wasm_functype_params_c(p0: *const wasm_functype_t) -> *const wasm_valtype_vec_t {
    wasm_functype_params(p0)
}

pub unsafe fn wasm_functype_params(ft: *const wasm_functype_t) -> *const wasm_valtype_vec_t {
    hide_valtype_vec_vec(FuncType::params(ft as *const FuncType))
}

#[unsafe(export_name = "wasm_functype_results")]
pub unsafe extern "C" fn wasm_functype_results_c(p0: *const wasm_functype_t) -> *const wasm_valtype_vec_t {
    wasm_functype_results(p0)
}

pub unsafe fn wasm_functype_results(ft: *const wasm_functype_t) -> *const wasm_valtype_vec_t {
    hide_valtype_vec_vec(FuncType::results(ft as *const FuncType))
}

// Global Types

#[inline]
pub unsafe fn adopt_globaltype(x: *mut wasm_globaltype_t) -> unique_ptr<GlobalType, destroyer> {
    // Global Types

    unique_ptr::<GlobalType, destroyer>::from_unique_ptr::<wasm_globaltype_t>(
        &mut rt::scoped(make_own::<wasm_globaltype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_globaltype_vec(ret: *mut vec<unique_ptr<GlobalType, destroyer>>, v: *mut wasm_globaltype_vec_t) {
    // Global Types

    vec::<unique_ptr<GlobalType, destroyer>>::adopt(ret, (*v).size, reveal_globaltype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_globaltype(x: *const GlobalType) -> *const wasm_globaltype_t {
    // Global Types

    x as *const wasm_globaltype_t
}

#[inline]
pub unsafe fn hide_globaltype_mut(x: *mut GlobalType) -> *mut wasm_globaltype_t {
    // Global Types

    x as *mut wasm_globaltype_t
}

#[inline]
pub unsafe fn hide_globaltype_vec(v: *mut unique_ptr<GlobalType, destroyer>) -> *mut *mut wasm_globaltype_t {
    // Global Types

    v as *mut *mut wasm_globaltype_t
}

#[inline]
pub unsafe fn release_globaltype(x: *mut unique_ptr<GlobalType, destroyer>) -> *mut wasm_globaltype_t {
    // Global Types

    hide_globaltype_mut(unique_ptr::<GlobalType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_globaltype_vec(v: *mut vec<unique_ptr<GlobalType, destroyer>>) -> wasm_globaltype_vec_t {
    // Global Types

    let v2 = wasm_globaltype_vec_t {
        size: vec::<unique_ptr<GlobalType, destroyer>>::size(v),
        data: hide_globaltype_vec(vec::<unique_ptr<GlobalType, destroyer>>::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_globaltype_vec(v: *mut *mut wasm_globaltype_t) -> *mut unique_ptr<GlobalType, destroyer> {
    // Global Types

    v as *mut unique_ptr<GlobalType, destroyer>
}

#[unsafe(export_name = "wasm_globaltype_copy")]
pub unsafe extern "C" fn wasm_globaltype_copy_c(p0: *const wasm_globaltype_t) -> *mut wasm_globaltype_t {
    wasm_globaltype_copy(p0)
}

pub unsafe fn wasm_globaltype_copy(t: *const wasm_globaltype_t) -> *mut wasm_globaltype_t {
    // Global Types

    release_globaltype(&mut rt::scoped(GlobalType::copy(t as *const GlobalType)).0)
}

#[unsafe(export_name = "wasm_globaltype_delete")]
pub unsafe extern "C" fn wasm_globaltype_delete_c(p0: *mut wasm_globaltype_t) { wasm_globaltype_delete(p0) }

pub unsafe fn wasm_globaltype_delete(x: *mut wasm_globaltype_t) {
    // Global Types

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_globaltype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_globaltype_vec_copy")]
pub unsafe extern "C" fn wasm_globaltype_vec_copy_c(p0: *mut wasm_globaltype_vec_t, p1: *const wasm_globaltype_vec_t) {
    wasm_globaltype_vec_copy(p0, p1)
}

pub unsafe fn wasm_globaltype_vec_copy(out: *mut wasm_globaltype_vec_t, v: *const wasm_globaltype_vec_t) {
    // Global Types

    let mut v2 = rt::room!(vec<unique_ptr<GlobalType, destroyer>>);
    vec::<unique_ptr<GlobalType, destroyer>>::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<GlobalType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<GlobalType, destroyer>);
            *t.p() = adopt_globaltype(wasm_globaltype_copy(*(*v).data.add(i)));
            let a = t.live();
            unique_ptr::<GlobalType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<GlobalType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_globaltype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_globaltype_vec_delete")]
pub unsafe extern "C" fn wasm_globaltype_vec_delete_c(p0: *mut wasm_globaltype_vec_t) { wasm_globaltype_vec_delete(p0) }

pub unsafe fn wasm_globaltype_vec_delete(v: *mut wasm_globaltype_vec_t) {
    // Global Types

    {
        rt::temp!(t, vec<unique_ptr<GlobalType, destroyer>>);
        adopt_globaltype_vec(t.p(), v);
        t.live();
    }
}

#[unsafe(export_name = "wasm_globaltype_vec_new")]
pub unsafe extern "C" fn wasm_globaltype_vec_new_c(
    p0: *mut wasm_globaltype_vec_t,
    p1: usize,
    p2: *const *mut wasm_globaltype_t,
) {
    wasm_globaltype_vec_new(p0, p1, p2)
}

pub unsafe fn wasm_globaltype_vec_new(
    out: *mut wasm_globaltype_vec_t,
    size: usize,
    data: *const *mut wasm_globaltype_t,
) {
    // Global Types

    let mut v2 = rt::room!(vec<unique_ptr<GlobalType, destroyer>>);
    vec::<unique_ptr<GlobalType, destroyer>>::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<GlobalType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<GlobalType, destroyer>);
            *t.p() = adopt_globaltype(*data.add(i));
            let a = t.live();
            unique_ptr::<GlobalType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<GlobalType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_globaltype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_globaltype_vec_new_empty")]
pub unsafe extern "C" fn wasm_globaltype_vec_new_empty_c(p0: *mut wasm_globaltype_vec_t) {
    wasm_globaltype_vec_new_empty(p0)
}

pub unsafe fn wasm_globaltype_vec_new_empty(out: *mut wasm_globaltype_vec_t) {
    // Global Types

    wasm_globaltype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_globaltype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_globaltype_vec_new_uninitialized_c(p0: *mut wasm_globaltype_vec_t, p1: usize) {
    wasm_globaltype_vec_new_uninitialized(p0, p1)
}

pub unsafe fn wasm_globaltype_vec_new_uninitialized(out: *mut wasm_globaltype_vec_t, size: usize) {
    // Global Types

    {
        rt::temp!(t, vec<unique_ptr<GlobalType, destroyer>>);
        vec::<unique_ptr<GlobalType, destroyer>>::make_uninitialized(t.p(), size);
        *out = release_globaltype_vec(t.live());
    }
}

#[unsafe(export_name = "wasm_globaltype_new")]
pub unsafe extern "C" fn wasm_globaltype_new_c(p0: *mut wasm_valtype_t, p1: u8) -> *mut wasm_globaltype_t {
    wasm_globaltype_new(p0, p1)
}

pub unsafe fn wasm_globaltype_new(content: *mut wasm_valtype_t, mutability: u8) -> *mut wasm_globaltype_t {
    release_globaltype(
        &mut rt::scoped(GlobalType::make(&mut rt::scoped(adopt_valtype(content)).0, reveal_mutability(mutability))).0,
    )
}

#[unsafe(export_name = "wasm_globaltype_content")]
pub unsafe extern "C" fn wasm_globaltype_content_c(p0: *const wasm_globaltype_t) -> *const wasm_valtype_t {
    wasm_globaltype_content(p0)
}

pub unsafe fn wasm_globaltype_content(gt: *const wasm_globaltype_t) -> *const wasm_valtype_t {
    hide_valtype(GlobalType::content(gt as *const GlobalType))
}

#[unsafe(export_name = "wasm_globaltype_mutability")]
pub unsafe extern "C" fn wasm_globaltype_mutability_c(p0: *const wasm_globaltype_t) -> u8 {
    wasm_globaltype_mutability(p0)
}

pub unsafe fn wasm_globaltype_mutability(gt: *const wasm_globaltype_t) -> u8 {
    hide_mutability(GlobalType::mutability(gt as *const GlobalType))
}

// Table Types

#[inline]
pub unsafe fn adopt_tabletype(x: *mut wasm_tabletype_t) -> unique_ptr<TableType, destroyer> {
    // Table Types

    unique_ptr::<TableType, destroyer>::from_unique_ptr::<wasm_tabletype_t>(
        &mut rt::scoped(make_own::<wasm_tabletype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_tabletype_vec(ret: *mut vec<unique_ptr<TableType, destroyer>>, v: *mut wasm_tabletype_vec_t) {
    // Table Types

    vec::<unique_ptr<TableType, destroyer>>::adopt(ret, (*v).size, reveal_tabletype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_tabletype(x: *const TableType) -> *const wasm_tabletype_t {
    // Table Types

    x as *const wasm_tabletype_t
}

#[inline]
pub unsafe fn hide_tabletype_mut(x: *mut TableType) -> *mut wasm_tabletype_t {
    // Table Types

    x as *mut wasm_tabletype_t
}

#[inline]
pub unsafe fn hide_tabletype_vec(v: *mut unique_ptr<TableType, destroyer>) -> *mut *mut wasm_tabletype_t {
    // Table Types

    v as *mut *mut wasm_tabletype_t
}

#[inline]
pub unsafe fn release_tabletype(x: *mut unique_ptr<TableType, destroyer>) -> *mut wasm_tabletype_t {
    // Table Types

    hide_tabletype_mut(unique_ptr::<TableType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_tabletype_vec(v: *mut vec<unique_ptr<TableType, destroyer>>) -> wasm_tabletype_vec_t {
    // Table Types

    let v2 = wasm_tabletype_vec_t {
        size: vec::<unique_ptr<TableType, destroyer>>::size(v),
        data: hide_tabletype_vec(vec::<unique_ptr<TableType, destroyer>>::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_tabletype_vec(v: *mut *mut wasm_tabletype_t) -> *mut unique_ptr<TableType, destroyer> {
    // Table Types

    v as *mut unique_ptr<TableType, destroyer>
}

#[unsafe(export_name = "wasm_tabletype_copy")]
pub unsafe extern "C" fn wasm_tabletype_copy_c(p0: *const wasm_tabletype_t) -> *mut wasm_tabletype_t {
    wasm_tabletype_copy(p0)
}

pub unsafe fn wasm_tabletype_copy(t: *const wasm_tabletype_t) -> *mut wasm_tabletype_t {
    // Table Types

    release_tabletype(&mut rt::scoped(TableType::copy(t as *const TableType)).0)
}

#[unsafe(export_name = "wasm_tabletype_delete")]
pub unsafe extern "C" fn wasm_tabletype_delete_c(p0: *mut wasm_tabletype_t) { wasm_tabletype_delete(p0) }

pub unsafe fn wasm_tabletype_delete(x: *mut wasm_tabletype_t) {
    // Table Types

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_tabletype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_tabletype_vec_copy")]
pub unsafe extern "C" fn wasm_tabletype_vec_copy_c(p0: *mut wasm_tabletype_vec_t, p1: *const wasm_tabletype_vec_t) {
    wasm_tabletype_vec_copy(p0, p1)
}

pub unsafe fn wasm_tabletype_vec_copy(out: *mut wasm_tabletype_vec_t, v: *const wasm_tabletype_vec_t) {
    // Table Types

    let mut v2 = rt::room!(vec<unique_ptr<TableType, destroyer>>);
    vec::<unique_ptr<TableType, destroyer>>::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<TableType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<TableType, destroyer>);
            *t.p() = adopt_tabletype(wasm_tabletype_copy(*(*v).data.add(i)));
            let a = t.live();
            unique_ptr::<TableType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<TableType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_tabletype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_tabletype_vec_delete")]
pub unsafe extern "C" fn wasm_tabletype_vec_delete_c(p0: *mut wasm_tabletype_vec_t) { wasm_tabletype_vec_delete(p0) }

pub unsafe fn wasm_tabletype_vec_delete(v: *mut wasm_tabletype_vec_t) {
    // Table Types

    {
        rt::temp!(t, vec<unique_ptr<TableType, destroyer>>);
        adopt_tabletype_vec(t.p(), v);
        t.live();
    }
}

#[unsafe(export_name = "wasm_tabletype_vec_new")]
pub unsafe extern "C" fn wasm_tabletype_vec_new_c(
    p0: *mut wasm_tabletype_vec_t,
    p1: usize,
    p2: *const *mut wasm_tabletype_t,
) {
    wasm_tabletype_vec_new(p0, p1, p2)
}

pub unsafe fn wasm_tabletype_vec_new(out: *mut wasm_tabletype_vec_t, size: usize, data: *const *mut wasm_tabletype_t) {
    // Table Types

    let mut v2 = rt::room!(vec<unique_ptr<TableType, destroyer>>);
    vec::<unique_ptr<TableType, destroyer>>::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<TableType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<TableType, destroyer>);
            *t.p() = adopt_tabletype(*data.add(i));
            let a = t.live();
            unique_ptr::<TableType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<TableType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_tabletype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_tabletype_vec_new_empty")]
pub unsafe extern "C" fn wasm_tabletype_vec_new_empty_c(p0: *mut wasm_tabletype_vec_t) {
    wasm_tabletype_vec_new_empty(p0)
}

pub unsafe fn wasm_tabletype_vec_new_empty(out: *mut wasm_tabletype_vec_t) {
    // Table Types

    wasm_tabletype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_tabletype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_tabletype_vec_new_uninitialized_c(p0: *mut wasm_tabletype_vec_t, p1: usize) {
    wasm_tabletype_vec_new_uninitialized(p0, p1)
}

pub unsafe fn wasm_tabletype_vec_new_uninitialized(out: *mut wasm_tabletype_vec_t, size: usize) {
    // Table Types

    {
        rt::temp!(t, vec<unique_ptr<TableType, destroyer>>);
        vec::<unique_ptr<TableType, destroyer>>::make_uninitialized(t.p(), size);
        *out = release_tabletype_vec(t.live());
    }
}

#[unsafe(export_name = "wasm_tabletype_new")]
pub unsafe extern "C" fn wasm_tabletype_new_c(
    p0: *mut wasm_valtype_t,
    p1: *const wasm_limits_t,
) -> *mut wasm_tabletype_t {
    wasm_tabletype_new(p0, p1)
}

pub unsafe fn wasm_tabletype_new(element: *mut wasm_valtype_t, limits: *const wasm_limits_t) -> *mut wasm_tabletype_t {
    release_tabletype(
        &mut rt::scoped(TableType::make(&mut rt::scoped(adopt_valtype(element)).0, reveal_limits(*limits))).0,
    )
}

#[unsafe(export_name = "wasm_tabletype_element")]
pub unsafe extern "C" fn wasm_tabletype_element_c(p0: *const wasm_tabletype_t) -> *const wasm_valtype_t {
    wasm_tabletype_element(p0)
}

pub unsafe fn wasm_tabletype_element(tt: *const wasm_tabletype_t) -> *const wasm_valtype_t {
    hide_valtype(TableType::element(tt as *const TableType))
}

#[unsafe(export_name = "wasm_tabletype_limits")]
pub unsafe extern "C" fn wasm_tabletype_limits_c(p0: *const wasm_tabletype_t) -> *const wasm_limits_t {
    wasm_tabletype_limits(p0)
}

pub unsafe fn wasm_tabletype_limits(tt: *const wasm_tabletype_t) -> *const wasm_limits_t {
    hide_limits(TableType::limits(tt as *const TableType))
}

// Memory Types

#[inline]
pub unsafe fn adopt_memorytype(x: *mut wasm_memorytype_t) -> unique_ptr<MemoryType, destroyer> {
    // Memory Types

    unique_ptr::<MemoryType, destroyer>::from_unique_ptr::<wasm_memorytype_t>(
        &mut rt::scoped(make_own::<wasm_memorytype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_memorytype_vec(ret: *mut vec<unique_ptr<MemoryType, destroyer>>, v: *mut wasm_memorytype_vec_t) {
    // Memory Types

    vec::<unique_ptr<MemoryType, destroyer>>::adopt(ret, (*v).size, reveal_memorytype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_memorytype(x: *const MemoryType) -> *const wasm_memorytype_t {
    // Memory Types

    x as *const wasm_memorytype_t
}

#[inline]
pub unsafe fn hide_memorytype_mut(x: *mut MemoryType) -> *mut wasm_memorytype_t {
    // Memory Types

    x as *mut wasm_memorytype_t
}

#[inline]
pub unsafe fn hide_memorytype_vec(v: *mut unique_ptr<MemoryType, destroyer>) -> *mut *mut wasm_memorytype_t {
    // Memory Types

    v as *mut *mut wasm_memorytype_t
}

#[inline]
pub unsafe fn release_memorytype(x: *mut unique_ptr<MemoryType, destroyer>) -> *mut wasm_memorytype_t {
    // Memory Types

    hide_memorytype_mut(unique_ptr::<MemoryType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_memorytype_vec(v: *mut vec<unique_ptr<MemoryType, destroyer>>) -> wasm_memorytype_vec_t {
    // Memory Types

    let v2 = wasm_memorytype_vec_t {
        size: vec::<unique_ptr<MemoryType, destroyer>>::size(v),
        data: hide_memorytype_vec(vec::<unique_ptr<MemoryType, destroyer>>::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_memorytype_vec(v: *mut *mut wasm_memorytype_t) -> *mut unique_ptr<MemoryType, destroyer> {
    // Memory Types

    v as *mut unique_ptr<MemoryType, destroyer>
}

#[unsafe(export_name = "wasm_memorytype_copy")]
pub unsafe extern "C" fn wasm_memorytype_copy_c(p0: *const wasm_memorytype_t) -> *mut wasm_memorytype_t {
    wasm_memorytype_copy(p0)
}

pub unsafe fn wasm_memorytype_copy(t: *const wasm_memorytype_t) -> *mut wasm_memorytype_t {
    // Memory Types

    release_memorytype(&mut rt::scoped(MemoryType::copy(t as *const MemoryType)).0)
}

#[unsafe(export_name = "wasm_memorytype_delete")]
pub unsafe extern "C" fn wasm_memorytype_delete_c(p0: *mut wasm_memorytype_t) { wasm_memorytype_delete(p0) }

pub unsafe fn wasm_memorytype_delete(x: *mut wasm_memorytype_t) {
    // Memory Types

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_memorytype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_memorytype_vec_copy")]
pub unsafe extern "C" fn wasm_memorytype_vec_copy_c(p0: *mut wasm_memorytype_vec_t, p1: *const wasm_memorytype_vec_t) {
    wasm_memorytype_vec_copy(p0, p1)
}

pub unsafe fn wasm_memorytype_vec_copy(out: *mut wasm_memorytype_vec_t, v: *const wasm_memorytype_vec_t) {
    // Memory Types

    let mut v2 = rt::room!(vec<unique_ptr<MemoryType, destroyer>>);
    vec::<unique_ptr<MemoryType, destroyer>>::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<MemoryType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<MemoryType, destroyer>);
            *t.p() = adopt_memorytype(wasm_memorytype_copy(*(*v).data.add(i)));
            let a = t.live();
            unique_ptr::<MemoryType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<MemoryType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_memorytype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_memorytype_vec_delete")]
pub unsafe extern "C" fn wasm_memorytype_vec_delete_c(p0: *mut wasm_memorytype_vec_t) { wasm_memorytype_vec_delete(p0) }

pub unsafe fn wasm_memorytype_vec_delete(v: *mut wasm_memorytype_vec_t) {
    // Memory Types

    {
        rt::temp!(t, vec<unique_ptr<MemoryType, destroyer>>);
        adopt_memorytype_vec(t.p(), v);
        t.live();
    }
}

#[unsafe(export_name = "wasm_memorytype_vec_new")]
pub unsafe extern "C" fn wasm_memorytype_vec_new_c(
    p0: *mut wasm_memorytype_vec_t,
    p1: usize,
    p2: *const *mut wasm_memorytype_t,
) {
    wasm_memorytype_vec_new(p0, p1, p2)
}

pub unsafe fn wasm_memorytype_vec_new(
    out: *mut wasm_memorytype_vec_t,
    size: usize,
    data: *const *mut wasm_memorytype_t,
) {
    // Memory Types

    let mut v2 = rt::room!(vec<unique_ptr<MemoryType, destroyer>>);
    vec::<unique_ptr<MemoryType, destroyer>>::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<MemoryType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<MemoryType, destroyer>);
            *t.p() = adopt_memorytype(*data.add(i));
            let a = t.live();
            unique_ptr::<MemoryType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<MemoryType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_memorytype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_memorytype_vec_new_empty")]
pub unsafe extern "C" fn wasm_memorytype_vec_new_empty_c(p0: *mut wasm_memorytype_vec_t) {
    wasm_memorytype_vec_new_empty(p0)
}

pub unsafe fn wasm_memorytype_vec_new_empty(out: *mut wasm_memorytype_vec_t) {
    // Memory Types

    wasm_memorytype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_memorytype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_memorytype_vec_new_uninitialized_c(p0: *mut wasm_memorytype_vec_t, p1: usize) {
    wasm_memorytype_vec_new_uninitialized(p0, p1)
}

pub unsafe fn wasm_memorytype_vec_new_uninitialized(out: *mut wasm_memorytype_vec_t, size: usize) {
    // Memory Types

    {
        rt::temp!(t, vec<unique_ptr<MemoryType, destroyer>>);
        vec::<unique_ptr<MemoryType, destroyer>>::make_uninitialized(t.p(), size);
        *out = release_memorytype_vec(t.live());
    }
}

#[unsafe(export_name = "wasm_memorytype_new")]
pub unsafe extern "C" fn wasm_memorytype_new_c(p0: *const wasm_limits_t) -> *mut wasm_memorytype_t {
    wasm_memorytype_new(p0)
}

pub unsafe fn wasm_memorytype_new(limits: *const wasm_limits_t) -> *mut wasm_memorytype_t {
    release_memorytype(&mut rt::scoped(MemoryType::make(reveal_limits(*limits))).0)
}

#[unsafe(export_name = "wasm_memorytype_limits")]
pub unsafe extern "C" fn wasm_memorytype_limits_c(p0: *const wasm_memorytype_t) -> *const wasm_limits_t {
    wasm_memorytype_limits(p0)
}

pub unsafe fn wasm_memorytype_limits(mt: *const wasm_memorytype_t) -> *const wasm_limits_t {
    hide_limits(MemoryType::limits(mt as *const MemoryType))
}

// Extern Types

#[inline]
pub unsafe fn adopt_externtype(x: *mut wasm_externtype_t) -> unique_ptr<ExternType, destroyer> {
    // Extern Types

    unique_ptr::<ExternType, destroyer>::from_unique_ptr::<wasm_externtype_t>(
        &mut rt::scoped(make_own::<wasm_externtype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_externtype_vec(ret: *mut vec<unique_ptr<ExternType, destroyer>>, v: *mut wasm_externtype_vec_t) {
    // Extern Types

    vec::<unique_ptr<ExternType, destroyer>>::adopt(ret, (*v).size, reveal_externtype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_externtype(x: *const ExternType) -> *const wasm_externtype_t {
    // Extern Types

    x as *const wasm_externtype_t
}

#[inline]
pub unsafe fn hide_externtype_mut(x: *mut ExternType) -> *mut wasm_externtype_t {
    // Extern Types

    x as *mut wasm_externtype_t
}

#[inline]
pub unsafe fn hide_externtype_vec(v: *mut unique_ptr<ExternType, destroyer>) -> *mut *mut wasm_externtype_t {
    // Extern Types

    v as *mut *mut wasm_externtype_t
}

#[inline]
pub unsafe fn release_externtype(x: *mut unique_ptr<ExternType, destroyer>) -> *mut wasm_externtype_t {
    // Extern Types

    hide_externtype_mut(unique_ptr::<ExternType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_externtype_vec(v: *mut vec<unique_ptr<ExternType, destroyer>>) -> wasm_externtype_vec_t {
    // Extern Types

    let v2 = wasm_externtype_vec_t {
        size: vec::<unique_ptr<ExternType, destroyer>>::size(v),
        data: hide_externtype_vec(vec::<unique_ptr<ExternType, destroyer>>::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_externtype(x: *const wasm_externtype_t) -> *const ExternType {
    // Extern Types

    x as *const ExternType
}

#[inline]
pub unsafe fn reveal_externtype_mut(x: *mut wasm_externtype_t) -> *mut ExternType {
    // Extern Types

    x as *mut ExternType
}

#[inline]
pub unsafe fn reveal_externtype_vec(v: *mut *mut wasm_externtype_t) -> *mut unique_ptr<ExternType, destroyer> {
    // Extern Types

    v as *mut unique_ptr<ExternType, destroyer>
}

#[unsafe(export_name = "wasm_externtype_copy")]
pub unsafe extern "C" fn wasm_externtype_copy_c(p0: *const wasm_externtype_t) -> *mut wasm_externtype_t {
    wasm_externtype_copy(p0)
}

pub unsafe fn wasm_externtype_copy(t: *const wasm_externtype_t) -> *mut wasm_externtype_t {
    // Extern Types

    release_externtype(&mut rt::scoped(ExternType::copy(t as *const ExternType)).0)
}

#[unsafe(export_name = "wasm_externtype_delete")]
pub unsafe extern "C" fn wasm_externtype_delete_c(p0: *mut wasm_externtype_t) { wasm_externtype_delete(p0) }

pub unsafe fn wasm_externtype_delete(x: *mut wasm_externtype_t) {
    // Extern Types

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_externtype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_externtype_vec_copy")]
pub unsafe extern "C" fn wasm_externtype_vec_copy_c(p0: *mut wasm_externtype_vec_t, p1: *const wasm_externtype_vec_t) {
    wasm_externtype_vec_copy(p0, p1)
}

pub unsafe fn wasm_externtype_vec_copy(out: *mut wasm_externtype_vec_t, v: *const wasm_externtype_vec_t) {
    // Extern Types

    let mut v2 = rt::room!(vec<unique_ptr<ExternType, destroyer>>);
    vec::<unique_ptr<ExternType, destroyer>>::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<ExternType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<ExternType, destroyer>);
            *t.p() = adopt_externtype(wasm_externtype_copy(*(*v).data.add(i)));
            let a = t.live();
            unique_ptr::<ExternType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<ExternType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_externtype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_externtype_vec_delete")]
pub unsafe extern "C" fn wasm_externtype_vec_delete_c(p0: *mut wasm_externtype_vec_t) { wasm_externtype_vec_delete(p0) }

pub unsafe fn wasm_externtype_vec_delete(v: *mut wasm_externtype_vec_t) {
    // Extern Types

    {
        rt::temp!(t, vec<unique_ptr<ExternType, destroyer>>);
        adopt_externtype_vec(t.p(), v);
        t.live();
    }
}

#[unsafe(export_name = "wasm_externtype_vec_new")]
pub unsafe extern "C" fn wasm_externtype_vec_new_c(
    p0: *mut wasm_externtype_vec_t,
    p1: usize,
    p2: *const *mut wasm_externtype_t,
) {
    wasm_externtype_vec_new(p0, p1, p2)
}

pub unsafe fn wasm_externtype_vec_new(
    out: *mut wasm_externtype_vec_t,
    size: usize,
    data: *const *mut wasm_externtype_t,
) {
    // Extern Types

    let mut v2 = rt::room!(vec<unique_ptr<ExternType, destroyer>>);
    vec::<unique_ptr<ExternType, destroyer>>::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<ExternType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<ExternType, destroyer>);
            *t.p() = adopt_externtype(*data.add(i));
            let a = t.live();
            unique_ptr::<ExternType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<ExternType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_externtype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_externtype_vec_new_empty")]
pub unsafe extern "C" fn wasm_externtype_vec_new_empty_c(p0: *mut wasm_externtype_vec_t) {
    wasm_externtype_vec_new_empty(p0)
}

pub unsafe fn wasm_externtype_vec_new_empty(out: *mut wasm_externtype_vec_t) {
    // Extern Types

    wasm_externtype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_externtype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_externtype_vec_new_uninitialized_c(p0: *mut wasm_externtype_vec_t, p1: usize) {
    wasm_externtype_vec_new_uninitialized(p0, p1)
}

pub unsafe fn wasm_externtype_vec_new_uninitialized(out: *mut wasm_externtype_vec_t, size: usize) {
    // Extern Types

    {
        rt::temp!(t, vec<unique_ptr<ExternType, destroyer>>);
        vec::<unique_ptr<ExternType, destroyer>>::make_uninitialized(t.p(), size);
        *out = release_externtype_vec(t.live());
    }
}

#[unsafe(export_name = "wasm_externtype_kind")]
pub unsafe extern "C" fn wasm_externtype_kind_c(p0: *const wasm_externtype_t) -> u8 { wasm_externtype_kind(p0) }

pub unsafe fn wasm_externtype_kind(et: *const wasm_externtype_t) -> u8 {
    hide_externkind(ExternType::kind(et as *const ExternType))
}

#[unsafe(export_name = "wasm_functype_as_externtype")]
pub unsafe extern "C" fn wasm_functype_as_externtype_c(p0: *mut wasm_functype_t) -> *mut wasm_externtype_t {
    wasm_functype_as_externtype(p0)
}

pub unsafe fn wasm_functype_as_externtype(ft: *mut wasm_functype_t) -> *mut wasm_externtype_t {
    hide_externtype_mut(ft as *mut ExternType)
}

#[unsafe(export_name = "wasm_globaltype_as_externtype")]
pub unsafe extern "C" fn wasm_globaltype_as_externtype_c(p0: *mut wasm_globaltype_t) -> *mut wasm_externtype_t {
    wasm_globaltype_as_externtype(p0)
}

pub unsafe fn wasm_globaltype_as_externtype(gt: *mut wasm_globaltype_t) -> *mut wasm_externtype_t {
    hide_externtype_mut(gt as *mut ExternType)
}

#[unsafe(export_name = "wasm_tabletype_as_externtype")]
pub unsafe extern "C" fn wasm_tabletype_as_externtype_c(p0: *mut wasm_tabletype_t) -> *mut wasm_externtype_t {
    wasm_tabletype_as_externtype(p0)
}

pub unsafe fn wasm_tabletype_as_externtype(tt: *mut wasm_tabletype_t) -> *mut wasm_externtype_t {
    hide_externtype_mut(tt as *mut ExternType)
}

#[unsafe(export_name = "wasm_memorytype_as_externtype")]
pub unsafe extern "C" fn wasm_memorytype_as_externtype_c(p0: *mut wasm_memorytype_t) -> *mut wasm_externtype_t {
    wasm_memorytype_as_externtype(p0)
}

pub unsafe fn wasm_memorytype_as_externtype(mt: *mut wasm_memorytype_t) -> *mut wasm_externtype_t {
    hide_externtype_mut(mt as *mut ExternType)
}

#[unsafe(export_name = "wasm_functype_as_externtype_const")]
pub unsafe extern "C" fn wasm_functype_as_externtype_const_c(p0: *const wasm_functype_t) -> *const wasm_externtype_t {
    wasm_functype_as_externtype_const(p0)
}

pub unsafe fn wasm_functype_as_externtype_const(ft: *const wasm_functype_t) -> *const wasm_externtype_t {
    hide_externtype(ft as *const ExternType)
}

#[unsafe(export_name = "wasm_globaltype_as_externtype_const")]
pub unsafe extern "C" fn wasm_globaltype_as_externtype_const_c(
    p0: *const wasm_globaltype_t,
) -> *const wasm_externtype_t {
    wasm_globaltype_as_externtype_const(p0)
}

pub unsafe fn wasm_globaltype_as_externtype_const(gt: *const wasm_globaltype_t) -> *const wasm_externtype_t {
    hide_externtype(gt as *const ExternType)
}

#[unsafe(export_name = "wasm_tabletype_as_externtype_const")]
pub unsafe extern "C" fn wasm_tabletype_as_externtype_const_c(p0: *const wasm_tabletype_t) -> *const wasm_externtype_t {
    wasm_tabletype_as_externtype_const(p0)
}

pub unsafe fn wasm_tabletype_as_externtype_const(tt: *const wasm_tabletype_t) -> *const wasm_externtype_t {
    hide_externtype(tt as *const ExternType)
}

#[unsafe(export_name = "wasm_memorytype_as_externtype_const")]
pub unsafe extern "C" fn wasm_memorytype_as_externtype_const_c(
    p0: *const wasm_memorytype_t,
) -> *const wasm_externtype_t {
    wasm_memorytype_as_externtype_const(p0)
}

pub unsafe fn wasm_memorytype_as_externtype_const(mt: *const wasm_memorytype_t) -> *const wasm_externtype_t {
    hide_externtype(mt as *const ExternType)
}

#[unsafe(export_name = "wasm_externtype_as_functype")]
pub unsafe extern "C" fn wasm_externtype_as_functype_c(p0: *mut wasm_externtype_t) -> *mut wasm_functype_t {
    wasm_externtype_as_functype(p0)
}

pub unsafe fn wasm_externtype_as_functype(et: *mut wasm_externtype_t) -> *mut wasm_functype_t {
    if matches!(ExternType::kind(et as *const ExternType), ExternKind::FUNC) {
        hide_functype_mut(reveal_externtype_mut(et) as *mut FuncType)
    } else {
        std::ptr::null_mut::<wasm_functype_t>()
    }
}

#[unsafe(export_name = "wasm_externtype_as_globaltype")]
pub unsafe extern "C" fn wasm_externtype_as_globaltype_c(p0: *mut wasm_externtype_t) -> *mut wasm_globaltype_t {
    wasm_externtype_as_globaltype(p0)
}

pub unsafe fn wasm_externtype_as_globaltype(et: *mut wasm_externtype_t) -> *mut wasm_globaltype_t {
    if matches!(ExternType::kind(et as *const ExternType), ExternKind::GLOBAL) {
        hide_globaltype_mut(reveal_externtype_mut(et) as *mut GlobalType)
    } else {
        std::ptr::null_mut::<wasm_globaltype_t>()
    }
}

#[unsafe(export_name = "wasm_externtype_as_tabletype")]
pub unsafe extern "C" fn wasm_externtype_as_tabletype_c(p0: *mut wasm_externtype_t) -> *mut wasm_tabletype_t {
    wasm_externtype_as_tabletype(p0)
}

pub unsafe fn wasm_externtype_as_tabletype(et: *mut wasm_externtype_t) -> *mut wasm_tabletype_t {
    if matches!(ExternType::kind(et as *const ExternType), ExternKind::TABLE) {
        hide_tabletype_mut(reveal_externtype_mut(et) as *mut TableType)
    } else {
        std::ptr::null_mut::<wasm_tabletype_t>()
    }
}

#[unsafe(export_name = "wasm_externtype_as_memorytype")]
pub unsafe extern "C" fn wasm_externtype_as_memorytype_c(p0: *mut wasm_externtype_t) -> *mut wasm_memorytype_t {
    wasm_externtype_as_memorytype(p0)
}

pub unsafe fn wasm_externtype_as_memorytype(et: *mut wasm_externtype_t) -> *mut wasm_memorytype_t {
    if matches!(ExternType::kind(et as *const ExternType), ExternKind::MEMORY) {
        hide_memorytype_mut(reveal_externtype_mut(et) as *mut MemoryType)
    } else {
        std::ptr::null_mut::<wasm_memorytype_t>()
    }
}

#[unsafe(export_name = "wasm_externtype_as_functype_const")]
pub unsafe extern "C" fn wasm_externtype_as_functype_const_c(p0: *const wasm_externtype_t) -> *const wasm_functype_t {
    wasm_externtype_as_functype_const(p0)
}

pub unsafe fn wasm_externtype_as_functype_const(et: *const wasm_externtype_t) -> *const wasm_functype_t {
    if matches!(ExternType::kind(et as *const ExternType), ExternKind::FUNC) {
        hide_functype(reveal_externtype(et) as *const FuncType)
    } else {
        std::ptr::null::<wasm_functype_t>()
    }
}

#[unsafe(export_name = "wasm_externtype_as_globaltype_const")]
pub unsafe extern "C" fn wasm_externtype_as_globaltype_const_c(
    p0: *const wasm_externtype_t,
) -> *const wasm_globaltype_t {
    wasm_externtype_as_globaltype_const(p0)
}

pub unsafe fn wasm_externtype_as_globaltype_const(et: *const wasm_externtype_t) -> *const wasm_globaltype_t {
    if matches!(ExternType::kind(et as *const ExternType), ExternKind::GLOBAL) {
        hide_globaltype(reveal_externtype(et) as *const GlobalType)
    } else {
        std::ptr::null::<wasm_globaltype_t>()
    }
}

#[unsafe(export_name = "wasm_externtype_as_tabletype_const")]
pub unsafe extern "C" fn wasm_externtype_as_tabletype_const_c(p0: *const wasm_externtype_t) -> *const wasm_tabletype_t {
    wasm_externtype_as_tabletype_const(p0)
}

pub unsafe fn wasm_externtype_as_tabletype_const(et: *const wasm_externtype_t) -> *const wasm_tabletype_t {
    if matches!(ExternType::kind(et as *const ExternType), ExternKind::TABLE) {
        hide_tabletype(reveal_externtype(et) as *const TableType)
    } else {
        std::ptr::null::<wasm_tabletype_t>()
    }
}

#[unsafe(export_name = "wasm_externtype_as_memorytype_const")]
pub unsafe extern "C" fn wasm_externtype_as_memorytype_const_c(
    p0: *const wasm_externtype_t,
) -> *const wasm_memorytype_t {
    wasm_externtype_as_memorytype_const(p0)
}

pub unsafe fn wasm_externtype_as_memorytype_const(et: *const wasm_externtype_t) -> *const wasm_memorytype_t {
    if matches!(ExternType::kind(et as *const ExternType), ExternKind::MEMORY) {
        hide_memorytype(reveal_externtype(et) as *const MemoryType)
    } else {
        std::ptr::null::<wasm_memorytype_t>()
    }
}

// Import Types

#[inline]
pub unsafe fn adopt_importtype(x: *mut wasm_importtype_t) -> unique_ptr<ImportType, destroyer> {
    // Import Types

    unique_ptr::<ImportType, destroyer>::from_unique_ptr::<wasm_importtype_t>(
        &mut rt::scoped(make_own::<wasm_importtype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_importtype_vec(ret: *mut vec<unique_ptr<ImportType, destroyer>>, v: *mut wasm_importtype_vec_t) {
    // Import Types

    vec::<unique_ptr<ImportType, destroyer>>::adopt(ret, (*v).size, reveal_importtype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_importtype(x: *mut ImportType) -> *mut wasm_importtype_t {
    // Import Types

    x as *mut wasm_importtype_t
}

#[inline]
pub unsafe fn hide_importtype_vec(v: *mut unique_ptr<ImportType, destroyer>) -> *mut *mut wasm_importtype_t {
    // Import Types

    v as *mut *mut wasm_importtype_t
}

#[inline]
pub unsafe fn release_importtype(x: *mut unique_ptr<ImportType, destroyer>) -> *mut wasm_importtype_t {
    // Import Types

    hide_importtype(unique_ptr::<ImportType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_importtype_vec(v: *mut vec<unique_ptr<ImportType, destroyer>>) -> wasm_importtype_vec_t {
    // Import Types

    let v2 = wasm_importtype_vec_t {
        size: vec::<unique_ptr<ImportType, destroyer>>::size(v),
        data: hide_importtype_vec(vec::<unique_ptr<ImportType, destroyer>>::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_importtype_vec(v: *mut *mut wasm_importtype_t) -> *mut unique_ptr<ImportType, destroyer> {
    // Import Types

    v as *mut unique_ptr<ImportType, destroyer>
}

#[unsafe(export_name = "wasm_importtype_copy")]
pub unsafe extern "C" fn wasm_importtype_copy_c(p0: *const wasm_importtype_t) -> *mut wasm_importtype_t {
    wasm_importtype_copy(p0)
}

pub unsafe fn wasm_importtype_copy(t: *const wasm_importtype_t) -> *mut wasm_importtype_t {
    // Import Types

    release_importtype(&mut rt::scoped(ImportType::copy(t as *const ImportType)).0)
}

#[unsafe(export_name = "wasm_importtype_delete")]
pub unsafe extern "C" fn wasm_importtype_delete_c(p0: *mut wasm_importtype_t) { wasm_importtype_delete(p0) }

pub unsafe fn wasm_importtype_delete(x: *mut wasm_importtype_t) {
    // Import Types

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_importtype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_importtype_vec_copy")]
pub unsafe extern "C" fn wasm_importtype_vec_copy_c(p0: *mut wasm_importtype_vec_t, p1: *const wasm_importtype_vec_t) {
    wasm_importtype_vec_copy(p0, p1)
}

pub unsafe fn wasm_importtype_vec_copy(out: *mut wasm_importtype_vec_t, v: *const wasm_importtype_vec_t) {
    // Import Types

    let mut v2 = rt::room!(vec<unique_ptr<ImportType, destroyer>>);
    vec::<unique_ptr<ImportType, destroyer>>::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<ImportType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<ImportType, destroyer>);
            *t.p() = adopt_importtype(wasm_importtype_copy(*(*v).data.add(i)));
            let a = t.live();
            unique_ptr::<ImportType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<ImportType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_importtype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_importtype_vec_delete")]
pub unsafe extern "C" fn wasm_importtype_vec_delete_c(p0: *mut wasm_importtype_vec_t) { wasm_importtype_vec_delete(p0) }

pub unsafe fn wasm_importtype_vec_delete(v: *mut wasm_importtype_vec_t) {
    // Import Types

    {
        rt::temp!(t, vec<unique_ptr<ImportType, destroyer>>);
        adopt_importtype_vec(t.p(), v);
        t.live();
    }
}

#[unsafe(export_name = "wasm_importtype_vec_new")]
pub unsafe extern "C" fn wasm_importtype_vec_new_c(
    p0: *mut wasm_importtype_vec_t,
    p1: usize,
    p2: *const *mut wasm_importtype_t,
) {
    wasm_importtype_vec_new(p0, p1, p2)
}

pub unsafe fn wasm_importtype_vec_new(
    out: *mut wasm_importtype_vec_t,
    size: usize,
    data: *const *mut wasm_importtype_t,
) {
    // Import Types

    let mut v2 = rt::room!(vec<unique_ptr<ImportType, destroyer>>);
    vec::<unique_ptr<ImportType, destroyer>>::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<ImportType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<ImportType, destroyer>);
            *t.p() = adopt_importtype(*data.add(i));
            let a = t.live();
            unique_ptr::<ImportType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<ImportType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_importtype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_importtype_vec_new_empty")]
pub unsafe extern "C" fn wasm_importtype_vec_new_empty_c(p0: *mut wasm_importtype_vec_t) {
    wasm_importtype_vec_new_empty(p0)
}

pub unsafe fn wasm_importtype_vec_new_empty(out: *mut wasm_importtype_vec_t) {
    // Import Types

    wasm_importtype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_importtype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_importtype_vec_new_uninitialized_c(p0: *mut wasm_importtype_vec_t, p1: usize) {
    wasm_importtype_vec_new_uninitialized(p0, p1)
}

pub unsafe fn wasm_importtype_vec_new_uninitialized(out: *mut wasm_importtype_vec_t, size: usize) {
    // Import Types

    {
        rt::temp!(t, vec<unique_ptr<ImportType, destroyer>>);
        vec::<unique_ptr<ImportType, destroyer>>::make_uninitialized(t.p(), size);
        *out = release_importtype_vec(t.live());
    }
}

#[unsafe(export_name = "wasm_importtype_new")]
pub unsafe extern "C" fn wasm_importtype_new_c(
    p0: *mut wasm_byte_vec_t,
    p1: *mut wasm_byte_vec_t,
    p2: *mut wasm_externtype_t,
) -> *mut wasm_importtype_t {
    wasm_importtype_new(p0, p1, p2)
}

pub unsafe fn wasm_importtype_new(
    module: *mut wasm_byte_vec_t,
    name: *mut wasm_byte_vec_t,
    type_: *mut wasm_externtype_t,
) -> *mut wasm_importtype_t {
    rt::temp!(t, Name);
    rt::temp!(t_2, Name);
    rt::temp!(t_3, unique_ptr<ExternType, destroyer>);
    rt::temp!(t_4, unique_ptr<ImportType, destroyer>);
    adopt_byte_vec(t.p(), module);
    *t_4.p() = ImportType::make(
        t.live(),
        {
            adopt_byte_vec(t_2.p(), name);
            t_2.live()
        },
        {
            *t_3.p() = adopt_externtype(type_);
            t_3.live()
        },
    );
    release_importtype(t_4.live())
}

#[unsafe(export_name = "wasm_importtype_module")]
pub unsafe extern "C" fn wasm_importtype_module_c(p0: *const wasm_importtype_t) -> *const wasm_byte_vec_t {
    wasm_importtype_module(p0)
}

pub unsafe fn wasm_importtype_module(it: *const wasm_importtype_t) -> *const wasm_byte_vec_t {
    hide_byte_vec_name(ImportType::module(it as *const ImportType))
}

#[unsafe(export_name = "wasm_importtype_name")]
pub unsafe extern "C" fn wasm_importtype_name_c(p0: *const wasm_importtype_t) -> *const wasm_byte_vec_t {
    wasm_importtype_name(p0)
}

pub unsafe fn wasm_importtype_name(it: *const wasm_importtype_t) -> *const wasm_byte_vec_t {
    hide_byte_vec_name(ImportType::name(it as *const ImportType))
}

#[unsafe(export_name = "wasm_importtype_type")]
pub unsafe extern "C" fn wasm_importtype_type_c(p0: *const wasm_importtype_t) -> *const wasm_externtype_t {
    wasm_importtype_type(p0)
}

pub unsafe fn wasm_importtype_type(it: *const wasm_importtype_t) -> *const wasm_externtype_t {
    hide_externtype(ImportType::type_(it as *const ImportType))
}

// Export Types

#[inline]
pub unsafe fn adopt_exporttype(x: *mut wasm_exporttype_t) -> unique_ptr<ExportType, destroyer> {
    // Export Types

    unique_ptr::<ExportType, destroyer>::from_unique_ptr::<wasm_exporttype_t>(
        &mut rt::scoped(make_own::<wasm_exporttype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_exporttype_vec(ret: *mut vec<unique_ptr<ExportType, destroyer>>, v: *mut wasm_exporttype_vec_t) {
    // Export Types

    vec::<unique_ptr<ExportType, destroyer>>::adopt(ret, (*v).size, reveal_exporttype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_exporttype(x: *mut ExportType) -> *mut wasm_exporttype_t {
    // Export Types

    x as *mut wasm_exporttype_t
}

#[inline]
pub unsafe fn hide_exporttype_vec(v: *mut unique_ptr<ExportType, destroyer>) -> *mut *mut wasm_exporttype_t {
    // Export Types

    v as *mut *mut wasm_exporttype_t
}

#[inline]
pub unsafe fn release_exporttype(x: *mut unique_ptr<ExportType, destroyer>) -> *mut wasm_exporttype_t {
    // Export Types

    hide_exporttype(unique_ptr::<ExportType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_exporttype_vec(v: *mut vec<unique_ptr<ExportType, destroyer>>) -> wasm_exporttype_vec_t {
    // Export Types

    let v2 = wasm_exporttype_vec_t {
        size: vec::<unique_ptr<ExportType, destroyer>>::size(v),
        data: hide_exporttype_vec(vec::<unique_ptr<ExportType, destroyer>>::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_exporttype_vec(v: *mut *mut wasm_exporttype_t) -> *mut unique_ptr<ExportType, destroyer> {
    // Export Types

    v as *mut unique_ptr<ExportType, destroyer>
}

#[unsafe(export_name = "wasm_exporttype_copy")]
pub unsafe extern "C" fn wasm_exporttype_copy_c(p0: *const wasm_exporttype_t) -> *mut wasm_exporttype_t {
    wasm_exporttype_copy(p0)
}

pub unsafe fn wasm_exporttype_copy(t: *const wasm_exporttype_t) -> *mut wasm_exporttype_t {
    // Export Types

    release_exporttype(&mut rt::scoped(ExportType::copy(t as *const ExportType)).0)
}

#[unsafe(export_name = "wasm_exporttype_delete")]
pub unsafe extern "C" fn wasm_exporttype_delete_c(p0: *mut wasm_exporttype_t) { wasm_exporttype_delete(p0) }

pub unsafe fn wasm_exporttype_delete(x: *mut wasm_exporttype_t) {
    // Export Types

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_exporttype_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_exporttype_vec_copy")]
pub unsafe extern "C" fn wasm_exporttype_vec_copy_c(p0: *mut wasm_exporttype_vec_t, p1: *const wasm_exporttype_vec_t) {
    wasm_exporttype_vec_copy(p0, p1)
}

pub unsafe fn wasm_exporttype_vec_copy(out: *mut wasm_exporttype_vec_t, v: *const wasm_exporttype_vec_t) {
    // Export Types

    let mut v2 = rt::room!(vec<unique_ptr<ExportType, destroyer>>);
    vec::<unique_ptr<ExportType, destroyer>>::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<ExportType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<ExportType, destroyer>);
            *t.p() = adopt_exporttype(wasm_exporttype_copy(*(*v).data.add(i)));
            let a = t.live();
            unique_ptr::<ExportType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<ExportType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_exporttype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_exporttype_vec_delete")]
pub unsafe extern "C" fn wasm_exporttype_vec_delete_c(p0: *mut wasm_exporttype_vec_t) { wasm_exporttype_vec_delete(p0) }

pub unsafe fn wasm_exporttype_vec_delete(v: *mut wasm_exporttype_vec_t) {
    // Export Types

    {
        rt::temp!(t, vec<unique_ptr<ExportType, destroyer>>);
        adopt_exporttype_vec(t.p(), v);
        t.live();
    }
}

#[unsafe(export_name = "wasm_exporttype_vec_new")]
pub unsafe extern "C" fn wasm_exporttype_vec_new_c(
    p0: *mut wasm_exporttype_vec_t,
    p1: usize,
    p2: *const *mut wasm_exporttype_t,
) {
    wasm_exporttype_vec_new(p0, p1, p2)
}

pub unsafe fn wasm_exporttype_vec_new(
    out: *mut wasm_exporttype_vec_t,
    size: usize,
    data: *const *mut wasm_exporttype_t,
) {
    // Export Types

    let mut v2 = rt::room!(vec<unique_ptr<ExportType, destroyer>>);
    vec::<unique_ptr<ExportType, destroyer>>::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<ExportType, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<ExportType, destroyer>);
            *t.p() = adopt_exporttype(*data.add(i));
            let a = t.live();
            unique_ptr::<ExportType, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<ExportType, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_exporttype_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_exporttype_vec_new_empty")]
pub unsafe extern "C" fn wasm_exporttype_vec_new_empty_c(p0: *mut wasm_exporttype_vec_t) {
    wasm_exporttype_vec_new_empty(p0)
}

pub unsafe fn wasm_exporttype_vec_new_empty(out: *mut wasm_exporttype_vec_t) {
    // Export Types

    wasm_exporttype_vec_new_uninitialized(out, 0);
}

#[unsafe(export_name = "wasm_exporttype_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_exporttype_vec_new_uninitialized_c(p0: *mut wasm_exporttype_vec_t, p1: usize) {
    wasm_exporttype_vec_new_uninitialized(p0, p1)
}

pub unsafe fn wasm_exporttype_vec_new_uninitialized(out: *mut wasm_exporttype_vec_t, size: usize) {
    // Export Types

    {
        rt::temp!(t, vec<unique_ptr<ExportType, destroyer>>);
        vec::<unique_ptr<ExportType, destroyer>>::make_uninitialized(t.p(), size);
        *out = release_exporttype_vec(t.live());
    }
}

#[unsafe(export_name = "wasm_exporttype_new")]
pub unsafe extern "C" fn wasm_exporttype_new_c(
    p0: *mut wasm_byte_vec_t,
    p1: *mut wasm_externtype_t,
) -> *mut wasm_exporttype_t {
    wasm_exporttype_new(p0, p1)
}

pub unsafe fn wasm_exporttype_new(name: *mut wasm_byte_vec_t, type_: *mut wasm_externtype_t) -> *mut wasm_exporttype_t {
    rt::temp!(t, Name);
    rt::temp!(t_2, unique_ptr<ExternType, destroyer>);
    rt::temp!(t_3, unique_ptr<ExportType, destroyer>);
    adopt_byte_vec(t.p(), name);
    *t_3.p() = ExportType::make(t.live(), {
        *t_2.p() = adopt_externtype(type_);
        t_2.live()
    });
    release_exporttype(t_3.live())
}

#[unsafe(export_name = "wasm_exporttype_name")]
pub unsafe extern "C" fn wasm_exporttype_name_c(p0: *const wasm_exporttype_t) -> *const wasm_byte_vec_t {
    wasm_exporttype_name(p0)
}

pub unsafe fn wasm_exporttype_name(et: *const wasm_exporttype_t) -> *const wasm_byte_vec_t {
    hide_byte_vec_name(ExportType::name(et as *const ExportType))
}

#[unsafe(export_name = "wasm_exporttype_type")]
pub unsafe extern "C" fn wasm_exporttype_type_c(p0: *const wasm_exporttype_t) -> *const wasm_externtype_t {
    wasm_exporttype_type(p0)
}

pub unsafe fn wasm_exporttype_type(et: *const wasm_exporttype_t) -> *const wasm_externtype_t {
    hide_externtype(ExportType::type_(et as *const ExportType))
}

#[inline]
pub unsafe fn adopt_ref(x: *mut wasm_ref_t) -> unique_ptr<Ref, destroyer> {
    unique_ptr::<Ref, destroyer>::from_unique_ptr::<wasm_ref_t>(&mut rt::scoped(make_own::<wasm_ref_t>(x)).0)
}

#[inline]
pub unsafe fn hide_ref(x: *const Ref) -> *const wasm_ref_t { x as *const wasm_ref_t }

#[inline]
pub unsafe fn hide_ref_mut(x: *mut Ref) -> *mut wasm_ref_t { x as *mut wasm_ref_t }

#[inline]
pub unsafe fn release_ref(x: *mut unique_ptr<Ref, destroyer>) -> *mut wasm_ref_t {
    hide_ref_mut(unique_ptr::<Ref, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_ref(x: *const wasm_ref_t) -> *const Ref { x as *const Ref }

#[inline]
pub unsafe fn reveal_ref_mut(x: *mut wasm_ref_t) -> *mut Ref { x as *mut Ref }

#[unsafe(export_name = "wasm_ref_copy")]
pub unsafe extern "C" fn wasm_ref_copy_c(p0: *const wasm_ref_t) -> *mut wasm_ref_t { wasm_ref_copy(p0) }

pub unsafe fn wasm_ref_copy(t: *const wasm_ref_t) -> *mut wasm_ref_t {
    release_ref(&mut rt::scoped(Ref::copy(t as *const Ref)).0)
}

#[unsafe(export_name = "wasm_ref_delete")]
pub unsafe extern "C" fn wasm_ref_delete_c(p0: *mut wasm_ref_t) { wasm_ref_delete(p0) }

pub unsafe fn wasm_ref_delete(x: *mut wasm_ref_t) {
    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[unsafe(export_name = "wasm_ref_get_host_info")]
pub unsafe extern "C" fn wasm_ref_get_host_info_c(p0: *const wasm_ref_t) -> *mut rt::c_void {
    wasm_ref_get_host_info(p0)
}

pub unsafe fn wasm_ref_get_host_info(r: *const wasm_ref_t) -> *mut rt::c_void { Ref::get_host_info(r as *const Ref) }

#[unsafe(export_name = "wasm_ref_same")]
pub unsafe extern "C" fn wasm_ref_same_c(p0: *const wasm_ref_t, p1: *const wasm_ref_t) -> bool { wasm_ref_same(p0, p1) }

pub unsafe fn wasm_ref_same(t1: *const wasm_ref_t, t2: *const wasm_ref_t) -> bool {
    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

#[unsafe(export_name = "wasm_ref_set_host_info")]
pub unsafe extern "C" fn wasm_ref_set_host_info_c(p0: *mut wasm_ref_t, p1: *mut rt::c_void) {
    wasm_ref_set_host_info(p0, p1)
}

pub unsafe fn wasm_ref_set_host_info(r: *mut wasm_ref_t, info: *mut rt::c_void) {
    Ref::set_host_info(r as *mut Ref, info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_ref_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_ref_set_host_info_with_finalizer_c(
    p0: *mut wasm_ref_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_ref_set_host_info_with_finalizer(p0, p1, rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_ref_set_host_info_with_finalizer(
    r: *mut wasm_ref_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_ref_t {
    pub _empty: u8,
}

#[inline]
pub unsafe fn release_val(v: *mut Val) -> wasm_val_t {
    let mut v2 = wasm_val_t { kind: hide_valkind(Val::kind(v)), of: WasmValTUnion { i64_: 0 } };
    match Val::kind(v) {
        ValKind::I32 => {
            *v2.of.i32_() = Val::i32(v);
        }
        ValKind::I64 => {
            v2.of.i64_ = Val::i64(v);
        }
        ValKind::F32 => {
            *v2.of.f32_() = Val::f32(v);
        }
        ValKind::F64 => {
            *v2.of.f64_() = Val::f64(v);
        }
        ValKind::EXTERNREF | ValKind::FUNCREF => {
            *v2.of.ref_() = release_ref(&mut rt::scoped(Val::release_ref(v)).0);
        }
    }
    v2
}

#[inline]
pub unsafe fn adopt_val(ret: *mut Val, mut v: wasm_val_t) {
    match reveal_valkind(v.kind) {
        ValKind::I32 => {
            *ret = Val::with_i(*v.of.i32_());
        }
        ValKind::I64 => {
            *ret = Val::with_i_isize(v.of.i64_);
        }
        ValKind::F32 => {
            *ret = Val::with_z(*v.of.f32_());
        }
        ValKind::F64 => {
            *ret = Val::with_z_f64(*v.of.f64_());
        }
        ValKind::EXTERNREF | ValKind::FUNCREF => {
            *ret = { Val::with_r(&mut rt::scoped(adopt_ref(*v.of.ref_())).0) };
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
    pub unsafe fn new(v: *mut Val) -> Self { Self { it: Val::new_move(v) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if Val::is_ref(&raw const (*this).it) {
            unique_ptr::<Ref, destroyer>::release(&mut rt::scoped(Val::release_ref(&raw mut (*this).it)).0);
        }
        Val::destroy(&raw mut (*this).it);
    }
}

impl rt::Destroy for borrowed_val {
    #[inline(always)]
    unsafe fn destroy(this: *mut borrowed_val) { borrowed_val::destroy(this) }
}

#[inline]
pub unsafe fn borrow_val(ret: *mut borrowed_val, v: *const wasm_val_t) {
    rt::scoped!(Val, v2 = Val::new());
    match reveal_valkind((*v).kind) {
        ValKind::I32 => {
            Val::assign_move(&raw mut v2, &mut rt::scoped(Val::with_i(*(*v).of.i32_())).0);
        }
        ValKind::I64 => {
            Val::assign_move(&raw mut v2, &mut rt::scoped(Val::with_i_isize((*v).of.i64_)).0);
        }
        ValKind::F32 => {
            Val::assign_move(&raw mut v2, &mut rt::scoped(Val::with_z(*(*v).of.f32_())).0);
        }
        ValKind::F64 => {
            Val::assign_move(&raw mut v2, &mut rt::scoped(Val::with_z_f64(*(*v).of.f64_())).0);
        }
        ValKind::EXTERNREF | ValKind::FUNCREF => {
            Val::assign_move(
                &raw mut v2,
                &mut rt::scoped(Val::with_r(&mut rt::scoped(adopt_ref(*(*v).of.ref_())).0)).0,
            );
        }
    }
    *ret = borrowed_val::new(&raw mut v2);
}

#[inline]
pub unsafe fn adopt_val_vec(ret: *mut vec<Val>, v: *const wasm_val_vec_t) {
    vec::<Val>::adopt(ret, (*v).size, reveal_val_vec((*v).data));
}

#[inline]
pub unsafe fn adopt_val_vec_mut(ret: *mut vec<Val>, v: *mut wasm_val_vec_t) {
    vec::<Val>::adopt(ret, (*v).size, reveal_val_vec((*v).data));
}

#[inline]
pub unsafe fn hide_val_vec_vec(v: *const vec<Val>) -> *const wasm_val_vec_t { v as *const wasm_val_vec_t }

#[inline]
pub unsafe fn hide_val_vec_vec_mut(v: *mut vec<Val>) -> *mut wasm_val_vec_t { v as *mut wasm_val_vec_t }

#[inline]
pub unsafe fn hide_val_vec(v: *mut Val) -> *mut wasm_val_t { v as *mut wasm_val_t }

#[inline]
pub unsafe fn release_val_vec(v: *mut vec<Val>) -> wasm_val_vec_t {
    let v2 = wasm_val_vec_t { size: vec::<Val>::size(v), data: hide_val_vec(vec::<Val>::release(v)) };
    v2
}

#[inline]
pub unsafe fn reveal_val_vec(v: *mut wasm_val_t) -> *mut Val { v as *mut Val }

#[unsafe(export_name = "wasm_val_vec_delete")]
pub unsafe extern "C" fn wasm_val_vec_delete_c(p0: *mut wasm_val_vec_t) { wasm_val_vec_delete(p0) }

pub unsafe fn wasm_val_vec_delete(v: *mut wasm_val_vec_t) {
    {
        rt::temp!(t, vec<Val>);
        adopt_val_vec_mut(t.p(), v);
        t.live();
    }
}

#[unsafe(export_name = "wasm_val_vec_new_empty")]
pub unsafe extern "C" fn wasm_val_vec_new_empty_c(p0: *mut wasm_val_vec_t) { wasm_val_vec_new_empty(p0) }

pub unsafe fn wasm_val_vec_new_empty(out: *mut wasm_val_vec_t) { wasm_val_vec_new_uninitialized(out, 0); }

#[unsafe(export_name = "wasm_val_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_val_vec_new_uninitialized_c(p0: *mut wasm_val_vec_t, p1: usize) {
    wasm_val_vec_new_uninitialized(p0, p1)
}

pub unsafe fn wasm_val_vec_new_uninitialized(out: *mut wasm_val_vec_t, size: usize) {
    {
        rt::temp!(t, vec<Val>);
        vec::<Val>::make_uninitialized(t.p(), size);
        *out = release_val_vec(t.live());
    }
}

const _: () = assert!(size_of::<wasm_val_t>() == size_of::<Val>(), "C/C++ incompatibility");

#[unsafe(export_name = "wasm_val_vec_new")]
pub unsafe extern "C" fn wasm_val_vec_new_c(p0: *mut wasm_val_vec_t, p1: usize, p2: *const wasm_val_t) {
    wasm_val_vec_new(p0, p1, p2)
}

pub unsafe fn wasm_val_vec_new(out: *mut wasm_val_vec_t, size: usize, data: *const wasm_val_t) {
    let mut v2 = rt::room!(vec<Val>);
    vec::<Val>::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<Val>::size(&raw const v2) {
        {
            rt::temp!(t, Val);
            adopt_val(t.p(), *data.add(i));
            let a = t.live();
            Val::assign_move(vec::<Val>::index_mut(&raw mut v2, i), a);
        }
        i += 1;
    }
    *out = release_val_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_val_vec_copy")]
pub unsafe extern "C" fn wasm_val_vec_copy_c(p0: *mut wasm_val_vec_t, p1: *const wasm_val_vec_t) {
    wasm_val_vec_copy(p0, p1)
}

pub unsafe fn wasm_val_vec_copy(out: *mut wasm_val_vec_t, v: *const wasm_val_vec_t) {
    let mut v2 = rt::room!(vec<Val>);
    vec::<Val>::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<Val>::size(&raw const v2) {
        {
            let val = rt::room!(wasm_val_t);
            wasm_val_copy((*v).data.add(i), &raw const val);
            {
                rt::temp!(t, Val);
                adopt_val(t.p(), val);
                let a = t.live();
                Val::assign_move(vec::<Val>::index_mut(&raw mut v2, i), a);
            }
        }
        i += 1;
    }
    *out = release_val_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_val_delete")]
pub unsafe extern "C" fn wasm_val_delete_c(p0: *mut wasm_val_t) { wasm_val_delete(p0) }

pub unsafe fn wasm_val_delete(v: *mut wasm_val_t) {
    if is_ref(reveal_valkind((*v).kind)) {
        &mut rt::scoped(adopt_ref(*(*v).of.ref_())).0 as *mut unique_ptr<Ref, destroyer>;
    }
}

#[unsafe(export_name = "wasm_val_copy")]
pub unsafe extern "C" fn wasm_val_copy_c(p0: *mut wasm_val_t, p1: *const wasm_val_t) { wasm_val_copy(p0, p1) }

pub unsafe fn wasm_val_copy(out: *mut wasm_val_t, v: *const wasm_val_t) {
    *out = *v;
    if is_ref(reveal_valkind((*v).kind)) {
        {
            rt::temp!(t, unique_ptr<Ref, destroyer>);
            *(*out).of.ref_() = if !(*(*v).of.ref_()).is_null() {
                *t.p() = Ref::copy(*(*v).of.ref_() as *const Ref);
                release_ref(t.live())
            } else {
                std::ptr::null_mut::<wasm_ref_t>()
            };
        }
    }
}

//
// Runtime Objects

// Frames

#[inline]
pub unsafe fn adopt_frame(x: *mut wasm_frame_t) -> unique_ptr<Frame, destroyer> {
    //
    // Runtime Objects

    // Frames

    unique_ptr::<Frame, destroyer>::from_unique_ptr::<wasm_frame_t>(&mut rt::scoped(make_own::<wasm_frame_t>(x)).0)
}

#[inline]
pub unsafe fn hide_frame(x: *mut Frame) -> *mut wasm_frame_t {
    //
    // Runtime Objects

    // Frames

    x as *mut wasm_frame_t
}

#[inline]
pub unsafe fn release_frame(x: *mut unique_ptr<Frame, destroyer>) -> *mut wasm_frame_t {
    //
    // Runtime Objects

    // Frames

    hide_frame(unique_ptr::<Frame, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_frame(x: *const wasm_frame_t) -> *const Frame {
    //
    // Runtime Objects

    // Frames

    x as *const Frame
}

#[unsafe(export_name = "wasm_frame_delete")]
pub unsafe extern "C" fn wasm_frame_delete_c(p0: *mut wasm_frame_t) { wasm_frame_delete(p0) }

pub unsafe fn wasm_frame_delete(x: *mut wasm_frame_t) {
    //
    // Runtime Objects

    // Frames

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_frame_t {
    pub _empty: u8,
}

#[inline]
pub unsafe fn adopt_frame_vec(ret: *mut vec<unique_ptr<Frame, destroyer>>, v: *mut wasm_frame_vec_t) {
    vec::<unique_ptr<Frame, destroyer>>::adopt(ret, (*v).size, reveal_frame_vec((*v).data));
}

#[inline]
pub unsafe fn hide_frame_vec(v: *mut unique_ptr<Frame, destroyer>) -> *mut *mut wasm_frame_t {
    v as *mut *mut wasm_frame_t
}

#[inline]
pub unsafe fn release_frame_vec(v: *mut vec<unique_ptr<Frame, destroyer>>) -> wasm_frame_vec_t {
    let v2 = wasm_frame_vec_t {
        size: vec::<unique_ptr<Frame, destroyer>>::size(v),
        data: hide_frame_vec(vec::<unique_ptr<Frame, destroyer>>::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_frame_vec(v: *mut *mut wasm_frame_t) -> *mut unique_ptr<Frame, destroyer> {
    v as *mut unique_ptr<Frame, destroyer>
}

#[unsafe(export_name = "wasm_frame_vec_copy")]
pub unsafe extern "C" fn wasm_frame_vec_copy_c(p0: *mut wasm_frame_vec_t, p1: *const wasm_frame_vec_t) {
    wasm_frame_vec_copy(p0, p1)
}

pub unsafe fn wasm_frame_vec_copy(out: *mut wasm_frame_vec_t, v: *const wasm_frame_vec_t) {
    let mut v2 = rt::room!(vec<unique_ptr<Frame, destroyer>>);
    vec::<unique_ptr<Frame, destroyer>>::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<Frame, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<Frame, destroyer>);
            *t.p() = adopt_frame(wasm_frame_copy(*(*v).data.add(i)));
            let a = t.live();
            unique_ptr::<Frame, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<Frame, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_frame_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_frame_vec_delete")]
pub unsafe extern "C" fn wasm_frame_vec_delete_c(p0: *mut wasm_frame_vec_t) { wasm_frame_vec_delete(p0) }

pub unsafe fn wasm_frame_vec_delete(v: *mut wasm_frame_vec_t) {
    {
        rt::temp!(t, vec<unique_ptr<Frame, destroyer>>);
        adopt_frame_vec(t.p(), v);
        t.live();
    }
}

#[unsafe(export_name = "wasm_frame_vec_new")]
pub unsafe extern "C" fn wasm_frame_vec_new_c(p0: *mut wasm_frame_vec_t, p1: usize, p2: *const *mut wasm_frame_t) {
    wasm_frame_vec_new(p0, p1, p2)
}

pub unsafe fn wasm_frame_vec_new(out: *mut wasm_frame_vec_t, size: usize, data: *const *mut wasm_frame_t) {
    let mut v2 = rt::room!(vec<unique_ptr<Frame, destroyer>>);
    vec::<unique_ptr<Frame, destroyer>>::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<Frame, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<Frame, destroyer>);
            *t.p() = adopt_frame(*data.add(i));
            let a = t.live();
            unique_ptr::<Frame, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<Frame, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_frame_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_frame_vec_new_empty")]
pub unsafe extern "C" fn wasm_frame_vec_new_empty_c(p0: *mut wasm_frame_vec_t) { wasm_frame_vec_new_empty(p0) }

pub unsafe fn wasm_frame_vec_new_empty(out: *mut wasm_frame_vec_t) { wasm_frame_vec_new_uninitialized(out, 0); }

#[unsafe(export_name = "wasm_frame_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_frame_vec_new_uninitialized_c(p0: *mut wasm_frame_vec_t, p1: usize) {
    wasm_frame_vec_new_uninitialized(p0, p1)
}

pub unsafe fn wasm_frame_vec_new_uninitialized(out: *mut wasm_frame_vec_t, size: usize) {
    {
        rt::temp!(t, vec<unique_ptr<Frame, destroyer>>);
        vec::<unique_ptr<Frame, destroyer>>::make_uninitialized(t.p(), size);
        *out = release_frame_vec(t.live());
    }
}

#[unsafe(export_name = "wasm_frame_copy")]
pub unsafe extern "C" fn wasm_frame_copy_c(p0: *const wasm_frame_t) -> *mut wasm_frame_t { wasm_frame_copy(p0) }

pub unsafe fn wasm_frame_copy(frame: *const wasm_frame_t) -> *mut wasm_frame_t {
    release_frame(&mut rt::scoped(Frame::copy(frame as *const Frame)).0)
}

#[unsafe(export_name = "wasm_frame_func_index")]
pub unsafe extern "C" fn wasm_frame_func_index_c(p0: *const wasm_frame_t) -> u32 { wasm_frame_func_index(p0) }

// Defined below along with wasm_instance_t.

pub unsafe fn wasm_frame_func_index(frame: *const wasm_frame_t) -> u32 { Frame::func_index(reveal_frame(frame)) }

#[unsafe(export_name = "wasm_frame_func_offset")]
pub unsafe extern "C" fn wasm_frame_func_offset_c(p0: *const wasm_frame_t) -> usize { wasm_frame_func_offset(p0) }

pub unsafe fn wasm_frame_func_offset(frame: *const wasm_frame_t) -> usize { Frame::func_offset(reveal_frame(frame)) }

#[unsafe(export_name = "wasm_frame_module_offset")]
pub unsafe extern "C" fn wasm_frame_module_offset_c(p0: *const wasm_frame_t) -> usize { wasm_frame_module_offset(p0) }

pub unsafe fn wasm_frame_module_offset(frame: *const wasm_frame_t) -> usize {
    Frame::module_offset(reveal_frame(frame))
}

// Traps

#[inline]
pub unsafe fn adopt_trap(x: *mut wasm_trap_t) -> unique_ptr<Trap, destroyer> {
    // Traps

    unique_ptr::<Trap, destroyer>::from_unique_ptr::<wasm_trap_t>(&mut rt::scoped(make_own::<wasm_trap_t>(x)).0)
}

#[inline]
pub unsafe fn hide_trap(x: *const Trap) -> *const wasm_trap_t {
    // Traps

    x as *const wasm_trap_t
}

#[inline]
pub unsafe fn hide_trap_mut(x: *mut Trap) -> *mut wasm_trap_t {
    // Traps

    x as *mut wasm_trap_t
}

#[inline]
pub unsafe fn release_trap(x: *mut unique_ptr<Trap, destroyer>) -> *mut wasm_trap_t {
    // Traps

    hide_trap_mut(unique_ptr::<Trap, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_trap(x: *const wasm_trap_t) -> *const Trap {
    // Traps

    x as *const Trap
}

#[inline]
pub unsafe fn reveal_trap_mut(x: *mut wasm_trap_t) -> *mut Trap {
    // Traps

    x as *mut Trap
}

#[unsafe(export_name = "wasm_ref_as_trap")]
pub unsafe extern "C" fn wasm_ref_as_trap_c(p0: *mut wasm_ref_t) -> *mut wasm_trap_t { wasm_ref_as_trap(p0) }

pub unsafe fn wasm_ref_as_trap(r: *mut wasm_ref_t) -> *mut wasm_trap_t {
    // Traps

    hide_trap_mut(reveal_ref_mut(r) as *mut Trap)
}

#[unsafe(export_name = "wasm_ref_as_trap_const")]
pub unsafe extern "C" fn wasm_ref_as_trap_const_c(p0: *const wasm_ref_t) -> *const wasm_trap_t {
    wasm_ref_as_trap_const(p0)
}

pub unsafe fn wasm_ref_as_trap_const(r: *const wasm_ref_t) -> *const wasm_trap_t {
    // Traps

    hide_trap(reveal_ref(r) as *const Trap)
}

#[unsafe(export_name = "wasm_trap_as_ref")]
pub unsafe extern "C" fn wasm_trap_as_ref_c(p0: *mut wasm_trap_t) -> *mut wasm_ref_t { wasm_trap_as_ref(p0) }

pub unsafe fn wasm_trap_as_ref(r: *mut wasm_trap_t) -> *mut wasm_ref_t {
    // Traps

    hide_ref_mut(reveal_trap_mut(r) as *mut Ref)
}

#[unsafe(export_name = "wasm_trap_as_ref_const")]
pub unsafe extern "C" fn wasm_trap_as_ref_const_c(p0: *const wasm_trap_t) -> *const wasm_ref_t {
    wasm_trap_as_ref_const(p0)
}

pub unsafe fn wasm_trap_as_ref_const(r: *const wasm_trap_t) -> *const wasm_ref_t {
    // Traps

    hide_ref(reveal_trap(r) as *const Ref)
}

#[unsafe(export_name = "wasm_trap_copy")]
pub unsafe extern "C" fn wasm_trap_copy_c(p0: *const wasm_trap_t) -> *mut wasm_trap_t { wasm_trap_copy(p0) }

pub unsafe fn wasm_trap_copy(t: *const wasm_trap_t) -> *mut wasm_trap_t {
    // Traps

    release_trap(&mut rt::scoped(Trap::copy(t as *const Trap)).0)
}

#[unsafe(export_name = "wasm_trap_delete")]
pub unsafe extern "C" fn wasm_trap_delete_c(p0: *mut wasm_trap_t) { wasm_trap_delete(p0) }

pub unsafe fn wasm_trap_delete(x: *mut wasm_trap_t) {
    // Traps

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[unsafe(export_name = "wasm_trap_get_host_info")]
pub unsafe extern "C" fn wasm_trap_get_host_info_c(p0: *const wasm_trap_t) -> *mut rt::c_void {
    wasm_trap_get_host_info(p0)
}

pub unsafe fn wasm_trap_get_host_info(r: *const wasm_trap_t) -> *mut rt::c_void {
    // Traps

    Ref::get_host_info(r as *const Ref)
}

#[unsafe(export_name = "wasm_trap_same")]
pub unsafe extern "C" fn wasm_trap_same_c(p0: *const wasm_trap_t, p1: *const wasm_trap_t) -> bool {
    wasm_trap_same(p0, p1)
}

pub unsafe fn wasm_trap_same(t1: *const wasm_trap_t, t2: *const wasm_trap_t) -> bool {
    // Traps

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

#[unsafe(export_name = "wasm_trap_set_host_info")]
pub unsafe extern "C" fn wasm_trap_set_host_info_c(p0: *mut wasm_trap_t, p1: *mut rt::c_void) {
    wasm_trap_set_host_info(p0, p1)
}

pub unsafe fn wasm_trap_set_host_info(r: *mut wasm_trap_t, info: *mut rt::c_void) {
    // Traps

    Ref::set_host_info(r as *mut Ref, info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_trap_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_trap_set_host_info_with_finalizer_c(
    p0: *mut wasm_trap_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_trap_set_host_info_with_finalizer(p0, p1, rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_trap_set_host_info_with_finalizer(
    r: *mut wasm_trap_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Traps

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_trap_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_trap_new")]
pub unsafe extern "C" fn wasm_trap_new_c(p0: *mut wasm_store_t, p1: *const wasm_byte_vec_t) -> *mut wasm_trap_t {
    wasm_trap_new(p0, p1)
}

pub unsafe fn wasm_trap_new(store: *mut wasm_store_t, message: *const wasm_byte_vec_t) -> *mut wasm_trap_t {
    let mut message_ = rt::room!(borrowed_vec);
    borrow_byte_vec(&raw mut message_, message);
    let _message_ = rt::guard(&raw mut message_);
    release_trap(&mut rt::scoped(Trap::make(store as *mut Store, &raw const message_.it)).0)
}

#[unsafe(export_name = "wasm_trap_message")]
pub unsafe extern "C" fn wasm_trap_message_c(p0: *const wasm_trap_t, p1: *mut wasm_byte_vec_t) {
    wasm_trap_message(p0, p1)
}

pub unsafe fn wasm_trap_message(trap: *const wasm_trap_t, out: *mut wasm_byte_vec_t) {
    {
        rt::temp!(t, Name);
        Trap::message(t.p(), reveal_trap(trap));
        *out = release_byte_vec(t.live());
    }
}

#[unsafe(export_name = "wasm_trap_origin")]
pub unsafe extern "C" fn wasm_trap_origin_c(p0: *const wasm_trap_t) -> *mut wasm_frame_t { wasm_trap_origin(p0) }

pub unsafe fn wasm_trap_origin(trap: *const wasm_trap_t) -> *mut wasm_frame_t {
    release_frame(&mut rt::scoped(Trap::origin(reveal_trap(trap))).0)
}

#[unsafe(export_name = "wasm_trap_trace")]
pub unsafe extern "C" fn wasm_trap_trace_c(p0: *const wasm_trap_t, p1: *mut wasm_frame_vec_t) {
    wasm_trap_trace(p0, p1)
}

pub unsafe fn wasm_trap_trace(trap: *const wasm_trap_t, out: *mut wasm_frame_vec_t) {
    {
        rt::temp!(t, vec<unique_ptr<Frame, destroyer>>);
        Trap::trace(t.p(), reveal_trap(trap));
        *out = release_frame_vec(t.live());
    }
}

// Foreign Objects

#[inline]
pub unsafe fn hide_foreign(x: *const Foreign) -> *const wasm_foreign_t {
    // Foreign Objects

    x as *const wasm_foreign_t
}

#[inline]
pub unsafe fn hide_foreign_mut(x: *mut Foreign) -> *mut wasm_foreign_t {
    // Foreign Objects

    x as *mut wasm_foreign_t
}

#[inline]
pub unsafe fn release_foreign(x: *mut unique_ptr<Foreign, destroyer>) -> *mut wasm_foreign_t {
    // Foreign Objects

    hide_foreign_mut(unique_ptr::<Foreign, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_foreign(x: *const wasm_foreign_t) -> *const Foreign {
    // Foreign Objects

    x as *const Foreign
}

#[inline]
pub unsafe fn reveal_foreign_mut(x: *mut wasm_foreign_t) -> *mut Foreign {
    // Foreign Objects

    x as *mut Foreign
}

#[unsafe(export_name = "wasm_foreign_as_ref")]
pub unsafe extern "C" fn wasm_foreign_as_ref_c(p0: *mut wasm_foreign_t) -> *mut wasm_ref_t { wasm_foreign_as_ref(p0) }

pub unsafe fn wasm_foreign_as_ref(r: *mut wasm_foreign_t) -> *mut wasm_ref_t {
    // Foreign Objects

    hide_ref_mut(reveal_foreign_mut(r) as *mut Ref)
}

#[unsafe(export_name = "wasm_foreign_as_ref_const")]
pub unsafe extern "C" fn wasm_foreign_as_ref_const_c(p0: *const wasm_foreign_t) -> *const wasm_ref_t {
    wasm_foreign_as_ref_const(p0)
}

pub unsafe fn wasm_foreign_as_ref_const(r: *const wasm_foreign_t) -> *const wasm_ref_t {
    // Foreign Objects

    hide_ref(reveal_foreign(r) as *const Ref)
}

#[unsafe(export_name = "wasm_foreign_copy")]
pub unsafe extern "C" fn wasm_foreign_copy_c(p0: *const wasm_foreign_t) -> *mut wasm_foreign_t { wasm_foreign_copy(p0) }

pub unsafe fn wasm_foreign_copy(t: *const wasm_foreign_t) -> *mut wasm_foreign_t {
    // Foreign Objects

    release_foreign(&mut rt::scoped(Foreign::copy(t as *const Foreign)).0)
}

#[unsafe(export_name = "wasm_foreign_delete")]
pub unsafe extern "C" fn wasm_foreign_delete_c(p0: *mut wasm_foreign_t) { wasm_foreign_delete(p0) }

pub unsafe fn wasm_foreign_delete(x: *mut wasm_foreign_t) {
    // Foreign Objects

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[unsafe(export_name = "wasm_foreign_get_host_info")]
pub unsafe extern "C" fn wasm_foreign_get_host_info_c(p0: *const wasm_foreign_t) -> *mut rt::c_void {
    wasm_foreign_get_host_info(p0)
}

pub unsafe fn wasm_foreign_get_host_info(r: *const wasm_foreign_t) -> *mut rt::c_void {
    // Foreign Objects

    Ref::get_host_info(r as *const Ref)
}

#[unsafe(export_name = "wasm_foreign_same")]
pub unsafe extern "C" fn wasm_foreign_same_c(p0: *const wasm_foreign_t, p1: *const wasm_foreign_t) -> bool {
    wasm_foreign_same(p0, p1)
}

pub unsafe fn wasm_foreign_same(t1: *const wasm_foreign_t, t2: *const wasm_foreign_t) -> bool {
    // Foreign Objects

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

#[unsafe(export_name = "wasm_foreign_set_host_info")]
pub unsafe extern "C" fn wasm_foreign_set_host_info_c(p0: *mut wasm_foreign_t, p1: *mut rt::c_void) {
    wasm_foreign_set_host_info(p0, p1)
}

pub unsafe fn wasm_foreign_set_host_info(r: *mut wasm_foreign_t, info: *mut rt::c_void) {
    // Foreign Objects

    Ref::set_host_info(r as *mut Ref, info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_foreign_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_foreign_set_host_info_with_finalizer_c(
    p0: *mut wasm_foreign_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_foreign_set_host_info_with_finalizer(p0, p1, rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_foreign_set_host_info_with_finalizer(
    r: *mut wasm_foreign_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Foreign Objects

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_foreign_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_ref_as_foreign")]
pub unsafe extern "C" fn wasm_ref_as_foreign_c(p0: *mut wasm_ref_t) -> *mut wasm_foreign_t { wasm_ref_as_foreign(p0) }

pub unsafe fn wasm_ref_as_foreign(r: *mut wasm_ref_t) -> *mut wasm_foreign_t {
    // Foreign Objects

    hide_foreign_mut(reveal_ref_mut(r) as *mut Foreign)
}

#[unsafe(export_name = "wasm_ref_as_foreign_const")]
pub unsafe extern "C" fn wasm_ref_as_foreign_const_c(p0: *const wasm_ref_t) -> *const wasm_foreign_t {
    wasm_ref_as_foreign_const(p0)
}

pub unsafe fn wasm_ref_as_foreign_const(r: *const wasm_ref_t) -> *const wasm_foreign_t {
    // Foreign Objects

    hide_foreign(reveal_ref(r) as *const Foreign)
}

#[unsafe(export_name = "wasm_foreign_new")]
pub unsafe extern "C" fn wasm_foreign_new_c(p0: *mut wasm_store_t) -> *mut wasm_foreign_t { wasm_foreign_new(p0) }

pub unsafe fn wasm_foreign_new(store: *mut wasm_store_t) -> *mut wasm_foreign_t {
    release_foreign(&mut rt::scoped(Foreign::make(store as *mut Store)).0)
}

// Modules

#[inline]
pub unsafe fn hide_module(x: *const Module) -> *const wasm_module_t {
    // Modules

    x as *const wasm_module_t
}

#[inline]
pub unsafe fn hide_module_mut(x: *mut Module) -> *mut wasm_module_t {
    // Modules

    x as *mut wasm_module_t
}

#[inline]
pub unsafe fn hide_shared_module(x: *mut Shared) -> *mut wasm_shared_module_t {
    // Modules

    x as *mut wasm_shared_module_t
}

#[inline]
pub unsafe fn release_module(x: *mut unique_ptr<Module, destroyer>) -> *mut wasm_module_t {
    // Modules

    hide_module_mut(unique_ptr::<Module, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_shared_module(x: *mut unique_ptr<Shared, destroyer>) -> *mut wasm_shared_module_t {
    // Modules

    hide_shared_module(unique_ptr::<Shared, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_module(x: *const wasm_module_t) -> *const Module {
    // Modules

    x as *const Module
}

#[inline]
pub unsafe fn reveal_module_mut(x: *mut wasm_module_t) -> *mut Module {
    // Modules

    x as *mut Module
}

#[unsafe(export_name = "wasm_module_as_ref")]
pub unsafe extern "C" fn wasm_module_as_ref_c(p0: *mut wasm_module_t) -> *mut wasm_ref_t { wasm_module_as_ref(p0) }

pub unsafe fn wasm_module_as_ref(r: *mut wasm_module_t) -> *mut wasm_ref_t {
    // Modules

    hide_ref_mut(reveal_module_mut(r) as *mut Ref)
}

#[unsafe(export_name = "wasm_module_as_ref_const")]
pub unsafe extern "C" fn wasm_module_as_ref_const_c(p0: *const wasm_module_t) -> *const wasm_ref_t {
    wasm_module_as_ref_const(p0)
}

pub unsafe fn wasm_module_as_ref_const(r: *const wasm_module_t) -> *const wasm_ref_t {
    // Modules

    hide_ref(reveal_module(r) as *const Ref)
}

#[unsafe(export_name = "wasm_module_copy")]
pub unsafe extern "C" fn wasm_module_copy_c(p0: *const wasm_module_t) -> *mut wasm_module_t { wasm_module_copy(p0) }

pub unsafe fn wasm_module_copy(t: *const wasm_module_t) -> *mut wasm_module_t {
    // Modules

    release_module(&mut rt::scoped(Module::copy(t as *const Module)).0)
}

#[unsafe(export_name = "wasm_module_delete")]
pub unsafe extern "C" fn wasm_module_delete_c(p0: *mut wasm_module_t) { wasm_module_delete(p0) }

pub unsafe fn wasm_module_delete(x: *mut wasm_module_t) {
    // Modules

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[unsafe(export_name = "wasm_module_get_host_info")]
pub unsafe extern "C" fn wasm_module_get_host_info_c(p0: *const wasm_module_t) -> *mut rt::c_void {
    wasm_module_get_host_info(p0)
}

pub unsafe fn wasm_module_get_host_info(r: *const wasm_module_t) -> *mut rt::c_void {
    // Modules

    Ref::get_host_info(r as *const Ref)
}

#[unsafe(export_name = "wasm_module_same")]
pub unsafe extern "C" fn wasm_module_same_c(p0: *const wasm_module_t, p1: *const wasm_module_t) -> bool {
    wasm_module_same(p0, p1)
}

pub unsafe fn wasm_module_same(t1: *const wasm_module_t, t2: *const wasm_module_t) -> bool {
    // Modules

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

#[unsafe(export_name = "wasm_module_set_host_info")]
pub unsafe extern "C" fn wasm_module_set_host_info_c(p0: *mut wasm_module_t, p1: *mut rt::c_void) {
    wasm_module_set_host_info(p0, p1)
}

pub unsafe fn wasm_module_set_host_info(r: *mut wasm_module_t, info: *mut rt::c_void) {
    // Modules

    Ref::set_host_info(r as *mut Ref, info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_module_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_module_set_host_info_with_finalizer_c(
    p0: *mut wasm_module_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_module_set_host_info_with_finalizer(p0, p1, rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_module_set_host_info_with_finalizer(
    r: *mut wasm_module_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Modules

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_module_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_ref_as_module")]
pub unsafe extern "C" fn wasm_ref_as_module_c(p0: *mut wasm_ref_t) -> *mut wasm_module_t { wasm_ref_as_module(p0) }

pub unsafe fn wasm_ref_as_module(r: *mut wasm_ref_t) -> *mut wasm_module_t {
    // Modules

    hide_module_mut(reveal_ref_mut(r) as *mut Module)
}

#[unsafe(export_name = "wasm_ref_as_module_const")]
pub unsafe extern "C" fn wasm_ref_as_module_const_c(p0: *const wasm_ref_t) -> *const wasm_module_t {
    wasm_ref_as_module_const(p0)
}

pub unsafe fn wasm_ref_as_module_const(r: *const wasm_ref_t) -> *const wasm_module_t {
    // Modules

    hide_module(reveal_ref(r) as *const Module)
}

#[unsafe(export_name = "wasm_shared_module_delete")]
pub unsafe extern "C" fn wasm_shared_module_delete_c(p0: *mut wasm_shared_module_t) { wasm_shared_module_delete(p0) }

pub unsafe fn wasm_shared_module_delete(x: *mut wasm_shared_module_t) {
    // Modules

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_shared_module_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_module_validate")]
pub unsafe extern "C" fn wasm_module_validate_c(p0: *mut wasm_store_t, p1: *const wasm_byte_vec_t) -> bool {
    wasm_module_validate(p0, p1)
}

pub unsafe fn wasm_module_validate(store: *mut wasm_store_t, binary: *const wasm_byte_vec_t) -> bool {
    let mut binary_ = rt::room!(borrowed_vec);
    borrow_byte_vec(&raw mut binary_, binary);
    let _binary_ = rt::guard(&raw mut binary_);
    Module::validate(store as *mut Store, &raw const binary_.it)
}

#[unsafe(export_name = "wasm_module_new")]
pub unsafe extern "C" fn wasm_module_new_c(p0: *mut wasm_store_t, p1: *const wasm_byte_vec_t) -> *mut wasm_module_t {
    wasm_module_new(p0, p1)
}

pub unsafe fn wasm_module_new(store: *mut wasm_store_t, binary: *const wasm_byte_vec_t) -> *mut wasm_module_t {
    let mut binary_ = rt::room!(borrowed_vec);
    borrow_byte_vec(&raw mut binary_, binary);
    let _binary_ = rt::guard(&raw mut binary_);
    release_module(&mut rt::scoped(Module::make(store as *mut Store, &raw const binary_.it)).0)
}

#[unsafe(export_name = "wasm_module_imports")]
pub unsafe extern "C" fn wasm_module_imports_c(p0: *const wasm_module_t, p1: *mut wasm_importtype_vec_t) {
    wasm_module_imports(p0, p1)
}

pub unsafe fn wasm_module_imports(module: *const wasm_module_t, out: *mut wasm_importtype_vec_t) {
    {
        rt::temp!(t, vec<unique_ptr<ImportType, destroyer>>);
        Module::imports(t.p(), reveal_module(module));
        *out = release_importtype_vec(t.live());
    }
}

#[unsafe(export_name = "wasm_module_exports")]
pub unsafe extern "C" fn wasm_module_exports_c(p0: *const wasm_module_t, p1: *mut wasm_exporttype_vec_t) {
    wasm_module_exports(p0, p1)
}

pub unsafe fn wasm_module_exports(module: *const wasm_module_t, out: *mut wasm_exporttype_vec_t) {
    {
        rt::temp!(t, vec<unique_ptr<ExportType, destroyer>>);
        Module::exports(t.p(), reveal_module(module));
        *out = release_exporttype_vec(t.live());
    }
}

#[unsafe(export_name = "wasm_module_serialize")]
pub unsafe extern "C" fn wasm_module_serialize_c(p0: *const wasm_module_t, p1: *mut wasm_byte_vec_t) {
    wasm_module_serialize(p0, p1)
}

pub unsafe fn wasm_module_serialize(module: *const wasm_module_t, out: *mut wasm_byte_vec_t) {
    {
        rt::temp!(t, Name);
        Module::serialize(t.p(), reveal_module(module));
        *out = release_byte_vec(t.live());
    }
}

#[unsafe(export_name = "wasm_module_deserialize")]
pub unsafe extern "C" fn wasm_module_deserialize_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_byte_vec_t,
) -> *mut wasm_module_t {
    wasm_module_deserialize(p0, p1)
}

pub unsafe fn wasm_module_deserialize(store: *mut wasm_store_t, binary: *const wasm_byte_vec_t) -> *mut wasm_module_t {
    let mut binary_ = rt::room!(borrowed_vec);
    borrow_byte_vec(&raw mut binary_, binary);
    let _binary_ = rt::guard(&raw mut binary_);
    release_module(&mut rt::scoped(Module::deserialize(store as *mut Store, &raw const binary_.it)).0)
}

#[unsafe(export_name = "wasm_module_share")]
pub unsafe extern "C" fn wasm_module_share_c(p0: *const wasm_module_t) -> *mut wasm_shared_module_t {
    wasm_module_share(p0)
}

// Modules

pub unsafe fn wasm_module_share(module: *const wasm_module_t) -> *mut wasm_shared_module_t {
    release_shared_module(&mut rt::scoped(Module::share(reveal_module(module))).0)
}

#[unsafe(export_name = "wasm_module_obtain")]
pub unsafe extern "C" fn wasm_module_obtain_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_shared_module_t,
) -> *mut wasm_module_t {
    wasm_module_obtain(p0, p1)
}

// Modules

pub unsafe fn wasm_module_obtain(store: *mut wasm_store_t, shared: *const wasm_shared_module_t) -> *mut wasm_module_t {
    release_module(&mut rt::scoped(Module::obtain(store as *mut Store, shared as *const Shared)).0)
}

// Function Instances

#[inline]
pub unsafe fn hide_func(x: *const Func) -> *const wasm_func_t {
    // Function Instances

    x as *const wasm_func_t
}

#[inline]
pub unsafe fn hide_func_mut(x: *mut Func) -> *mut wasm_func_t {
    // Function Instances

    x as *mut wasm_func_t
}

#[inline]
pub unsafe fn release_func(x: *mut unique_ptr<Func, destroyer>) -> *mut wasm_func_t {
    // Function Instances

    hide_func_mut(unique_ptr::<Func, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_func(x: *const wasm_func_t) -> *const Func {
    // Function Instances

    x as *const Func
}

#[inline]
pub unsafe fn reveal_func_mut(x: *mut wasm_func_t) -> *mut Func {
    // Function Instances

    x as *mut Func
}

#[unsafe(export_name = "wasm_func_as_ref")]
pub unsafe extern "C" fn wasm_func_as_ref_c(p0: *mut wasm_func_t) -> *mut wasm_ref_t { wasm_func_as_ref(p0) }

pub unsafe fn wasm_func_as_ref(r: *mut wasm_func_t) -> *mut wasm_ref_t {
    // Function Instances

    hide_ref_mut(reveal_func_mut(r) as *mut Ref)
}

#[unsafe(export_name = "wasm_func_as_ref_const")]
pub unsafe extern "C" fn wasm_func_as_ref_const_c(p0: *const wasm_func_t) -> *const wasm_ref_t {
    wasm_func_as_ref_const(p0)
}

pub unsafe fn wasm_func_as_ref_const(r: *const wasm_func_t) -> *const wasm_ref_t {
    // Function Instances

    hide_ref(reveal_func(r) as *const Ref)
}

#[unsafe(export_name = "wasm_func_copy")]
pub unsafe extern "C" fn wasm_func_copy_c(p0: *const wasm_func_t) -> *mut wasm_func_t { wasm_func_copy(p0) }

pub unsafe fn wasm_func_copy(t: *const wasm_func_t) -> *mut wasm_func_t {
    // Function Instances

    release_func(&mut rt::scoped(Func::copy(t as *const Func)).0)
}

#[unsafe(export_name = "wasm_func_delete")]
pub unsafe extern "C" fn wasm_func_delete_c(p0: *mut wasm_func_t) { wasm_func_delete(p0) }

pub unsafe fn wasm_func_delete(x: *mut wasm_func_t) {
    // Function Instances

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[unsafe(export_name = "wasm_func_get_host_info")]
pub unsafe extern "C" fn wasm_func_get_host_info_c(p0: *const wasm_func_t) -> *mut rt::c_void {
    wasm_func_get_host_info(p0)
}

pub unsafe fn wasm_func_get_host_info(r: *const wasm_func_t) -> *mut rt::c_void {
    // Function Instances

    Ref::get_host_info(r as *const Ref)
}

#[unsafe(export_name = "wasm_func_same")]
pub unsafe extern "C" fn wasm_func_same_c(p0: *const wasm_func_t, p1: *const wasm_func_t) -> bool {
    wasm_func_same(p0, p1)
}

pub unsafe fn wasm_func_same(t1: *const wasm_func_t, t2: *const wasm_func_t) -> bool {
    // Function Instances

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

#[unsafe(export_name = "wasm_func_set_host_info")]
pub unsafe extern "C" fn wasm_func_set_host_info_c(p0: *mut wasm_func_t, p1: *mut rt::c_void) {
    wasm_func_set_host_info(p0, p1)
}

pub unsafe fn wasm_func_set_host_info(r: *mut wasm_func_t, info: *mut rt::c_void) {
    // Function Instances

    Ref::set_host_info(r as *mut Ref, info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_func_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_func_set_host_info_with_finalizer_c(
    p0: *mut wasm_func_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_func_set_host_info_with_finalizer(p0, p1, rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_func_set_host_info_with_finalizer(
    r: *mut wasm_func_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Function Instances

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_func_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_ref_as_func")]
pub unsafe extern "C" fn wasm_ref_as_func_c(p0: *mut wasm_ref_t) -> *mut wasm_func_t { wasm_ref_as_func(p0) }

pub unsafe fn wasm_ref_as_func(r: *mut wasm_ref_t) -> *mut wasm_func_t {
    // Function Instances

    hide_func_mut(reveal_ref_mut(r) as *mut Func)
}

#[unsafe(export_name = "wasm_ref_as_func_const")]
pub unsafe extern "C" fn wasm_ref_as_func_const_c(p0: *const wasm_ref_t) -> *const wasm_func_t {
    wasm_ref_as_func_const(p0)
}

pub unsafe fn wasm_ref_as_func_const(r: *const wasm_ref_t) -> *const wasm_func_t {
    // Function Instances

    hide_func(reveal_ref(r) as *const Func)
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_callback(
    env: *mut rt::c_void,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    let f: Option<unsafe fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t> =
        rt::fn_from_address(env as usize);
    adopt_trap(rt::known(f)(hide_val_vec_vec(args), hide_val_vec_vec_mut(results)))
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_callback_env_t {
    pub callback: Option<unsafe fn(*mut rt::c_void, *const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
    pub env: *mut rt::c_void,
    pub finalizer: Option<unsafe fn(*mut rt::c_void)>,
}

pub unsafe fn wasm_callback_with_env(
    env: *mut rt::c_void,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    let t = env as *mut wasm_callback_env_t;
    adopt_trap(rt::known((*t).callback)((*t).env, hide_val_vec_vec(args), hide_val_vec_vec_mut(results)))
}

pub unsafe fn wasm_callback_env_finalizer(env: *mut rt::c_void) {
    let t = env as *mut wasm_callback_env_t;
    if (*t).finalizer.is_some() {
        rt::known((*t).finalizer)((*t).env);
    }
    if !t.is_null() {
        rt::operator_delete(t as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_func_new")]
pub unsafe extern "C" fn wasm_func_new_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_functype_t,
    p2: Option<unsafe extern "C" fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
) -> *mut wasm_func_t {
    wasm_func_new(p0, p1, rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_func_new(
    store: *mut wasm_store_t,
    type_: *const wasm_functype_t,
    callback: Option<unsafe fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
) -> *mut wasm_func_t {
    release_func(
        &mut rt::scoped(Func::make_with_env(
            store as *mut Store,
            type_ as *const FuncType,
            Some(wasm_callback),
            rt::fn_address(callback) as *mut rt::c_void,
            None,
        ))
        .0,
    )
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
    wasm_func_new_with_env(p0, p1, rt::plain_callback(p2), p3, rt::plain_callback(p4))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_func_new_with_env(
    store: *mut wasm_store_t,
    type_: *const wasm_functype_t,
    callback: Option<unsafe fn(*mut rt::c_void, *const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
    env: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) -> *mut wasm_func_t {
    let env2 = rt::new_at(
        rt::operator_new(size_of::<wasm_callback_env_t>()) as *mut wasm_callback_env_t,
        wasm_callback_env_t { callback, env, finalizer },
    );
    release_func(
        &mut rt::scoped(Func::make_with_env(
            store as *mut Store,
            type_ as *const FuncType,
            Some(wasm_callback_with_env),
            env2 as *mut rt::c_void,
            Some(wasm_callback_env_finalizer),
        ))
        .0,
    )
}

#[unsafe(export_name = "wasm_func_type")]
pub unsafe extern "C" fn wasm_func_type_c(p0: *const wasm_func_t) -> *mut wasm_functype_t { wasm_func_type(p0) }

pub unsafe fn wasm_func_type(func: *const wasm_func_t) -> *mut wasm_functype_t {
    release_functype(&mut rt::scoped(Func::type_(func as *const Func)).0)
}

#[unsafe(export_name = "wasm_func_param_arity")]
pub unsafe extern "C" fn wasm_func_param_arity_c(p0: *const wasm_func_t) -> usize { wasm_func_param_arity(p0) }

pub unsafe fn wasm_func_param_arity(func: *const wasm_func_t) -> usize { Func::param_arity(func as *const Func) }

#[unsafe(export_name = "wasm_func_result_arity")]
pub unsafe extern "C" fn wasm_func_result_arity_c(p0: *const wasm_func_t) -> usize { wasm_func_result_arity(p0) }

pub unsafe fn wasm_func_result_arity(func: *const wasm_func_t) -> usize { Func::result_arity(func as *const Func) }

#[unsafe(export_name = "wasm_func_call")]
pub unsafe extern "C" fn wasm_func_call_c(
    p0: *const wasm_func_t,
    p1: *const wasm_val_vec_t,
    p2: *mut wasm_val_vec_t,
) -> *mut wasm_trap_t {
    wasm_func_call(p0, p1, p2)
}

pub unsafe fn wasm_func_call(
    func: *const wasm_func_t,
    args: *const wasm_val_vec_t,
    results: *mut wasm_val_vec_t,
) -> *mut wasm_trap_t {
    let mut v8_results = rt::room!(vec<Val>);
    adopt_val_vec_mut(&raw mut v8_results, results);
    let _v8_results = rt::guard(&raw mut v8_results);
    let ret_: *mut wasm_trap_t = {
        rt::temp!(t, vec<Val>);
        rt::temp!(t_2, unique_ptr<Trap, destroyer>);
        adopt_val_vec(t.p(), args);
        *t_2.p() = Func::call(func as *const Func, t.live(), &raw mut v8_results);
        release_trap(t_2.live())
    };
    *results = release_val_vec(&raw mut v8_results);
    ret_
}

// Global Instances

#[inline]
pub unsafe fn hide_global(x: *const Global) -> *const wasm_global_t {
    // Global Instances

    x as *const wasm_global_t
}

#[inline]
pub unsafe fn hide_global_mut(x: *mut Global) -> *mut wasm_global_t {
    // Global Instances

    x as *mut wasm_global_t
}

#[inline]
pub unsafe fn release_global(x: *mut unique_ptr<Global, destroyer>) -> *mut wasm_global_t {
    // Global Instances

    hide_global_mut(unique_ptr::<Global, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_global(x: *const wasm_global_t) -> *const Global {
    // Global Instances

    x as *const Global
}

#[inline]
pub unsafe fn reveal_global_mut(x: *mut wasm_global_t) -> *mut Global {
    // Global Instances

    x as *mut Global
}

#[unsafe(export_name = "wasm_global_as_ref")]
pub unsafe extern "C" fn wasm_global_as_ref_c(p0: *mut wasm_global_t) -> *mut wasm_ref_t { wasm_global_as_ref(p0) }

pub unsafe fn wasm_global_as_ref(r: *mut wasm_global_t) -> *mut wasm_ref_t {
    // Global Instances

    hide_ref_mut(reveal_global_mut(r) as *mut Ref)
}

#[unsafe(export_name = "wasm_global_as_ref_const")]
pub unsafe extern "C" fn wasm_global_as_ref_const_c(p0: *const wasm_global_t) -> *const wasm_ref_t {
    wasm_global_as_ref_const(p0)
}

pub unsafe fn wasm_global_as_ref_const(r: *const wasm_global_t) -> *const wasm_ref_t {
    // Global Instances

    hide_ref(reveal_global(r) as *const Ref)
}

#[unsafe(export_name = "wasm_global_copy")]
pub unsafe extern "C" fn wasm_global_copy_c(p0: *const wasm_global_t) -> *mut wasm_global_t { wasm_global_copy(p0) }

pub unsafe fn wasm_global_copy(t: *const wasm_global_t) -> *mut wasm_global_t {
    // Global Instances

    release_global(&mut rt::scoped(Global::copy(t as *const Global)).0)
}

#[unsafe(export_name = "wasm_global_delete")]
pub unsafe extern "C" fn wasm_global_delete_c(p0: *mut wasm_global_t) { wasm_global_delete(p0) }

pub unsafe fn wasm_global_delete(x: *mut wasm_global_t) {
    // Global Instances

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[unsafe(export_name = "wasm_global_get_host_info")]
pub unsafe extern "C" fn wasm_global_get_host_info_c(p0: *const wasm_global_t) -> *mut rt::c_void {
    wasm_global_get_host_info(p0)
}

pub unsafe fn wasm_global_get_host_info(r: *const wasm_global_t) -> *mut rt::c_void {
    // Global Instances

    Ref::get_host_info(r as *const Ref)
}

#[unsafe(export_name = "wasm_global_same")]
pub unsafe extern "C" fn wasm_global_same_c(p0: *const wasm_global_t, p1: *const wasm_global_t) -> bool {
    wasm_global_same(p0, p1)
}

pub unsafe fn wasm_global_same(t1: *const wasm_global_t, t2: *const wasm_global_t) -> bool {
    // Global Instances

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

#[unsafe(export_name = "wasm_global_set_host_info")]
pub unsafe extern "C" fn wasm_global_set_host_info_c(p0: *mut wasm_global_t, p1: *mut rt::c_void) {
    wasm_global_set_host_info(p0, p1)
}

pub unsafe fn wasm_global_set_host_info(r: *mut wasm_global_t, info: *mut rt::c_void) {
    // Global Instances

    Ref::set_host_info(r as *mut Ref, info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_global_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_global_set_host_info_with_finalizer_c(
    p0: *mut wasm_global_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_global_set_host_info_with_finalizer(p0, p1, rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_global_set_host_info_with_finalizer(
    r: *mut wasm_global_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Global Instances

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_global_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_ref_as_global")]
pub unsafe extern "C" fn wasm_ref_as_global_c(p0: *mut wasm_ref_t) -> *mut wasm_global_t { wasm_ref_as_global(p0) }

pub unsafe fn wasm_ref_as_global(r: *mut wasm_ref_t) -> *mut wasm_global_t {
    // Global Instances

    hide_global_mut(reveal_ref_mut(r) as *mut Global)
}

#[unsafe(export_name = "wasm_ref_as_global_const")]
pub unsafe extern "C" fn wasm_ref_as_global_const_c(p0: *const wasm_ref_t) -> *const wasm_global_t {
    wasm_ref_as_global_const(p0)
}

pub unsafe fn wasm_ref_as_global_const(r: *const wasm_ref_t) -> *const wasm_global_t {
    // Global Instances

    hide_global(reveal_ref(r) as *const Global)
}

#[unsafe(export_name = "wasm_global_new")]
pub unsafe extern "C" fn wasm_global_new_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_globaltype_t,
    p2: *const wasm_val_t,
) -> *mut wasm_global_t {
    wasm_global_new(p0, p1, p2)
}

pub unsafe fn wasm_global_new(
    store: *mut wasm_store_t,
    type_: *const wasm_globaltype_t,
    val: *const wasm_val_t,
) -> *mut wasm_global_t {
    let mut val_ = rt::room!(borrowed_val);
    borrow_val(&raw mut val_, val);
    let _val_ = rt::guard(&raw mut val_);
    release_global(&mut rt::scoped(Global::make(store as *mut Store, type_ as *const GlobalType, &raw const val_.it)).0)
}

#[unsafe(export_name = "wasm_global_type")]
pub unsafe extern "C" fn wasm_global_type_c(p0: *const wasm_global_t) -> *mut wasm_globaltype_t { wasm_global_type(p0) }

pub unsafe fn wasm_global_type(global: *const wasm_global_t) -> *mut wasm_globaltype_t {
    release_globaltype(&mut rt::scoped(Global::type_(global as *const Global)).0)
}

#[unsafe(export_name = "wasm_global_get")]
pub unsafe extern "C" fn wasm_global_get_c(p0: *const wasm_global_t, p1: *mut wasm_val_t) { wasm_global_get(p0, p1) }

pub unsafe fn wasm_global_get(global: *const wasm_global_t, out: *mut wasm_val_t) {
    {
        rt::temp!(t, Val);
        Global::get(t.p(), global as *const Global);
        *out = release_val(t.live());
    }
}

#[unsafe(export_name = "wasm_global_set")]
pub unsafe extern "C" fn wasm_global_set_c(p0: *mut wasm_global_t, p1: *const wasm_val_t) { wasm_global_set(p0, p1) }

pub unsafe fn wasm_global_set(global: *mut wasm_global_t, val: *const wasm_val_t) {
    let mut val_ = rt::room!(borrowed_val);
    borrow_val(&raw mut val_, val);
    let _val_ = rt::guard(&raw mut val_);
    Global::set(global as *mut Global, &raw const val_.it);
}

// Table Instances

#[inline]
pub unsafe fn hide_table(x: *const Table) -> *const wasm_table_t {
    // Table Instances

    x as *const wasm_table_t
}

#[inline]
pub unsafe fn hide_table_mut(x: *mut Table) -> *mut wasm_table_t {
    // Table Instances

    x as *mut wasm_table_t
}

#[inline]
pub unsafe fn release_table(x: *mut unique_ptr<Table, destroyer>) -> *mut wasm_table_t {
    // Table Instances

    hide_table_mut(unique_ptr::<Table, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_table(x: *const wasm_table_t) -> *const Table {
    // Table Instances

    x as *const Table
}

#[inline]
pub unsafe fn reveal_table_mut(x: *mut wasm_table_t) -> *mut Table {
    // Table Instances

    x as *mut Table
}

#[unsafe(export_name = "wasm_ref_as_table")]
pub unsafe extern "C" fn wasm_ref_as_table_c(p0: *mut wasm_ref_t) -> *mut wasm_table_t { wasm_ref_as_table(p0) }

pub unsafe fn wasm_ref_as_table(r: *mut wasm_ref_t) -> *mut wasm_table_t {
    // Table Instances

    hide_table_mut(reveal_ref_mut(r) as *mut Table)
}

#[unsafe(export_name = "wasm_ref_as_table_const")]
pub unsafe extern "C" fn wasm_ref_as_table_const_c(p0: *const wasm_ref_t) -> *const wasm_table_t {
    wasm_ref_as_table_const(p0)
}

pub unsafe fn wasm_ref_as_table_const(r: *const wasm_ref_t) -> *const wasm_table_t {
    // Table Instances

    hide_table(reveal_ref(r) as *const Table)
}

#[unsafe(export_name = "wasm_table_as_ref")]
pub unsafe extern "C" fn wasm_table_as_ref_c(p0: *mut wasm_table_t) -> *mut wasm_ref_t { wasm_table_as_ref(p0) }

pub unsafe fn wasm_table_as_ref(r: *mut wasm_table_t) -> *mut wasm_ref_t {
    // Table Instances

    hide_ref_mut(reveal_table_mut(r) as *mut Ref)
}

#[unsafe(export_name = "wasm_table_as_ref_const")]
pub unsafe extern "C" fn wasm_table_as_ref_const_c(p0: *const wasm_table_t) -> *const wasm_ref_t {
    wasm_table_as_ref_const(p0)
}

pub unsafe fn wasm_table_as_ref_const(r: *const wasm_table_t) -> *const wasm_ref_t {
    // Table Instances

    hide_ref(reveal_table(r) as *const Ref)
}

#[unsafe(export_name = "wasm_table_copy")]
pub unsafe extern "C" fn wasm_table_copy_c(p0: *const wasm_table_t) -> *mut wasm_table_t { wasm_table_copy(p0) }

pub unsafe fn wasm_table_copy(t: *const wasm_table_t) -> *mut wasm_table_t {
    // Table Instances

    release_table(&mut rt::scoped(Table::copy(t as *const Table)).0)
}

#[unsafe(export_name = "wasm_table_delete")]
pub unsafe extern "C" fn wasm_table_delete_c(p0: *mut wasm_table_t) { wasm_table_delete(p0) }

pub unsafe fn wasm_table_delete(x: *mut wasm_table_t) {
    // Table Instances

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[unsafe(export_name = "wasm_table_get_host_info")]
pub unsafe extern "C" fn wasm_table_get_host_info_c(p0: *const wasm_table_t) -> *mut rt::c_void {
    wasm_table_get_host_info(p0)
}

pub unsafe fn wasm_table_get_host_info(r: *const wasm_table_t) -> *mut rt::c_void {
    // Table Instances

    Ref::get_host_info(r as *const Ref)
}

#[unsafe(export_name = "wasm_table_same")]
pub unsafe extern "C" fn wasm_table_same_c(p0: *const wasm_table_t, p1: *const wasm_table_t) -> bool {
    wasm_table_same(p0, p1)
}

pub unsafe fn wasm_table_same(t1: *const wasm_table_t, t2: *const wasm_table_t) -> bool {
    // Table Instances

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

#[unsafe(export_name = "wasm_table_set_host_info")]
pub unsafe extern "C" fn wasm_table_set_host_info_c(p0: *mut wasm_table_t, p1: *mut rt::c_void) {
    wasm_table_set_host_info(p0, p1)
}

pub unsafe fn wasm_table_set_host_info(r: *mut wasm_table_t, info: *mut rt::c_void) {
    // Table Instances

    Ref::set_host_info(r as *mut Ref, info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_table_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_table_set_host_info_with_finalizer_c(
    p0: *mut wasm_table_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_table_set_host_info_with_finalizer(p0, p1, rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_table_set_host_info_with_finalizer(
    r: *mut wasm_table_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Table Instances

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_table_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_table_new")]
pub unsafe extern "C" fn wasm_table_new_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_tabletype_t,
    p2: *mut wasm_ref_t,
) -> *mut wasm_table_t {
    wasm_table_new(p0, p1, p2)
}

pub unsafe fn wasm_table_new(
    store: *mut wasm_store_t,
    type_: *const wasm_tabletype_t,
    ref_: *mut wasm_ref_t,
) -> *mut wasm_table_t {
    release_table(&mut rt::scoped(Table::make(store as *mut Store, type_ as *const TableType, ref_ as *const Ref)).0)
}

#[unsafe(export_name = "wasm_table_type")]
pub unsafe extern "C" fn wasm_table_type_c(p0: *const wasm_table_t) -> *mut wasm_tabletype_t { wasm_table_type(p0) }

pub unsafe fn wasm_table_type(table: *const wasm_table_t) -> *mut wasm_tabletype_t {
    release_tabletype(&mut rt::scoped(Table::type_(table as *const Table)).0)
}

#[unsafe(export_name = "wasm_table_get")]
pub unsafe extern "C" fn wasm_table_get_c(p0: *const wasm_table_t, p1: u32) -> *mut wasm_ref_t {
    wasm_table_get(p0, p1)
}

pub unsafe fn wasm_table_get(table: *const wasm_table_t, index: u32) -> *mut wasm_ref_t {
    release_ref(&mut rt::scoped(Table::get(table as *const Table, index)).0)
}

#[unsafe(export_name = "wasm_table_set")]
pub unsafe extern "C" fn wasm_table_set_c(p0: *mut wasm_table_t, p1: u32, p2: *mut wasm_ref_t) -> bool {
    wasm_table_set(p0, p1, p2)
}

pub unsafe fn wasm_table_set(table: *mut wasm_table_t, index: u32, ref_: *mut wasm_ref_t) -> bool {
    Table::set(table as *mut Table, index, ref_ as *const Ref)
}

#[unsafe(export_name = "wasm_table_size")]
pub unsafe extern "C" fn wasm_table_size_c(p0: *const wasm_table_t) -> u32 { wasm_table_size(p0) }

pub unsafe fn wasm_table_size(table: *const wasm_table_t) -> u32 { Table::size(table as *const Table) }

#[unsafe(export_name = "wasm_table_grow")]
pub unsafe extern "C" fn wasm_table_grow_c(p0: *mut wasm_table_t, p1: u32, p2: *mut wasm_ref_t) -> bool {
    wasm_table_grow(p0, p1, p2)
}

pub unsafe fn wasm_table_grow(table: *mut wasm_table_t, delta: u32, ref_: *mut wasm_ref_t) -> bool {
    Table::grow(table as *mut Table, delta, ref_ as *const Ref)
}

// Memory Instances

#[inline]
pub unsafe fn hide_memory(x: *const Memory) -> *const wasm_memory_t {
    // Memory Instances

    x as *const wasm_memory_t
}

#[inline]
pub unsafe fn hide_memory_mut(x: *mut Memory) -> *mut wasm_memory_t {
    // Memory Instances

    x as *mut wasm_memory_t
}

#[inline]
pub unsafe fn release_memory(x: *mut unique_ptr<Memory, destroyer>) -> *mut wasm_memory_t {
    // Memory Instances

    hide_memory_mut(unique_ptr::<Memory, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_memory(x: *const wasm_memory_t) -> *const Memory {
    // Memory Instances

    x as *const Memory
}

#[inline]
pub unsafe fn reveal_memory_mut(x: *mut wasm_memory_t) -> *mut Memory {
    // Memory Instances

    x as *mut Memory
}

#[unsafe(export_name = "wasm_memory_as_ref")]
pub unsafe extern "C" fn wasm_memory_as_ref_c(p0: *mut wasm_memory_t) -> *mut wasm_ref_t { wasm_memory_as_ref(p0) }

pub unsafe fn wasm_memory_as_ref(r: *mut wasm_memory_t) -> *mut wasm_ref_t {
    // Memory Instances

    hide_ref_mut(reveal_memory_mut(r) as *mut Ref)
}

#[unsafe(export_name = "wasm_memory_as_ref_const")]
pub unsafe extern "C" fn wasm_memory_as_ref_const_c(p0: *const wasm_memory_t) -> *const wasm_ref_t {
    wasm_memory_as_ref_const(p0)
}

pub unsafe fn wasm_memory_as_ref_const(r: *const wasm_memory_t) -> *const wasm_ref_t {
    // Memory Instances

    hide_ref(reveal_memory(r) as *const Ref)
}

#[unsafe(export_name = "wasm_memory_copy")]
pub unsafe extern "C" fn wasm_memory_copy_c(p0: *const wasm_memory_t) -> *mut wasm_memory_t { wasm_memory_copy(p0) }

pub unsafe fn wasm_memory_copy(t: *const wasm_memory_t) -> *mut wasm_memory_t {
    // Memory Instances

    release_memory(&mut rt::scoped(Memory::copy(t as *const Memory)).0)
}

#[unsafe(export_name = "wasm_memory_delete")]
pub unsafe extern "C" fn wasm_memory_delete_c(p0: *mut wasm_memory_t) { wasm_memory_delete(p0) }

pub unsafe fn wasm_memory_delete(x: *mut wasm_memory_t) {
    // Memory Instances

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[unsafe(export_name = "wasm_memory_get_host_info")]
pub unsafe extern "C" fn wasm_memory_get_host_info_c(p0: *const wasm_memory_t) -> *mut rt::c_void {
    wasm_memory_get_host_info(p0)
}

pub unsafe fn wasm_memory_get_host_info(r: *const wasm_memory_t) -> *mut rt::c_void {
    // Memory Instances

    Ref::get_host_info(r as *const Ref)
}

#[unsafe(export_name = "wasm_memory_same")]
pub unsafe extern "C" fn wasm_memory_same_c(p0: *const wasm_memory_t, p1: *const wasm_memory_t) -> bool {
    wasm_memory_same(p0, p1)
}

pub unsafe fn wasm_memory_same(t1: *const wasm_memory_t, t2: *const wasm_memory_t) -> bool {
    // Memory Instances

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

#[unsafe(export_name = "wasm_memory_set_host_info")]
pub unsafe extern "C" fn wasm_memory_set_host_info_c(p0: *mut wasm_memory_t, p1: *mut rt::c_void) {
    wasm_memory_set_host_info(p0, p1)
}

pub unsafe fn wasm_memory_set_host_info(r: *mut wasm_memory_t, info: *mut rt::c_void) {
    // Memory Instances

    Ref::set_host_info(r as *mut Ref, info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_memory_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_memory_set_host_info_with_finalizer_c(
    p0: *mut wasm_memory_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_memory_set_host_info_with_finalizer(p0, p1, rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_memory_set_host_info_with_finalizer(
    r: *mut wasm_memory_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Memory Instances

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_memory_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_ref_as_memory")]
pub unsafe extern "C" fn wasm_ref_as_memory_c(p0: *mut wasm_ref_t) -> *mut wasm_memory_t { wasm_ref_as_memory(p0) }

pub unsafe fn wasm_ref_as_memory(r: *mut wasm_ref_t) -> *mut wasm_memory_t {
    // Memory Instances

    hide_memory_mut(reveal_ref_mut(r) as *mut Memory)
}

#[unsafe(export_name = "wasm_ref_as_memory_const")]
pub unsafe extern "C" fn wasm_ref_as_memory_const_c(p0: *const wasm_ref_t) -> *const wasm_memory_t {
    wasm_ref_as_memory_const(p0)
}

pub unsafe fn wasm_ref_as_memory_const(r: *const wasm_ref_t) -> *const wasm_memory_t {
    // Memory Instances

    hide_memory(reveal_ref(r) as *const Memory)
}

#[unsafe(export_name = "wasm_memory_new")]
pub unsafe extern "C" fn wasm_memory_new_c(p0: *mut wasm_store_t, p1: *const wasm_memorytype_t) -> *mut wasm_memory_t {
    wasm_memory_new(p0, p1)
}

pub unsafe fn wasm_memory_new(store: *mut wasm_store_t, type_: *const wasm_memorytype_t) -> *mut wasm_memory_t {
    release_memory(&mut rt::scoped(Memory::make(store as *mut Store, type_ as *const MemoryType)).0)
}

#[unsafe(export_name = "wasm_memory_type")]
pub unsafe extern "C" fn wasm_memory_type_c(p0: *const wasm_memory_t) -> *mut wasm_memorytype_t { wasm_memory_type(p0) }

pub unsafe fn wasm_memory_type(memory: *const wasm_memory_t) -> *mut wasm_memorytype_t {
    release_memorytype(&mut rt::scoped(Memory::type_(memory as *const Memory)).0)
}

#[unsafe(export_name = "wasm_memory_data")]
pub unsafe extern "C" fn wasm_memory_data_c(p0: *mut wasm_memory_t) -> *mut i8 { wasm_memory_data(p0) }

pub unsafe fn wasm_memory_data(memory: *mut wasm_memory_t) -> *mut i8 { Memory::data(memory as *const Memory) }

#[unsafe(export_name = "wasm_memory_data_size")]
pub unsafe extern "C" fn wasm_memory_data_size_c(p0: *const wasm_memory_t) -> usize { wasm_memory_data_size(p0) }

pub unsafe fn wasm_memory_data_size(memory: *const wasm_memory_t) -> usize {
    Memory::data_size(memory as *const Memory)
}

#[unsafe(export_name = "wasm_memory_size")]
pub unsafe extern "C" fn wasm_memory_size_c(p0: *const wasm_memory_t) -> u32 { wasm_memory_size(p0) }

pub unsafe fn wasm_memory_size(memory: *const wasm_memory_t) -> u32 { Memory::size(memory as *const Memory) }

#[unsafe(export_name = "wasm_memory_grow")]
pub unsafe extern "C" fn wasm_memory_grow_c(p0: *mut wasm_memory_t, p1: u32) -> bool { wasm_memory_grow(p0, p1) }

pub unsafe fn wasm_memory_grow(memory: *mut wasm_memory_t, delta: u32) -> bool {
    Memory::grow(memory as *mut Memory, delta)
}

// Externals

#[inline]
pub unsafe fn adopt_extern(x: *mut wasm_extern_t) -> unique_ptr<Extern, destroyer> {
    // Externals

    unique_ptr::<Extern, destroyer>::from_unique_ptr::<wasm_extern_t>(&mut rt::scoped(make_own::<wasm_extern_t>(x)).0)
}

#[inline]
pub unsafe fn hide_extern(x: *const Extern) -> *const wasm_extern_t {
    // Externals

    x as *const wasm_extern_t
}

#[inline]
pub unsafe fn hide_extern_mut(x: *mut Extern) -> *mut wasm_extern_t {
    // Externals

    x as *mut wasm_extern_t
}

#[inline]
pub unsafe fn release_extern(x: *mut unique_ptr<Extern, destroyer>) -> *mut wasm_extern_t {
    // Externals

    hide_extern_mut(unique_ptr::<Extern, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_extern(x: *const wasm_extern_t) -> *const Extern {
    // Externals

    x as *const Extern
}

#[inline]
pub unsafe fn reveal_extern_mut(x: *mut wasm_extern_t) -> *mut Extern {
    // Externals

    x as *mut Extern
}

#[unsafe(export_name = "wasm_extern_as_ref")]
pub unsafe extern "C" fn wasm_extern_as_ref_c(p0: *mut wasm_extern_t) -> *mut wasm_ref_t { wasm_extern_as_ref(p0) }

pub unsafe fn wasm_extern_as_ref(r: *mut wasm_extern_t) -> *mut wasm_ref_t {
    // Externals

    hide_ref_mut(reveal_extern_mut(r) as *mut Ref)
}

#[unsafe(export_name = "wasm_extern_as_ref_const")]
pub unsafe extern "C" fn wasm_extern_as_ref_const_c(p0: *const wasm_extern_t) -> *const wasm_ref_t {
    wasm_extern_as_ref_const(p0)
}

pub unsafe fn wasm_extern_as_ref_const(r: *const wasm_extern_t) -> *const wasm_ref_t {
    // Externals

    hide_ref(reveal_extern(r) as *const Ref)
}

#[unsafe(export_name = "wasm_extern_copy")]
pub unsafe extern "C" fn wasm_extern_copy_c(p0: *const wasm_extern_t) -> *mut wasm_extern_t { wasm_extern_copy(p0) }

pub unsafe fn wasm_extern_copy(t: *const wasm_extern_t) -> *mut wasm_extern_t {
    // Externals

    release_extern(&mut rt::scoped(Extern::copy(t as *const Extern)).0)
}

#[unsafe(export_name = "wasm_extern_delete")]
pub unsafe extern "C" fn wasm_extern_delete_c(p0: *mut wasm_extern_t) { wasm_extern_delete(p0) }

pub unsafe fn wasm_extern_delete(x: *mut wasm_extern_t) {
    // Externals

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[unsafe(export_name = "wasm_extern_get_host_info")]
pub unsafe extern "C" fn wasm_extern_get_host_info_c(p0: *const wasm_extern_t) -> *mut rt::c_void {
    wasm_extern_get_host_info(p0)
}

pub unsafe fn wasm_extern_get_host_info(r: *const wasm_extern_t) -> *mut rt::c_void {
    // Externals

    Ref::get_host_info(r as *const Ref)
}

#[unsafe(export_name = "wasm_extern_same")]
pub unsafe extern "C" fn wasm_extern_same_c(p0: *const wasm_extern_t, p1: *const wasm_extern_t) -> bool {
    wasm_extern_same(p0, p1)
}

pub unsafe fn wasm_extern_same(t1: *const wasm_extern_t, t2: *const wasm_extern_t) -> bool {
    // Externals

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

#[unsafe(export_name = "wasm_extern_set_host_info")]
pub unsafe extern "C" fn wasm_extern_set_host_info_c(p0: *mut wasm_extern_t, p1: *mut rt::c_void) {
    wasm_extern_set_host_info(p0, p1)
}

pub unsafe fn wasm_extern_set_host_info(r: *mut wasm_extern_t, info: *mut rt::c_void) {
    // Externals

    Ref::set_host_info(r as *mut Ref, info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_extern_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_extern_set_host_info_with_finalizer_c(
    p0: *mut wasm_extern_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_extern_set_host_info_with_finalizer(p0, p1, rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_extern_set_host_info_with_finalizer(
    r: *mut wasm_extern_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Externals

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_extern_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_ref_as_extern")]
pub unsafe extern "C" fn wasm_ref_as_extern_c(p0: *mut wasm_ref_t) -> *mut wasm_extern_t { wasm_ref_as_extern(p0) }

pub unsafe fn wasm_ref_as_extern(r: *mut wasm_ref_t) -> *mut wasm_extern_t {
    // Externals

    hide_extern_mut(reveal_ref_mut(r) as *mut Extern)
}

#[unsafe(export_name = "wasm_ref_as_extern_const")]
pub unsafe extern "C" fn wasm_ref_as_extern_const_c(p0: *const wasm_ref_t) -> *const wasm_extern_t {
    wasm_ref_as_extern_const(p0)
}

pub unsafe fn wasm_ref_as_extern_const(r: *const wasm_ref_t) -> *const wasm_extern_t {
    // Externals

    hide_extern(reveal_ref(r) as *const Extern)
}

#[inline]
pub unsafe fn adopt_extern_vec(ret: *mut vec<unique_ptr<Extern, destroyer>>, v: *mut wasm_extern_vec_t) {
    vec::<unique_ptr<Extern, destroyer>>::adopt(ret, (*v).size, reveal_extern_vec((*v).data));
}

#[inline]
pub unsafe fn hide_extern_vec(v: *mut unique_ptr<Extern, destroyer>) -> *mut *mut wasm_extern_t {
    v as *mut *mut wasm_extern_t
}

#[inline]
pub unsafe fn release_extern_vec(v: *mut vec<unique_ptr<Extern, destroyer>>) -> wasm_extern_vec_t {
    let v2 = wasm_extern_vec_t {
        size: vec::<unique_ptr<Extern, destroyer>>::size(v),
        data: hide_extern_vec(vec::<unique_ptr<Extern, destroyer>>::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_extern_vec(v: *mut *mut wasm_extern_t) -> *mut unique_ptr<Extern, destroyer> {
    v as *mut unique_ptr<Extern, destroyer>
}

#[unsafe(export_name = "wasm_extern_vec_copy")]
pub unsafe extern "C" fn wasm_extern_vec_copy_c(p0: *mut wasm_extern_vec_t, p1: *const wasm_extern_vec_t) {
    wasm_extern_vec_copy(p0, p1)
}

pub unsafe fn wasm_extern_vec_copy(out: *mut wasm_extern_vec_t, v: *const wasm_extern_vec_t) {
    let mut v2 = rt::room!(vec<unique_ptr<Extern, destroyer>>);
    vec::<unique_ptr<Extern, destroyer>>::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<Extern, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<Extern, destroyer>);
            *t.p() = adopt_extern(wasm_extern_copy(*(*v).data.add(i)));
            let a = t.live();
            unique_ptr::<Extern, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<Extern, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_extern_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_extern_vec_delete")]
pub unsafe extern "C" fn wasm_extern_vec_delete_c(p0: *mut wasm_extern_vec_t) { wasm_extern_vec_delete(p0) }

pub unsafe fn wasm_extern_vec_delete(v: *mut wasm_extern_vec_t) {
    {
        rt::temp!(t, vec<unique_ptr<Extern, destroyer>>);
        adopt_extern_vec(t.p(), v);
        t.live();
    }
}

#[unsafe(export_name = "wasm_extern_vec_new")]
pub unsafe extern "C" fn wasm_extern_vec_new_c(p0: *mut wasm_extern_vec_t, p1: usize, p2: *const *mut wasm_extern_t) {
    wasm_extern_vec_new(p0, p1, p2)
}

pub unsafe fn wasm_extern_vec_new(out: *mut wasm_extern_vec_t, size: usize, data: *const *mut wasm_extern_t) {
    let mut v2 = rt::room!(vec<unique_ptr<Extern, destroyer>>);
    vec::<unique_ptr<Extern, destroyer>>::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<unique_ptr<Extern, destroyer>>::size(&raw const v2) {
        {
            rt::temp!(t, unique_ptr<Extern, destroyer>);
            *t.p() = adopt_extern(*data.add(i));
            let a = t.live();
            unique_ptr::<Extern, destroyer>::assign_move::<(), (), ()>(
                vec::<unique_ptr<Extern, destroyer>>::index_mut(&raw mut v2, i),
                a,
            );
        }
        i += 1;
    }
    *out = release_extern_vec(&raw mut v2);
}

#[unsafe(export_name = "wasm_extern_vec_new_empty")]
pub unsafe extern "C" fn wasm_extern_vec_new_empty_c(p0: *mut wasm_extern_vec_t) { wasm_extern_vec_new_empty(p0) }

pub unsafe fn wasm_extern_vec_new_empty(out: *mut wasm_extern_vec_t) { wasm_extern_vec_new_uninitialized(out, 0); }

#[unsafe(export_name = "wasm_extern_vec_new_uninitialized")]
pub unsafe extern "C" fn wasm_extern_vec_new_uninitialized_c(p0: *mut wasm_extern_vec_t, p1: usize) {
    wasm_extern_vec_new_uninitialized(p0, p1)
}

pub unsafe fn wasm_extern_vec_new_uninitialized(out: *mut wasm_extern_vec_t, size: usize) {
    {
        rt::temp!(t, vec<unique_ptr<Extern, destroyer>>);
        vec::<unique_ptr<Extern, destroyer>>::make_uninitialized(t.p(), size);
        *out = release_extern_vec(t.live());
    }
}

#[unsafe(export_name = "wasm_extern_kind")]
pub unsafe extern "C" fn wasm_extern_kind_c(p0: *const wasm_extern_t) -> u8 { wasm_extern_kind(p0) }

pub unsafe fn wasm_extern_kind(external: *const wasm_extern_t) -> u8 {
    hide_externkind(Extern::kind(external as *const Extern))
}

#[unsafe(export_name = "wasm_extern_type")]
pub unsafe extern "C" fn wasm_extern_type_c(p0: *const wasm_extern_t) -> *mut wasm_externtype_t { wasm_extern_type(p0) }

pub unsafe fn wasm_extern_type(external: *const wasm_extern_t) -> *mut wasm_externtype_t {
    release_externtype(&mut rt::scoped(Extern::type_(external as *const Extern)).0)
}

#[unsafe(export_name = "wasm_func_as_extern")]
pub unsafe extern "C" fn wasm_func_as_extern_c(p0: *mut wasm_func_t) -> *mut wasm_extern_t { wasm_func_as_extern(p0) }

pub unsafe fn wasm_func_as_extern(func: *mut wasm_func_t) -> *mut wasm_extern_t {
    hide_extern_mut(reveal_func_mut(func) as *mut Extern)
}

#[unsafe(export_name = "wasm_global_as_extern")]
pub unsafe extern "C" fn wasm_global_as_extern_c(p0: *mut wasm_global_t) -> *mut wasm_extern_t {
    wasm_global_as_extern(p0)
}

pub unsafe fn wasm_global_as_extern(global: *mut wasm_global_t) -> *mut wasm_extern_t {
    hide_extern_mut(reveal_global_mut(global) as *mut Extern)
}

#[unsafe(export_name = "wasm_table_as_extern")]
pub unsafe extern "C" fn wasm_table_as_extern_c(p0: *mut wasm_table_t) -> *mut wasm_extern_t {
    wasm_table_as_extern(p0)
}

pub unsafe fn wasm_table_as_extern(table: *mut wasm_table_t) -> *mut wasm_extern_t {
    hide_extern_mut(reveal_table_mut(table) as *mut Extern)
}

#[unsafe(export_name = "wasm_memory_as_extern")]
pub unsafe extern "C" fn wasm_memory_as_extern_c(p0: *mut wasm_memory_t) -> *mut wasm_extern_t {
    wasm_memory_as_extern(p0)
}

pub unsafe fn wasm_memory_as_extern(memory: *mut wasm_memory_t) -> *mut wasm_extern_t {
    hide_extern_mut(reveal_memory_mut(memory) as *mut Extern)
}

#[unsafe(export_name = "wasm_func_as_extern_const")]
pub unsafe extern "C" fn wasm_func_as_extern_const_c(p0: *const wasm_func_t) -> *const wasm_extern_t {
    wasm_func_as_extern_const(p0)
}

pub unsafe fn wasm_func_as_extern_const(func: *const wasm_func_t) -> *const wasm_extern_t {
    hide_extern(reveal_func(func) as *const Extern)
}

#[unsafe(export_name = "wasm_global_as_extern_const")]
pub unsafe extern "C" fn wasm_global_as_extern_const_c(p0: *const wasm_global_t) -> *const wasm_extern_t {
    wasm_global_as_extern_const(p0)
}

pub unsafe fn wasm_global_as_extern_const(global: *const wasm_global_t) -> *const wasm_extern_t {
    hide_extern(reveal_global(global) as *const Extern)
}

#[unsafe(export_name = "wasm_table_as_extern_const")]
pub unsafe extern "C" fn wasm_table_as_extern_const_c(p0: *const wasm_table_t) -> *const wasm_extern_t {
    wasm_table_as_extern_const(p0)
}

pub unsafe fn wasm_table_as_extern_const(table: *const wasm_table_t) -> *const wasm_extern_t {
    hide_extern(reveal_table(table) as *const Extern)
}

#[unsafe(export_name = "wasm_memory_as_extern_const")]
pub unsafe extern "C" fn wasm_memory_as_extern_const_c(p0: *const wasm_memory_t) -> *const wasm_extern_t {
    wasm_memory_as_extern_const(p0)
}

pub unsafe fn wasm_memory_as_extern_const(memory: *const wasm_memory_t) -> *const wasm_extern_t {
    hide_extern(reveal_memory(memory) as *const Extern)
}

#[unsafe(export_name = "wasm_extern_as_func")]
pub unsafe extern "C" fn wasm_extern_as_func_c(p0: *mut wasm_extern_t) -> *mut wasm_func_t { wasm_extern_as_func(p0) }

pub unsafe fn wasm_extern_as_func(external: *mut wasm_extern_t) -> *mut wasm_func_t {
    hide_func_mut(Extern::func_mut(external as *mut Extern))
}

#[unsafe(export_name = "wasm_extern_as_global")]
pub unsafe extern "C" fn wasm_extern_as_global_c(p0: *mut wasm_extern_t) -> *mut wasm_global_t {
    wasm_extern_as_global(p0)
}

pub unsafe fn wasm_extern_as_global(external: *mut wasm_extern_t) -> *mut wasm_global_t {
    hide_global_mut(Extern::global_mut(external as *mut Extern))
}

#[unsafe(export_name = "wasm_extern_as_table")]
pub unsafe extern "C" fn wasm_extern_as_table_c(p0: *mut wasm_extern_t) -> *mut wasm_table_t {
    wasm_extern_as_table(p0)
}

pub unsafe fn wasm_extern_as_table(external: *mut wasm_extern_t) -> *mut wasm_table_t {
    hide_table_mut(Extern::table_mut(external as *mut Extern))
}

#[unsafe(export_name = "wasm_extern_as_memory")]
pub unsafe extern "C" fn wasm_extern_as_memory_c(p0: *mut wasm_extern_t) -> *mut wasm_memory_t {
    wasm_extern_as_memory(p0)
}

pub unsafe fn wasm_extern_as_memory(external: *mut wasm_extern_t) -> *mut wasm_memory_t {
    hide_memory_mut(Extern::memory_mut(external as *mut Extern))
}

#[unsafe(export_name = "wasm_extern_as_func_const")]
pub unsafe extern "C" fn wasm_extern_as_func_const_c(p0: *const wasm_extern_t) -> *const wasm_func_t {
    wasm_extern_as_func_const(p0)
}

pub unsafe fn wasm_extern_as_func_const(external: *const wasm_extern_t) -> *const wasm_func_t {
    hide_func(Extern::func(external as *const Extern))
}

#[unsafe(export_name = "wasm_extern_as_global_const")]
pub unsafe extern "C" fn wasm_extern_as_global_const_c(p0: *const wasm_extern_t) -> *const wasm_global_t {
    wasm_extern_as_global_const(p0)
}

pub unsafe fn wasm_extern_as_global_const(external: *const wasm_extern_t) -> *const wasm_global_t {
    hide_global(Extern::global(external as *const Extern))
}

#[unsafe(export_name = "wasm_extern_as_table_const")]
pub unsafe extern "C" fn wasm_extern_as_table_const_c(p0: *const wasm_extern_t) -> *const wasm_table_t {
    wasm_extern_as_table_const(p0)
}

pub unsafe fn wasm_extern_as_table_const(external: *const wasm_extern_t) -> *const wasm_table_t {
    hide_table(Extern::table(external as *const Extern))
}

#[unsafe(export_name = "wasm_extern_as_memory_const")]
pub unsafe extern "C" fn wasm_extern_as_memory_const_c(p0: *const wasm_extern_t) -> *const wasm_memory_t {
    wasm_extern_as_memory_const(p0)
}

pub unsafe fn wasm_extern_as_memory_const(external: *const wasm_extern_t) -> *const wasm_memory_t {
    hide_memory(Extern::memory(external as *const Extern))
}

// Module Instances

#[inline]
pub unsafe fn hide_instance(x: *const Instance) -> *const wasm_instance_t {
    // Module Instances

    x as *const wasm_instance_t
}

#[inline]
pub unsafe fn hide_instance_mut(x: *mut Instance) -> *mut wasm_instance_t {
    // Module Instances

    x as *mut wasm_instance_t
}

#[inline]
pub unsafe fn release_instance(x: *mut unique_ptr<Instance, destroyer>) -> *mut wasm_instance_t {
    // Module Instances

    hide_instance_mut(unique_ptr::<Instance, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_instance(x: *const wasm_instance_t) -> *const Instance {
    // Module Instances

    x as *const Instance
}

#[inline]
pub unsafe fn reveal_instance_mut(x: *mut wasm_instance_t) -> *mut Instance {
    // Module Instances

    x as *mut Instance
}

#[unsafe(export_name = "wasm_instance_as_ref")]
pub unsafe extern "C" fn wasm_instance_as_ref_c(p0: *mut wasm_instance_t) -> *mut wasm_ref_t {
    wasm_instance_as_ref(p0)
}

pub unsafe fn wasm_instance_as_ref(r: *mut wasm_instance_t) -> *mut wasm_ref_t {
    // Module Instances

    hide_ref_mut(reveal_instance_mut(r) as *mut Ref)
}

#[unsafe(export_name = "wasm_instance_as_ref_const")]
pub unsafe extern "C" fn wasm_instance_as_ref_const_c(p0: *const wasm_instance_t) -> *const wasm_ref_t {
    wasm_instance_as_ref_const(p0)
}

pub unsafe fn wasm_instance_as_ref_const(r: *const wasm_instance_t) -> *const wasm_ref_t {
    // Module Instances

    hide_ref(reveal_instance(r) as *const Ref)
}

#[unsafe(export_name = "wasm_instance_copy")]
pub unsafe extern "C" fn wasm_instance_copy_c(p0: *const wasm_instance_t) -> *mut wasm_instance_t {
    wasm_instance_copy(p0)
}

pub unsafe fn wasm_instance_copy(t: *const wasm_instance_t) -> *mut wasm_instance_t {
    // Module Instances

    release_instance(&mut rt::scoped(Instance::copy(t as *const Instance)).0)
}

#[unsafe(export_name = "wasm_instance_delete")]
pub unsafe extern "C" fn wasm_instance_delete_c(p0: *mut wasm_instance_t) { wasm_instance_delete(p0) }

pub unsafe fn wasm_instance_delete(x: *mut wasm_instance_t) {
    // Module Instances

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

#[unsafe(export_name = "wasm_instance_get_host_info")]
pub unsafe extern "C" fn wasm_instance_get_host_info_c(p0: *const wasm_instance_t) -> *mut rt::c_void {
    wasm_instance_get_host_info(p0)
}

pub unsafe fn wasm_instance_get_host_info(r: *const wasm_instance_t) -> *mut rt::c_void {
    // Module Instances

    Ref::get_host_info(r as *const Ref)
}

#[unsafe(export_name = "wasm_instance_same")]
pub unsafe extern "C" fn wasm_instance_same_c(p0: *const wasm_instance_t, p1: *const wasm_instance_t) -> bool {
    wasm_instance_same(p0, p1)
}

pub unsafe fn wasm_instance_same(t1: *const wasm_instance_t, t2: *const wasm_instance_t) -> bool {
    // Module Instances

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

#[unsafe(export_name = "wasm_instance_set_host_info")]
pub unsafe extern "C" fn wasm_instance_set_host_info_c(p0: *mut wasm_instance_t, p1: *mut rt::c_void) {
    wasm_instance_set_host_info(p0, p1)
}

pub unsafe fn wasm_instance_set_host_info(r: *mut wasm_instance_t, info: *mut rt::c_void) {
    // Module Instances

    Ref::set_host_info(r as *mut Ref, info, None);
}

#[cfg(not(feature = "libv8.so"))]
#[unsafe(export_name = "wasm_instance_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_instance_set_host_info_with_finalizer_c(
    p0: *mut wasm_instance_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_instance_set_host_info_with_finalizer(p0, p1, rt::plain_callback(p2))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_instance_set_host_info_with_finalizer(
    r: *mut wasm_instance_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    // Module Instances

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_instance_t {
    pub _empty: u8,
}

#[unsafe(export_name = "wasm_ref_as_instance")]
pub unsafe extern "C" fn wasm_ref_as_instance_c(p0: *mut wasm_ref_t) -> *mut wasm_instance_t {
    wasm_ref_as_instance(p0)
}

pub unsafe fn wasm_ref_as_instance(r: *mut wasm_ref_t) -> *mut wasm_instance_t {
    // Module Instances

    hide_instance_mut(reveal_ref_mut(r) as *mut Instance)
}

#[unsafe(export_name = "wasm_ref_as_instance_const")]
pub unsafe extern "C" fn wasm_ref_as_instance_const_c(p0: *const wasm_ref_t) -> *const wasm_instance_t {
    wasm_ref_as_instance_const(p0)
}

pub unsafe fn wasm_ref_as_instance_const(r: *const wasm_ref_t) -> *const wasm_instance_t {
    // Module Instances

    hide_instance(reveal_ref(r) as *const Instance)
}

#[unsafe(export_name = "wasm_instance_new")]
pub unsafe extern "C" fn wasm_instance_new_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_module_t,
    p2: *const wasm_extern_vec_t,
    p3: *mut *mut wasm_trap_t,
) -> *mut wasm_instance_t {
    wasm_instance_new(p0, p1, p2, p3)
}

pub unsafe fn wasm_instance_new(
    store: *mut wasm_store_t,
    module: *const wasm_module_t,
    imports: *const wasm_extern_vec_t,
    trap: *mut *mut wasm_trap_t,
) -> *mut wasm_instance_t {
    rt::scoped!(unique_ptr<Trap, destroyer>, error = unique_ptr::<Trap, destroyer>::new());
    let mut size: usize = 0;
    if !(*imports).data.is_null() && (*imports).size > 0 {
        size = (*imports).size;
    }
    let mut v8_imports = rt::room!(vec<*mut Extern>);
    vec::<*mut Extern>::make_uninitialized(&raw mut v8_imports, size);
    let _v8_imports = rt::guard(&raw mut v8_imports);
    let mut i: usize = 0;
    while i < vec::<*mut Extern>::size(&raw const v8_imports) {
        *vec::<*mut Extern>::index_mut_extern(&raw mut v8_imports, i) = reveal_extern_mut(*(*imports).data.add(i));
        i += 1;
    }
    let instance = release_instance(
        &mut rt::scoped(Instance::make(
            store as *mut Store,
            module as *const Module,
            &raw const v8_imports,
            &raw mut error,
        ))
        .0,
    );
    if !trap.is_null() {
        *trap = hide_trap_mut(unique_ptr::<Trap, destroyer>::release(&raw mut error));
    }
    instance
}

#[unsafe(export_name = "wasm_instance_exports")]
pub unsafe extern "C" fn wasm_instance_exports_c(p0: *const wasm_instance_t, p1: *mut wasm_extern_vec_t) {
    wasm_instance_exports(p0, p1)
}

pub unsafe fn wasm_instance_exports(instance: *const wasm_instance_t, out: *mut wasm_extern_vec_t) {
    {
        rt::temp!(t, vec<unique_ptr<Extern, destroyer>>);
        Instance::exports(t.p(), instance as *const Instance);
        *out = release_extern_vec(t.live());
    }
}

#[unsafe(export_name = "wasm_frame_instance")]
pub unsafe extern "C" fn wasm_frame_instance_c(p0: *const wasm_frame_t) -> *mut wasm_instance_t {
    wasm_frame_instance(p0)
}

pub unsafe fn wasm_frame_instance(frame: *const wasm_frame_t) -> *mut wasm_instance_t {
    hide_instance_mut(Frame::instance(reveal_frame(frame)))
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/c_api.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
