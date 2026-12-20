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
use crate::copies::lib::__ostream::basic_ostream::op_shl_char_traits_i8_i8_ptr;
use crate::imports::{cerr, exit};
use crate::include::libplatform::libplatform::{idle_task_support, in_process_stack_dumping, priority_mode};
use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_debug::StackTrace;
use crate::include::v8_initialization::V8;
use crate::include::v8_internal::{ManagedTypeId, kNullAddress, managed_type_id};
use crate::include::v8_isolate::{Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, v8_Nothing_135_f3b17};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::Eternal;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3dab3, __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_TracingController_f7ec3, unique_ptr_i8_array,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    vector_ValueType, vector_WasmExport, vector_WasmFunction, vector_WasmGlobal, vector_WasmImport, vector_WasmMemory,
    vector_WasmTable,
};
use crate::lib::string_view::basic_string_view;
use crate::opaque::{HeapObjectSizeTag, SharedFlagTag};
use crate::src::api::api::Utils;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::memory::{base_ReadUnalignedValue_usize_28_77a81, base_WriteUnalignedValue_usize_T_53_e5471};
use crate::src::base::numerics::safe_conversions::checked_cast_i32_CheckOnFailure_usize;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::{UniqueArray, base_UniqueCopyOf_T_usize_181_0ae59};
use crate::src::base::vector::{base_VectorOf_T_usize_249_128b5, base_Vector_02473, base_Vector_d161b};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::signature::Signature;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{allocation_type, kMaxUInt32, kMaxUInt32_, new_js_object_type, store_origin};
use crate::src::common::ptr_compr::PtrComprCageAccessScope;
use crate::src::compiler::wasm_compiler::CompileCWasmEntry;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::{MessageHandler, MessageLocation};
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, Handle, HandleScope, direct_handle_Object,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeDirectHandle_Union_ByteArray_FixedArray, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::libplatform::default_platform::{NewDefaultPlatform, NewSingleThreadedDefaultPlatform};
use crate::src::objects::backing_store::{BackingStore, grow_mode};
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{
    Is_WasmImportData_Object, internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_aeb07,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_TrustedCast_T_SourceLocation_390_30c0d, internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb,
};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{EphemeronHashTable, EphemeronHashTableShape, ObjectHashTableBase};
use crate::src::objects::heap_object::{
    IsJSReceiver, IsWasmFuncRef, IsWasmGlobalObject_Tagged_HeapObject, IsWasmMemoryObject_Tagged_HeapObject,
    IsWasmTableObject_Tagged_HeapObject,
};
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakMap};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, CppGCManaged_Ptr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::{Null, True, Undefined};
use crate::src::objects::oddball_predicates::{IsNull, IsTerminationException, IsTheHole, IsWasmNull};
use crate::src::objects::property_details::NONE;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_Object, Tagged_Union_JSReceiver_Undefined, internal_Tagged_c3d49};
use crate::src::objects::union::{JSAny, internal_Union_e13b5};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::compilation_environment::CompilationState;
use crate::src::wasm::leb_helper::LEBHelper;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, ValueType, generic_kind, kBottom, kF16, kF32, kF64, kI16,
    kI32, kI64, kI8, kRef, kRefNull, kS128, kTop, kVoid, kWasmExternRef, kWasmF32, kWasmF64, kWasmFuncRef, kWasmI32,
    kWasmI64,
};
use crate::src::wasm::wasm_arguments::CWasmArgumentsPacker;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{
    ImportExportKindCode, kExternalExactFunction, kExternalFunction, kExternalGlobal, kExternalMemory, kExternalTable,
    kExternalTag, kWasmPageSize,
};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine, max_table_init_entries};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::kSpecMaxMemory32Pages;
use crate::src::wasm::wasm_module::{GetWasmFunctionOffset, WasmModule, WireBytesRef, address_type};
use crate::src::wasm::wasm_objects::{
    WasmCapiFunction, WasmCapiFunctionData, WasmDispatchTable, WasmDispatchTableForImports, WasmExportedFunction,
    WasmExportedFunctionData, WasmExternalFunction, WasmFuncRef, WasmFunctionData, WasmGlobalObject, WasmImportData,
    WasmInstanceObject, WasmInternalFunction, WasmMemoryObject, WasmModuleObject, WasmNull, WasmTableObject,
    WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_serialization::{DeserializeNativeModule, WasmSerializer};
use crate::test_::common::copies::lib::__memory::shared_ptr::{make_shared_FuncData_2bcc, make_shared_ManagedData_6e50};
use crate::test_::common::copies::src::objects::casting::{SbxCast_0230, TryCast_a155};
use crate::third_party::wasm_api::wasm::{
    Config, Engine, ExportType, Extern, ExternKind, ExternType, Foreign, Frame, Func, FuncType, Global, GlobalType,
    ImportType, Instance, Limits, Memory, MemoryType, Module, Mutability, Ref, Shared_Module, Store, Table, TableType,
    Trap, Val, ValKind, ValType, destroyer, extern_kind, is_ref, make_own, mutability, val_kind, vec,
    vec_unique_ptr_ExportType_destroyer, vec_unique_ptr_ExternType_destroyer, vec_unique_ptr_Extern_destroyer,
    vec_unique_ptr_Frame_destroyer, vec_unique_ptr_FuncType_destroyer, vec_unique_ptr_GlobalType_destroyer,
    vec_unique_ptr_ImportType_destroyer, vec_unique_ptr_MemoryType_destroyer, vec_unique_ptr_TableType_destroyer,
    vec_unique_ptr_ValType_destroyer, wasm_byte_vec_t, wasm_exporttype_vec_t, wasm_extern_vec_t, wasm_externtype_vec_t,
    wasm_frame_vec_t, wasm_functype_vec_t, wasm_globaltype_vec_t, wasm_importtype_vec_t, wasm_limits_t,
    wasm_memorytype_vec_t, wasm_tabletype_vec_t, wasm_val_t, wasm_val_t_Union, wasm_val_vec_t, wasm_valtype_vec_t,
};

pub unsafe fn ReadLebU64(pos: *mut *const i8) -> usize {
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

pub unsafe fn V8ValueTypeToWasm_CanonicalValueType(v8_valtype: CanonicalValueType) -> ValKind {
    match v8_valtype.base.kind() {
        kI32 => val_kind::I32,
        kI64 => val_kind::I64,
        kF32 => val_kind::F32,
        kF64 => val_kind::F64,
        kRef | kRefNull => match v8_valtype.base.generic_kind() {
            generic_kind::kFunc => val_kind::FUNCREF,
            generic_kind::kExtern => val_kind::EXTERNREF,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        },
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn V8ValueTypeToWasm_ValueType(v8_valtype: ValueType) -> ValKind {
    match v8_valtype.base.kind() {
        kI32 => val_kind::I32,
        kI64 => val_kind::I64,
        kF32 => val_kind::F32,
        kF64 => val_kind::F64,
        kRef | kRefNull => match v8_valtype.base.generic_kind() {
            generic_kind::kFunc => val_kind::FUNCREF,
            generic_kind::kExtern => val_kind::EXTERNREF,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        },
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn WasmValKindToV8(kind: ValKind) -> ValueType {
    match kind {
        val_kind::I32 => kWasmI32.to_ValueType(),
        val_kind::I64 => kWasmI64.to_ValueType(),
        val_kind::F32 => kWasmF32.to_ValueType(),
        val_kind::F64 => kWasmF64.to_ValueType(),
        val_kind::FUNCREF => kWasmFuncRef.base.to_ValueType(),
        val_kind::EXTERNREF => kWasmExternRef.base.to_ValueType(),
        _ => {
            // TODO(wasm+): support new value types
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
    }
}

pub unsafe fn GetNameFromWireBytes(ret: *mut vec<i8>, ref_: WireBytesRef, wire_bytes: base_Vector_d161b<u8>) {
    if ref_.length() == 0 {
        vec::<i8>::wasm_make_3f50f(ret);
        return;
    }
    vec::<i8>::wasm_make_uninitialized_usize_5e58d(ret, ref_.length() as usize);
    let _name = rt::guard(ret);
    rt::memcpy(
        vec::<i8>::get(ret) as *mut rt::c_void,
        wire_bytes.begin().offset(ref_.offset() as isize) as *const rt::c_void,
        ref_.length() as usize,
    );
    core::mem::forget(_name);
}

pub unsafe fn FunctionSigToFuncType(sig: *const Signature<ValueType>) -> __Cr_unique_ptr_3dab3<FuncType, destroyer> {
    let param_count = Signature::<ValueType>::parameter_count(sig);
    let mut params = rt::room!(vec_unique_ptr_ValType_destroyer);
    vec_unique_ptr_ValType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut params, param_count);
    let _params = rt::guard(&raw mut params);
    for i in 0..param_count {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            *t_2.p() = ValType::make(V8ValueTypeToWasm_ValueType(Signature::<ValueType>::GetParam(sig, i)));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::op_assign_unique_ptr_ValType_destroyer_ref(
                vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_9cb95(&raw mut params, i),
                a_1,
            );
        }
    }
    let return_count = Signature::<ValueType>::return_count(sig);
    let mut results = rt::room!(vec_unique_ptr_ValType_destroyer);
    vec_unique_ptr_ValType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut results, return_count);
    let _results = rt::guard(&raw mut results);
    for i in 0..return_count {
        {
            rt::temp!(t_4, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            *t_4.p() = ValType::make(V8ValueTypeToWasm_ValueType(Signature::<ValueType>::GetReturn(sig, i)));
            let a_3 = t_4.live();
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::op_assign_unique_ptr_ValType_destroyer_ref(
                vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_9cb95(&raw mut results, i),
                a_3,
            );
        }
    }
    FuncType::make(&raw mut params, &raw mut results)
}

pub unsafe fn GetImportExportType(
    module: *const WasmModule,
    kind: ImportExportKindCode,
    index: u32,
) -> __Cr_unique_ptr_3dab3<ExternType, destroyer> {
    match kind {
        kExternalFunction | kExternalExactFunction => {
            return __Cr_unique_ptr_3dab3::<ExternType, destroyer>::__Cr_new_T_192_d4ff1::<FuncType>(
                &mut rt::scoped(FunctionSigToFuncType(
                    (*vector_WasmFunction::op_index_const(&raw const (*module).functions, index as usize)).sig,
                ))
                .0,
            );
        }
        kExternalTable => {
            let table = vector_WasmTable::op_index_const(&raw const (*module).tables, index as usize);
            let mut elem = ValType::make(V8ValueTypeToWasm_ValueType((*table).type_));
            let _elem = rt::guard(&raw mut elem);
            let limits = Limits::new(
                (*table).initial_size,
                if (*table).has_maximum_size {
                    checked_cast_i32_CheckOnFailure_usize((*table).maximum_size)
                } else {
                    -1i32
                } as u32,
            );
            return __Cr_unique_ptr_3dab3::<ExternType, destroyer>::__Cr_new_T_192_d4ff1::<TableType>(
                &mut rt::scoped(TableType::make(&raw mut elem, limits)).0,
            );
        }
        kExternalMemory => {
            let memory = vector_WasmMemory::op_index_const(&raw const (*module).memories, index as usize);
            let limits = Limits::new(
                (*memory).initial_pages,
                if (*memory).has_maximum_pages {
                    checked_cast_i32_CheckOnFailure_usize((*memory).maximum_pages)
                } else {
                    -1i32
                } as u32,
            );
            return __Cr_unique_ptr_3dab3::<ExternType, destroyer>::__Cr_new_T_192_d4ff1::<MemoryType>(
                &mut rt::scoped(MemoryType::make(limits)).0,
            );
        }
        kExternalGlobal => {
            let global = vector_WasmGlobal::op_index_const(&raw const (*module).globals, index as usize);
            let mut content = ValType::make(V8ValueTypeToWasm_ValueType((*global).type_));
            let _content = rt::guard(&raw mut content);
            let mutability: Mutability = if (*global).mutability { mutability::VAR } else { mutability::CONST };
            return __Cr_unique_ptr_3dab3::<ExternType, destroyer>::__Cr_new_T_192_d4ff1::<GlobalType>(
                &mut rt::scoped(GlobalType::make(&raw mut content, mutability)).0,
            );
        }
        kExternalTag => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn WASM_UNIMPLEMENTED(s: *const i8) -> ! {
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Wasm API: ".as_ptr()), s),
        c" not supported yet!\n".as_ptr(),
    );
    exit(1)
}

pub unsafe fn ignore_MaybeHandle_Object(p1: MaybeHandle<Object>) {}

pub unsafe fn impl_<C: Copy, T: Copy>(x: *mut C) -> *mut T { x as *mut T }

pub unsafe fn impl__256<C: Copy, T: Copy>(x: *const C) -> *const T { x as *const T }

pub unsafe fn seal<T: Copy, C: Copy>(x: *mut T) -> *mut C { x as *mut C }

pub unsafe fn seal_266<T: Copy, C: Copy>(x: *const T) -> *const C { x as *const C }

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
        let p_1 = impl_::<Self, ConfigImpl>(this);
        if !p_1.is_null() {
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn make() -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        __Cr_unique_ptr_3dab3::<Self, destroyer>::new_165(seal::<ConfigImpl, Self>(rt::operator_new_nothrow(size_of::<
            ConfigImpl,
        >()) as *mut ConfigImpl))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EngineImpl {
    pub platform: __Cr_unique_ptr_Platform_41566,
}

impl EngineImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { platform: __Cr_unique_ptr_Platform_41566::new_157() };
        *EngineImpl_created.p() = true;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        V8::Dispose();
        V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(&raw mut (*this).platform);
    }
}

pub static EngineImpl_created: rt::Global<bool> = rt::Global::new(false);

impl Engine {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, EngineImpl>(this);
        if !p_1.is_null() {
            EngineImpl::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn make(
        config: *mut __Cr_unique_ptr_3dab3<Config, destroyer>,
    ) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        let engine = rt::operator_new_nothrow(size_of::<EngineImpl>()) as *mut EngineImpl;
        if !engine.is_null() {
            *engine = EngineImpl::new();
        }
        if engine.is_null() {
            return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_157();
        }
        __Cr_unique_ptr_Platform_41566::op_assign_unique_ptr_Platform_ref(
            &raw mut (*engine).platform,
            &mut rt::scoped(if (*v8_flags.p()).single_threaded.to_bool() {
                NewSingleThreadedDefaultPlatform(
                    idle_task_support::kDisabled,
                    in_process_stack_dumping::kDisabled,
                    __Cr_unique_ptr_TracingController_f7ec3::new_157(),
                )
            } else {
                NewDefaultPlatform(
                    (*v8_flags.p()).wasm_capi_thread_pool_size.to_i32(),
                    idle_task_support::kDisabled,
                    in_process_stack_dumping::kDisabled,
                    __Cr_unique_ptr_TracingController_f7ec3::new_157(),
                    priority_mode::kDontApply,
                )
            })
            .0,
        );
        V8::InitializePlatform((*engine).platform.get());
        V8::Initialize();
        if (*v8_flags.p()).prof.to_bool() {
            PrintF(c"--prof is currently unreliable for V8's Wasm-C-API due to fast-c-calls.\n".as_ptr(), rt::va!());
        }
        make_own::<Self>(seal::<EngineImpl, Self>(engine))
    }
}

/// This should be called somewhat regularly, especially on potentially hot
/// sections of pure C++ execution. To achieve that, we call it on API entry
/// points that heap-allocate but don't call into generated code.
/// For example, finalization of incremental marking is relying on it.
pub unsafe fn CheckAndHandleInterrupts(isolate: *mut Isolate) {
    let mut check = StackLimitCheck::new(isolate);
    if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
        StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect);
    }
}

impl StoreImpl {
    // Stores

    pub unsafe fn destroy(this: *mut Self) {
        if !this.is_null() {
            Self::dtor(this);
            rt::operator_delete(this as *mut rt::c_void);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
            Context::Exit(Local::<Context>::op_arrow(&Self::context(this)));
        }
        crate::include::v8_isolate::Isolate::Dispose((*this).isolate_);
        if !(*this).create_params_.array_buffer_allocator.is_null() {
            ((**((*this).create_params_.array_buffer_allocator as *const *const ArrayBuffer_Allocator_vtable)).delete)(
                (*this).create_params_.array_buffer_allocator,
            );
        }
        Isolate_CreateParams::dtor(&raw mut (*this).create_params_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedData {
    pub info: *mut rt::c_void,
    pub finalizer: Option<unsafe fn(*mut rt::c_void)>,
}

impl ManagedData {
    pub const kTypeID: ManagedTypeId = managed_type_id::kWasmManagedData;

    #[inline]
    pub unsafe fn new(info: *mut rt::c_void, finalizer: Option<unsafe fn(*mut rt::c_void)>) -> Self {
        Self { info, finalizer }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).finalizer.is_some() {
            rt::known((*this).finalizer)((*this).info);
        }
    }
}

impl StoreImpl {
    pub unsafe fn SetHostInfo(
        this: *mut Self,
        object: DirectHandle<Object>,
        info: *mut rt::c_void,
        finalizer: Option<unsafe fn(*mut rt::c_void)>,
    ) {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(Self::isolate(this)));
        let _scope = rt::scoped(HandleScope::new(Self::i_isolate(this)));
        // Ideally we would specify the total size kept alive by {info} here,
        // but all we get from the embedder is a {void*}, so our best estimate
        // is the size of the metadata.
        let estimated_size: usize = size_of::<ManagedData>();
        let wrapper = DirectHandle::<Object>::internal_new_T_674_84c5b::<CppGCManaged<ManagedData>>(
            CppGCManaged::<ManagedData>::Create_shared_ptr_ManagedData(
                Self::i_isolate(this),
                estimated_size,
                make_shared_ManagedData_6e50(info, finalizer),
                allocation_type::kYoung,
            ),
        );
        let hash = Object::GetOrCreateHash(object.internal_op_deref_const_1a7e3(), Self::i_isolate(this)).value();
        JSWeakCollection::Set(
            DirectHandle::<JSWeakCollection>::internal_new_T_674_84c5b::<JSWeakMap>((*this).host_info_map_),
            object,
            wrapper,
            hash,
        );
    }

    pub unsafe fn GetHostInfo(
        this: *mut Self,
        key: DirectHandle<Object>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> *mut rt::c_void {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(Self::isolate(this)));
        let raw = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::internal_Lookup_DirectHandle_Object_36a37(internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(JSWeakCollection::table((*this).host_info_map_.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection), SourceLocation::CurrentIfDebug()).op_arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>, key);
        if IsTheHole(raw) {
            return std::ptr::null_mut::<rt::c_void>();
        }
        (*CppGCManaged::<ManagedData>::raw::<{ TypeIdForManaged::<ManagedData>::internal_value_f42bd }>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<CppGCManaged<ManagedData>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            *no_gc,
        ))
        .info
    }
}

impl Store {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, StoreImpl>(this);
        if !p_1.is_null() {
            StoreImpl::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn make(p1: *mut Engine) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        let p_1 = rt::operator_new_nothrow(size_of::<StoreImpl>()) as *mut StoreImpl;
        if !p_1.is_null() {
            *p_1 = rt::zeroed!(StoreImpl);
            StoreImpl::ctor(p_1);
        }
        let mut store = make_own::<StoreImpl>(p_1);
        let _store = rt::guard(&raw mut store);
        if !store.to_bool() {
            return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_157();
        }
        // Create isolate.
        (*store.op_arrow()).create_params_.array_buffer_allocator = ArrayBuffer_Allocator::NewDefaultAllocator();
        let isolate = crate::include::v8_isolate::Isolate::New(&raw const (*store.op_arrow()).create_params_);
        if isolate.is_null() {
            return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_157();
        }
        (*store.op_arrow()).isolate_ = isolate;
        crate::include::v8_isolate::Isolate::SetData(isolate, 0, store.get() as *mut rt::c_void);
        // We intentionally do not call isolate->Enter() here, because that would
        // prevent embedders from using stores with overlapping but non-nested
        // lifetimes. The consequence is that Isolate::Current() is dysfunctional
        // and hence must not be called by anything reachable via this file.

        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
            let _handle_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
            // Create context.
            let context = Context::New(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            if context.base.base.IsEmpty() {
                return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_157();
            }
            Context::Enter(Local::<Context>::op_arrow(&raw const context)); // The Exit() call is in ~StoreImpl.
            {
                rt::local!(t_2, Eternal<Context>);
                Eternal::<Context>::ctor(t_2, isolate, context);
                (*store.op_arrow()).context_ = *t_2;
            }
            // Create weak map for Refs with host info.
            let i_isolate = isolate as *mut Isolate;
            (*store.op_arrow()).host_info_map_ = GlobalHandles::internal_Create_T_19_50ebd::<JSWeakMap>(
                Isolate::global_handles(i_isolate),
                Factory::NewJSWeakMap(Isolate::factory(i_isolate)).internal_op_deref_const_a21ff(),
            );
        }
        // We want stack traces for traps.
        let kStackLimit: i32 = 10;
        crate::include::v8_isolate::Isolate::SetCaptureStackTraceForUncaughtExceptions(
            isolate,
            true,
            kStackLimit,
            StackTrace::kOverview,
        );
        make_own::<Self>(seal::<StoreImpl, Self>(__Cr_unique_ptr_3dab3::<StoreImpl, destroyer>::release(
            &raw mut store,
        )))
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

pub static valtype_i32: rt::Global<*mut ValTypeImpl> = rt::Global::zeroed();

pub unsafe fn start_valtype_i32() {
    *valtype_i32.p() =
        rt::new_at(rt::operator_new(size_of::<ValTypeImpl>()) as *mut ValTypeImpl, ValTypeImpl::new(val_kind::I32));
}

pub static valtype_i64: rt::Global<*mut ValTypeImpl> = rt::Global::zeroed();

pub unsafe fn start_valtype_i64() {
    *valtype_i64.p() =
        rt::new_at(rt::operator_new(size_of::<ValTypeImpl>()) as *mut ValTypeImpl, ValTypeImpl::new(val_kind::I64));
}

pub static valtype_f32: rt::Global<*mut ValTypeImpl> = rt::Global::zeroed();

pub unsafe fn start_valtype_f32() {
    *valtype_f32.p() =
        rt::new_at(rt::operator_new(size_of::<ValTypeImpl>()) as *mut ValTypeImpl, ValTypeImpl::new(val_kind::F32));
}

pub static valtype_f64: rt::Global<*mut ValTypeImpl> = rt::Global::zeroed();

pub unsafe fn start_valtype_f64() {
    *valtype_f64.p() =
        rt::new_at(rt::operator_new(size_of::<ValTypeImpl>()) as *mut ValTypeImpl, ValTypeImpl::new(val_kind::F64));
}

pub static valtype_externref: rt::Global<*mut ValTypeImpl> = rt::Global::zeroed();

pub unsafe fn start_valtype_externref() {
    *valtype_externref.p() = rt::new_at(
        rt::operator_new(size_of::<ValTypeImpl>()) as *mut ValTypeImpl,
        ValTypeImpl::new(val_kind::EXTERNREF),
    );
}

pub static valtype_funcref: rt::Global<*mut ValTypeImpl> = rt::Global::zeroed();

pub unsafe fn start_valtype_funcref() {
    *valtype_funcref.p() =
        rt::new_at(rt::operator_new(size_of::<ValTypeImpl>()) as *mut ValTypeImpl, ValTypeImpl::new(val_kind::FUNCREF));
}

impl ValType {
    pub unsafe fn destroy(this: *mut Self) {}

    pub unsafe fn make(k: ValKind) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        let valtype: *mut ValTypeImpl = match k {
            val_kind::I32 => *valtype_i32.p(),
            val_kind::I64 => *valtype_i64.p(),
            val_kind::F32 => *valtype_f32.p(),
            val_kind::F64 => *valtype_f64.p(),
            val_kind::EXTERNREF => *valtype_externref.p(),
            val_kind::FUNCREF => *valtype_funcref.p(),
            _ => {
                // TODO(wasm+): support new value types
                rt::fatal!(V8_Fatal, c"unreachable code")
            }
        };
        __Cr_unique_ptr_3dab3::<Self, destroyer>::new_165(seal::<ValTypeImpl, Self>(valtype))
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> { Self::make(Self::kind(this)) }

    pub unsafe fn kind(this: *const Self) -> ValKind { (*impl__256::<Self, ValTypeImpl>(this)).kind }
}

// Extern Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternTypeImpl_vtable {
    pub destroy: unsafe fn(*mut ExternTypeImpl),
    pub delete: unsafe fn(*mut ExternTypeImpl),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternTypeImpl {
    pub vptr: *const rt::Table,
    pub kind: ExternKind,
}

pub static ExternTypeImpl_VTABLE: rt::Const<(rt::VTable<ExternTypeImpl_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExternTypeImpl_vtable {
        destroy: ExternTypeImpl::dtor,
        delete: |p0| unsafe {
            ExternTypeImpl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ExternTypeImpl {
    #[inline]
    pub unsafe fn new(kind: ExternKind) -> Self {
        Self { vptr: &raw const ExternTypeImpl_VTABLE.0.0.slots as *const rt::Table, kind }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl ExternType {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, ExternTypeImpl>(this);
        if !p_1.is_null() {
            ((**(p_1 as *const *const ExternTypeImpl_vtable)).delete)(p_1);
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        match Self::kind(this) {
            extern_kind::FUNC => {
                return __Cr_unique_ptr_3dab3::<Self, destroyer>::__Cr_new_T_192_d4ff1::<FuncType>(
                    &mut rt::scoped(FuncType::copy(Self::func_const(this))).0,
                );
            }
            extern_kind::GLOBAL => {
                return __Cr_unique_ptr_3dab3::<Self, destroyer>::__Cr_new_T_192_d4ff1::<GlobalType>(
                    &mut rt::scoped(GlobalType::copy(Self::global_const(this))).0,
                );
            }
            extern_kind::TABLE => {
                return __Cr_unique_ptr_3dab3::<Self, destroyer>::__Cr_new_T_192_d4ff1::<TableType>(
                    &mut rt::scoped(TableType::copy(Self::table_const(this))).0,
                );
            }
            extern_kind::MEMORY => {
                return __Cr_unique_ptr_3dab3::<Self, destroyer>::__Cr_new_T_192_d4ff1::<MemoryType>(
                    &mut rt::scoped(MemoryType::copy(Self::memory_const(this))).0,
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn kind(this: *const Self) -> ExternKind { (*impl__256::<Self, ExternTypeImpl>(this)).kind }
}

// Function Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncTypeImpl {
    pub base: ExternTypeImpl,
    pub params: vec_unique_ptr_ValType_destroyer,
    pub results: vec_unique_ptr_ValType_destroyer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncTypeImpl_vtable {
    pub destroy: unsafe fn(*mut FuncTypeImpl),
    pub delete: unsafe fn(*mut FuncTypeImpl),
}

pub static FuncTypeImpl_VTABLE: rt::Const<(rt::VTable<FuncTypeImpl_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncTypeImpl_vtable {
        destroy: FuncTypeImpl::dtor,
        delete: |p0| unsafe {
            FuncTypeImpl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl FuncTypeImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const FuncTypeImpl_VTABLE.0.0.slots as *const rt::Table;
        vec_unique_ptr_ValType_destroyer::wasm_dtor_19993(&raw mut (*this).results);
        vec_unique_ptr_ValType_destroyer::wasm_dtor_19993(&raw mut (*this).params);
        ExternTypeImpl::dtor(this as *mut ExternTypeImpl);
    }

    #[inline]
    pub unsafe fn new(
        params: *mut vec_unique_ptr_ValType_destroyer,
        results: *mut vec_unique_ptr_ValType_destroyer,
    ) -> Self {
        let mut this = Self {
            base: ExternTypeImpl::new(extern_kind::FUNC),
            params: vec_unique_ptr_ValType_destroyer::new(params),
            results: vec_unique_ptr_ValType_destroyer::new(results),
        };
        this.base.vptr = &raw const FuncTypeImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl FuncType {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, FuncTypeImpl>(this);
        if !p_1.is_null() {
            ((**(p_1 as *const *const FuncTypeImpl_vtable)).delete)(p_1);
        }
    }

    pub unsafe fn make(
        params: *mut vec_unique_ptr_ValType_destroyer,
        results: *mut vec_unique_ptr_ValType_destroyer,
    ) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        if vec_unique_ptr_ValType_destroyer::to_bool(params) && vec_unique_ptr_ValType_destroyer::to_bool(results) {
            let p_1 = rt::operator_new_nothrow(size_of::<FuncTypeImpl>()) as *mut FuncTypeImpl;
            if !p_1.is_null() {
                *p_1 = FuncTypeImpl::new(params, results);
            }
            __Cr_unique_ptr_3dab3::<Self, destroyer>::new_165(seal::<FuncTypeImpl, Self>(p_1))
        } else {
            __Cr_unique_ptr_3dab3::<Self, destroyer>::new_157()
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
        rt::temp!(t_2, vec_unique_ptr_ValType_destroyer);
        vec_unique_ptr_ValType_destroyer::deep_copy(t_1.p(), Self::params(this));
        Self::make(t_1.live(), {
            vec_unique_ptr_ValType_destroyer::deep_copy(t_2.p(), Self::results(this));
            t_2.live()
        })
    }

    pub unsafe fn params(this: *const Self) -> *const vec_unique_ptr_ValType_destroyer {
        &raw const (*impl__256::<Self, FuncTypeImpl>(this)).params
    }

    pub unsafe fn results(this: *const Self) -> *const vec_unique_ptr_ValType_destroyer {
        &raw const (*impl__256::<Self, FuncTypeImpl>(this)).results
    }
}

impl ExternType {
    pub unsafe fn func(this: *mut Self) -> *mut FuncType {
        if Self::kind(this) == extern_kind::FUNC {
            seal::<FuncTypeImpl, FuncType>(impl_::<Self, ExternTypeImpl>(this) as *mut FuncTypeImpl)
        } else {
            std::ptr::null_mut::<FuncType>()
        }
    }

    pub unsafe fn func_const(this: *const Self) -> *const FuncType {
        if Self::kind(this) == extern_kind::FUNC {
            seal_266::<FuncTypeImpl, FuncType>(impl__256::<Self, ExternTypeImpl>(this) as *const FuncTypeImpl)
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
    pub content: __Cr_unique_ptr_3dab3<ValType, destroyer>,
    pub mutability: Mutability,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalTypeImpl_vtable {
    pub destroy: unsafe fn(*mut GlobalTypeImpl),
    pub delete: unsafe fn(*mut GlobalTypeImpl),
}

pub static GlobalTypeImpl_VTABLE: rt::Const<(rt::VTable<GlobalTypeImpl_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalTypeImpl_vtable {
        destroy: GlobalTypeImpl::dtor,
        delete: |p0| unsafe {
            GlobalTypeImpl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl GlobalTypeImpl {
    #[inline]
    pub unsafe fn new(content: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>, mutability: Mutability) -> Self {
        let mut this = Self {
            base: ExternTypeImpl::new(extern_kind::GLOBAL),
            content: __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(content),
            mutability,
        };
        this.base.vptr = &raw const GlobalTypeImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const GlobalTypeImpl_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_3dab3::<ValType, destroyer>::__Cr_dtor_7d081(&raw mut (*this).content);
        ExternTypeImpl::dtor(this as *mut ExternTypeImpl);
    }
}

impl GlobalType {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, GlobalTypeImpl>(this);
        if !p_1.is_null() {
            ((**(p_1 as *const *const GlobalTypeImpl_vtable)).delete)(p_1);
        }
    }

    pub unsafe fn make(
        content: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        mutability: Mutability,
    ) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        if (*content).to_bool() {
            let p_1 = rt::operator_new_nothrow(size_of::<GlobalTypeImpl>()) as *mut GlobalTypeImpl;
            if !p_1.is_null() {
                *p_1 = GlobalTypeImpl::new(content, mutability);
            }
            __Cr_unique_ptr_3dab3::<Self, destroyer>::new_165(seal::<GlobalTypeImpl, Self>(p_1))
        } else {
            __Cr_unique_ptr_3dab3::<Self, destroyer>::new_157()
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        Self::make(&mut rt::scoped(ValType::copy(Self::content(this))).0, Self::mutability(this))
    }

    pub unsafe fn content(this: *const Self) -> *const ValType {
        (*impl__256::<Self, GlobalTypeImpl>(this)).content.get()
    }

    pub unsafe fn mutability(this: *const Self) -> Mutability { (*impl__256::<Self, GlobalTypeImpl>(this)).mutability }
}

impl ExternType {
    pub unsafe fn global(this: *mut Self) -> *mut GlobalType {
        if Self::kind(this) == extern_kind::GLOBAL {
            seal::<GlobalTypeImpl, GlobalType>(impl_::<Self, ExternTypeImpl>(this) as *mut GlobalTypeImpl)
        } else {
            std::ptr::null_mut::<GlobalType>()
        }
    }

    pub unsafe fn global_const(this: *const Self) -> *const GlobalType {
        if Self::kind(this) == extern_kind::GLOBAL {
            seal_266::<GlobalTypeImpl, GlobalType>(impl__256::<Self, ExternTypeImpl>(this) as *const GlobalTypeImpl)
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
    pub element: __Cr_unique_ptr_3dab3<ValType, destroyer>,
    pub limits: Limits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableTypeImpl_vtable {
    pub destroy: unsafe fn(*mut TableTypeImpl),
    pub delete: unsafe fn(*mut TableTypeImpl),
}

pub static TableTypeImpl_VTABLE: rt::Const<(rt::VTable<TableTypeImpl_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TableTypeImpl_vtable {
        destroy: TableTypeImpl::dtor,
        delete: |p0| unsafe {
            TableTypeImpl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl TableTypeImpl {
    #[inline]
    pub unsafe fn new(element: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>, limits: Limits) -> Self {
        let mut this = Self {
            base: ExternTypeImpl::new(extern_kind::TABLE),
            element: __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(element),
            limits,
        };
        this.base.vptr = &raw const TableTypeImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TableTypeImpl_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_3dab3::<ValType, destroyer>::__Cr_dtor_7d081(&raw mut (*this).element);
        ExternTypeImpl::dtor(this as *mut ExternTypeImpl);
    }
}

impl TableType {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, TableTypeImpl>(this);
        if !p_1.is_null() {
            ((**(p_1 as *const *const TableTypeImpl_vtable)).delete)(p_1);
        }
    }

    pub unsafe fn make(
        element: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        limits: Limits,
    ) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        if (*element).to_bool() {
            let p_1 = rt::operator_new_nothrow(size_of::<TableTypeImpl>()) as *mut TableTypeImpl;
            if !p_1.is_null() {
                *p_1 = TableTypeImpl::new(element, limits);
            }
            __Cr_unique_ptr_3dab3::<Self, destroyer>::new_165(seal::<TableTypeImpl, Self>(p_1))
        } else {
            __Cr_unique_ptr_3dab3::<Self, destroyer>::new_157()
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        Self::make(&mut rt::scoped(ValType::copy(Self::element(this))).0, *Self::limits(this))
    }

    pub unsafe fn element(this: *const Self) -> *const ValType {
        (*impl__256::<Self, TableTypeImpl>(this)).element.get()
    }

    pub unsafe fn limits(this: *const Self) -> *const Limits {
        &raw const (*impl__256::<Self, TableTypeImpl>(this)).limits
    }
}

impl ExternType {
    pub unsafe fn table(this: *mut Self) -> *mut TableType {
        if Self::kind(this) == extern_kind::TABLE {
            seal::<TableTypeImpl, TableType>(impl_::<Self, ExternTypeImpl>(this) as *mut TableTypeImpl)
        } else {
            std::ptr::null_mut::<TableType>()
        }
    }

    pub unsafe fn table_const(this: *const Self) -> *const TableType {
        if Self::kind(this) == extern_kind::TABLE {
            seal_266::<TableTypeImpl, TableType>(impl__256::<Self, ExternTypeImpl>(this) as *const TableTypeImpl)
        } else {
            std::ptr::null::<TableType>()
        }
    }
}

// Memory Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryTypeImpl_vtable {
    pub destroy: unsafe fn(*mut MemoryTypeImpl),
    pub delete: unsafe fn(*mut MemoryTypeImpl),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryTypeImpl {
    pub vptr: *const rt::Table,
    pub kind: ExternKind,
    pub limits: Limits,
}

pub static MemoryTypeImpl_VTABLE: rt::Const<(rt::VTable<MemoryTypeImpl_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryTypeImpl_vtable {
        destroy: MemoryTypeImpl::dtor,
        delete: |p0| unsafe {
            MemoryTypeImpl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl MemoryTypeImpl {
    #[inline]
    pub unsafe fn new(limits: Limits) -> Self {
        let mut this = Self { vptr: std::ptr::null::<rt::Table>(), kind: 0, limits: rt::room!(Limits) };
        *(&raw mut this as *mut ExternTypeImpl) = ExternTypeImpl::new(extern_kind::MEMORY);
        this.vptr = &raw const MemoryTypeImpl_VTABLE.0.0.slots as *const rt::Table;
        this.limits = limits;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ExternTypeImpl::dtor(this as *mut ExternTypeImpl); }
}

impl MemoryType {
    pub unsafe fn make(limits: Limits) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        let p_1 = rt::operator_new_nothrow(size_of::<MemoryTypeImpl>()) as *mut MemoryTypeImpl;
        if !p_1.is_null() {
            *p_1 = MemoryTypeImpl::new(limits);
        }
        __Cr_unique_ptr_3dab3::<Self, destroyer>::new_165(seal::<MemoryTypeImpl, Self>(p_1))
    }

    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, MemoryTypeImpl>(this);
        if !p_1.is_null() {
            ((**(p_1 as *const *const MemoryTypeImpl_vtable)).delete)(p_1);
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> { Self::make(*Self::limits(this)) }

    pub unsafe fn limits(this: *const Self) -> *const Limits {
        &raw const (*impl__256::<Self, MemoryTypeImpl>(this)).limits
    }
}

impl ExternType {
    pub unsafe fn memory(this: *mut Self) -> *mut MemoryType {
        if Self::kind(this) == extern_kind::MEMORY {
            seal::<MemoryTypeImpl, MemoryType>(impl_::<Self, ExternTypeImpl>(this) as *mut MemoryTypeImpl)
        } else {
            std::ptr::null_mut::<MemoryType>()
        }
    }

    pub unsafe fn memory_const(this: *const Self) -> *const MemoryType {
        if Self::kind(this) == extern_kind::MEMORY {
            seal_266::<MemoryTypeImpl, MemoryType>(impl__256::<Self, ExternTypeImpl>(this) as *const MemoryTypeImpl)
        } else {
            std::ptr::null::<MemoryType>()
        }
    }
}

// Import Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportTypeImpl {
    pub module: vec<i8>,
    pub name: vec<i8>,
    pub type_: __Cr_unique_ptr_3dab3<ExternType, destroyer>,
}

impl ImportTypeImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_3dab3::<ExternType, destroyer>::__Cr_dtor_11d23(&raw mut (*this).type_);
        vec::<i8>::wasm_dtor_2bfef(&raw mut (*this).name);
        vec::<i8>::wasm_dtor_2bfef(&raw mut (*this).module);
    }

    #[inline]
    pub unsafe fn new(
        module: *mut vec<i8>,
        name: *mut vec<i8>,
        type_: *mut __Cr_unique_ptr_3dab3<ExternType, destroyer>,
    ) -> Self {
        Self {
            module: vec::<i8>::new(module),
            name: vec::<i8>::new(name),
            type_: __Cr_unique_ptr_3dab3::<ExternType, destroyer>::new(type_),
        }
    }
}

impl ImportType {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, ImportTypeImpl>(this);
        if !p_1.is_null() {
            ImportTypeImpl::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn make(
        module: *mut vec<i8>,
        name: *mut vec<i8>,
        type_: *mut __Cr_unique_ptr_3dab3<ExternType, destroyer>,
    ) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        if vec::<i8>::to_bool(module) && vec::<i8>::to_bool(name) && (*type_).to_bool() {
            let p_1 = rt::operator_new_nothrow(size_of::<ImportTypeImpl>()) as *mut ImportTypeImpl;
            if !p_1.is_null() {
                *p_1 = ImportTypeImpl::new(module, name, type_);
            }
            __Cr_unique_ptr_3dab3::<Self, destroyer>::new_165(seal::<ImportTypeImpl, Self>(p_1))
        } else {
            __Cr_unique_ptr_3dab3::<Self, destroyer>::new_157()
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        rt::temp!(t_1, vec<i8>);
        rt::temp!(t_2, vec<i8>);
        rt::temp!(t_3, __Cr_unique_ptr_3dab3<ExternType, destroyer>);
        vec::<i8>::copy(t_1.p(), Self::module(this));
        Self::make(
            t_1.live(),
            {
                vec::<i8>::copy(t_2.p(), Self::name(this));
                t_2.live()
            },
            {
                *t_3.p() = ExternType::copy(Self::type_(this));
                t_3.live()
            },
        )
    }

    pub unsafe fn module(this: *const Self) -> *const vec<i8> {
        &raw const (*impl__256::<Self, ImportTypeImpl>(this)).module
    }

    pub unsafe fn name(this: *const Self) -> *const vec<i8> {
        &raw const (*impl__256::<Self, ImportTypeImpl>(this)).name
    }

    pub unsafe fn type_(this: *const Self) -> *const ExternType {
        (*impl__256::<Self, ImportTypeImpl>(this)).type_.get()
    }
}

// Export Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExportTypeImpl {
    pub name: vec<i8>,
    pub type_: __Cr_unique_ptr_3dab3<ExternType, destroyer>,
}

impl ExportTypeImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_3dab3::<ExternType, destroyer>::__Cr_dtor_11d23(&raw mut (*this).type_);
        vec::<i8>::wasm_dtor_2bfef(&raw mut (*this).name);
    }

    #[inline]
    pub unsafe fn new(name: *mut vec<i8>, type_: *mut __Cr_unique_ptr_3dab3<ExternType, destroyer>) -> Self {
        Self { name: vec::<i8>::new(name), type_: __Cr_unique_ptr_3dab3::<ExternType, destroyer>::new(type_) }
    }
}

impl ExportType {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, ExportTypeImpl>(this);
        if !p_1.is_null() {
            ExportTypeImpl::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn make(
        name: *mut vec<i8>,
        type_: *mut __Cr_unique_ptr_3dab3<ExternType, destroyer>,
    ) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        if vec::<i8>::to_bool(name) && (*type_).to_bool() {
            let p_1 = rt::operator_new_nothrow(size_of::<ExportTypeImpl>()) as *mut ExportTypeImpl;
            if !p_1.is_null() {
                *p_1 = ExportTypeImpl::new(name, type_);
            }
            __Cr_unique_ptr_3dab3::<Self, destroyer>::new_165(seal::<ExportTypeImpl, Self>(p_1))
        } else {
            __Cr_unique_ptr_3dab3::<Self, destroyer>::new_157()
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        rt::temp!(t_1, vec<i8>);
        rt::temp!(t_2, __Cr_unique_ptr_3dab3<ExternType, destroyer>);
        vec::<i8>::copy(t_1.p(), Self::name(this));
        Self::make(t_1.live(), {
            *t_2.p() = ExternType::copy(Self::type_(this));
            t_2.live()
        })
    }

    pub unsafe fn name(this: *const Self) -> *const vec<i8> {
        &raw const (*impl__256::<Self, ExportTypeImpl>(this)).name
    }

    pub unsafe fn type_(this: *const Self) -> *const ExternType {
        (*impl__256::<Self, ExportTypeImpl>(this)).type_.get()
    }
}

pub unsafe fn VecToString(isolate: *mut Isolate, chars: *const vec<i8>) -> DirectHandle<String_> {
    let mut length = vec::<i8>::size(chars);
    // Some, but not all, {chars} vectors we get here are null-terminated,
    // so let's be robust to that.
    if length > 0 && *vec::<i8>::wasm_op_index_usize_const_57e7d(chars, length - 1) == 0 {
        length -= 1;
    }
    DirectHandle::<String_>::internal_new_T_674_f08ef(
        Factory::NewStringFromUtf8(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8>::new_T(vec::<i8>::get_const(chars), length),
            allocation_type::kYoung,
        )
        .ToHandleChecked(),
    )
}

// References

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefImpl<Ref, JSType> {
    pub val_: Handle<JSReceiver>,
    pub store_: *mut StoreImpl,
    pub _of: std::marker::PhantomData<(Ref, JSType)>,
}

impl<Ref: Copy> RefImpl<Ref, JSReceiver> {
    #[inline]
    pub unsafe fn make_DirectHandle_JSReceiver(
        store: *mut StoreImpl,
        obj: DirectHandle<JSReceiver>,
    ) -> __Cr_unique_ptr_3dab3<Ref, destroyer> {
        let self_ = rt::operator_new_nothrow(size_of::<Self>()) as *mut Self;
        if !self_.is_null() {
            *self_ = Self::new();
        }
        if self_.is_null() {
            return __Cr_unique_ptr_3dab3::<Ref, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        (*self_).store_ = store;
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        (*self_).val_ = GlobalHandles::internal_Create_T_19_50ebd::<JSReceiver>(
            Isolate::global_handles(StoreImpl::i_isolate(store)),
            obj.internal_op_deref_const_6bcd5(),
        );
        make_own::<Ref>(seal::<RefImpl<Ref, JSReceiver>, Ref>(self_))
    }

    #[inline]
    pub unsafe fn wasm_copy_const_793dd(this: *const Self) -> __Cr_unique_ptr_3dab3<Ref, destroyer> {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        Self::make_DirectHandle_JSReceiver(Self::store(this), Self::v8_object(this))
    }
}

impl<Ref: Copy, JSType: Copy> RefImpl<Ref, JSType> {
    #[inline]
    pub unsafe fn make(store: *mut StoreImpl, obj: DirectHandle<JSType>) -> __Cr_unique_ptr_3dab3<Ref, destroyer> {
        let self_ = rt::operator_new_nothrow(size_of::<Self>()) as *mut Self;
        if !self_.is_null() {
            *self_ = Self::new();
        }
        if self_.is_null() {
            return __Cr_unique_ptr_3dab3::<Ref, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        (*self_).store_ = store;
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        (*self_).val_ = Handle::<JSReceiver>::new_T_172::<JSType>(GlobalHandles::internal_Create_T_19_50ebd::<JSType>(
            Isolate::global_handles(StoreImpl::i_isolate(store)),
            obj.internal_op_deref_const_6bcd5(),
        ));
        make_own::<Ref>(seal::<RefImpl<Ref, JSType>, Ref>(self_))
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandles::Destroy(Self::location(this)); }

    #[inline]
    pub unsafe fn wasm_copy_const_cbbf7(this: *const Self) -> __Cr_unique_ptr_3dab3<Ref, destroyer> {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        Self::make(Self::store(this), Self::v8_object(this))
    }

    #[inline]
    pub unsafe fn store(this: *const Self) -> *mut StoreImpl { (*this).store_ }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { StoreImpl::i_isolate(Self::store(this)) }

    #[inline]
    pub unsafe fn v8_object(this: *const Self) -> DirectHandle<JSType> {
        DirectHandle::<JSType>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<JSReceiver, JSType>(
                (*this).val_,
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            val_: Handle::<JSReceiver>::new(),
            store_: std::ptr::null_mut::<StoreImpl>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn location(this: *const Self) -> *mut usize { (*this).val_.base.address() as *mut usize }
}

impl RefImpl<Ref, JSReceiver> {
    #[inline]
    pub unsafe fn get_host_info(this: *const Self) -> *mut rt::c_void {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        StoreImpl::GetHostInfo(
            Self::store(this),
            DirectHandle::<Object>::new_T_669::<JSReceiver>(Self::v8_object(this)),
            &raw const no_gc,
        )
    }

    #[inline]
    pub unsafe fn set_host_info(this: *mut Self, info: *mut rt::c_void, finalizer: Option<unsafe fn(*mut rt::c_void)>) {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        StoreImpl::SetHostInfo(
            Self::store(this),
            DirectHandle::<Object>::new_T_669::<JSReceiver>(Self::v8_object(this)),
            info,
            finalizer,
        );
    }
}

impl Ref {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, RefImpl<Self, JSReceiver>>(this);
        if !p_1.is_null() {
            RefImpl::<Self, JSReceiver>::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        RefImpl::<Self, JSReceiver>::wasm_copy_const_793dd(impl__256::<Self, RefImpl<Self, JSReceiver>>(this))
    }

    pub unsafe fn same(this: *const Self, that: *const Self) -> bool {
        let isolate = RefImpl::<Self, JSReceiver>::isolate(impl__256::<Self, RefImpl<Self, JSReceiver>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        Object::SameValue(
            Tagged_Object::new_TaggedImpl_1_usize(
                RefImpl::<Self, JSReceiver>::v8_object(impl__256::<Self, RefImpl<Self, JSReceiver>>(this))
                    .internal_op_deref_const_6bcd5()
                    .base
                    .base,
            ),
            Tagged_Object::new_TaggedImpl_1_usize(
                RefImpl::<Self, JSReceiver>::v8_object(impl__256::<Self, RefImpl<Self, JSReceiver>>(that))
                    .internal_op_deref_const_6bcd5()
                    .base
                    .base,
            ),
        )
    }

    pub unsafe fn get_host_info(this: *const Self) -> *mut rt::c_void {
        RefImpl::<Self, JSReceiver>::get_host_info(impl__256::<Self, RefImpl<Self, JSReceiver>>(this))
    }

    pub unsafe fn set_host_info(this: *mut Self, info: *mut rt::c_void, finalizer: Option<unsafe fn(*mut rt::c_void)>) {
        RefImpl::<Self, JSReceiver>::set_host_info(impl_::<Self, RefImpl<Self, JSReceiver>>(this), info, finalizer);
    }
}

//
// Runtime Objects

// Frames

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameImpl {
    pub instance: __Cr_unique_ptr_3dab3<Instance, destroyer>,
    pub func_index: u32,
    pub func_offset: usize,
    pub module_offset: usize,
}

impl FrameImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_3dab3::<Instance, destroyer>::__Cr_dtor_7e7ca(&raw mut (*this).instance);
    }

    #[inline]
    pub unsafe fn new(
        instance: *mut __Cr_unique_ptr_3dab3<Instance, destroyer>,
        func_index: u32,
        func_offset: usize,
        module_offset: usize,
    ) -> Self {
        Self {
            instance: __Cr_unique_ptr_3dab3::<Instance, destroyer>::new(instance),
            func_index,
            func_offset,
            module_offset,
        }
    }
}

impl Frame {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, FrameImpl>(this);
        if !p_1.is_null() {
            FrameImpl::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        let self_ = impl__256::<Self, FrameImpl>(this);
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<Instance, destroyer>);
            let p_1 = rt::operator_new_nothrow(size_of::<FrameImpl>()) as *mut FrameImpl;
            if !p_1.is_null() {
                *t_2.p() = Instance::copy((*self_).instance.op_arrow());
                *p_1 = FrameImpl::new(t_2.live(), (*self_).func_index, (*self_).func_offset, (*self_).module_offset);
            }
            __Cr_unique_ptr_3dab3::<Self, destroyer>::new_165(seal::<FrameImpl, Self>(p_1))
        }
    }

    pub unsafe fn instance(this: *const Self) -> *mut Instance { (*impl__256::<Self, FrameImpl>(this)).instance.get() }

    pub unsafe fn func_index(this: *const Self) -> u32 { (*impl__256::<Self, FrameImpl>(this)).func_index }

    pub unsafe fn func_offset(this: *const Self) -> usize { (*impl__256::<Self, FrameImpl>(this)).func_offset }

    pub unsafe fn module_offset(this: *const Self) -> usize { (*impl__256::<Self, FrameImpl>(this)).module_offset }
}

impl Trap {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, RefImpl<Self, JSReceiver>>(this);
        if !p_1.is_null() {
            RefImpl::<Self, JSReceiver>::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        RefImpl::<Self, JSReceiver>::wasm_copy_const_793dd(impl__256::<Self, RefImpl<Self, JSReceiver>>(this))
    }

    pub unsafe fn make(store_abs: *mut Store, message: *const vec<i8>) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        let store = impl_::<Store, StoreImpl>(store_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let string = VecToString(isolate, message);
        let exception = DirectHandle::<JSObject>::internal_new_T_674_f08ef(
            Factory::NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::error_function(isolate)),
                string,
                DirectHandle::<Object>::new(),
            ),
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            exception,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_wasm_uncatchable_symbol_f4265(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<True>(
                FactoryBase::<Factory>::internal_true_value_175bd(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            NONE,
        );
        RefImpl::<Self, JSReceiver>::make_DirectHandle_JSReceiver(
            store,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(exception),
        )
    }

    pub unsafe fn message(ret: *mut vec<i8>, this: *const Self) {
        let isolate = RefImpl::<Self, JSReceiver>::isolate(impl__256::<Self, RefImpl<Self, JSReceiver>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let message = DirectHandle::<JSMessageObject>::internal_new_T_674_f08ef(Isolate::CreateMessage(
            isolate,
            DirectHandle::<Object>::new_T_669::<JSReceiver>(RefImpl::<Self, JSReceiver>::v8_object(impl__256::<
                Self,
                RefImpl<Self, JSReceiver>,
            >(this))),
            std::ptr::null_mut::<MessageLocation>(),
        ));
        let mut result =
            MessageHandler::GetMessage(isolate, DirectHandle::<Object>::new_T_669::<JSMessageObject>(message));
        result = String_::Flatten_String__DirectHandle(isolate, result, allocation_type::kYoung);
        let mut length: usize = 0;
        let mut utf8 =
            String_::ToCString(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), &raw mut length);
        let _utf8 = rt::guard(&raw mut utf8);
        vec::<i8>::adopt(ret, length, unique_ptr_i8_array::__Cr_release_abd2b(&raw mut utf8));
    }
}

pub unsafe fn CreateFrameFromInternal(
    frames: DirectHandle<FixedArray>,
    index: u32,
    isolate: *mut Isolate,
    store: *mut StoreImpl,
) -> __Cr_unique_ptr_3dab3<Frame, destroyer> {
    let frame = DirectHandle::<CallSiteInfo>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<CallSiteInfo>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                frames.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                index,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let instance = DirectHandle::<WasmInstanceObject>::internal_new_T_Isolate_ptr_439a9(
        CallSiteInfo::GetWasmInstance(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let func_index = CallSiteInfo::GetWasmFunctionIndex(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let module_offset = CallSiteInfo::GetSourcePosition(frame) as usize;
    let module = WasmTrustedInstanceData::module(
        WasmInstanceObject::trusted_data(
            instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        )
        .op_arrow(),
    );
    let func_offset = module_offset.wrapping_sub(GetWasmFunctionOffset(module, func_index) as usize);
    {
        rt::temp!(t_2, __Cr_unique_ptr_3dab3<Instance, destroyer>);
        let p_1 = rt::operator_new_nothrow(size_of::<FrameImpl>()) as *mut FrameImpl;
        if !p_1.is_null() {
            *t_2.p() = GetInstance(store, instance);
            *p_1 = FrameImpl::new(t_2.live(), func_index, func_offset, module_offset);
        }
        __Cr_unique_ptr_3dab3::<Frame, destroyer>::new_165(seal::<FrameImpl, Frame>(p_1))
    }
}

impl Trap {
    /// may be null
    pub unsafe fn origin(this: *const Self) -> __Cr_unique_ptr_3dab3<Frame, destroyer> {
        let isolate = RefImpl::<Self, JSReceiver>::isolate(impl__256::<Self, RefImpl<Self, JSReceiver>>(this));
        PtrComprCageAccessScope::new(RefImpl::<Self, JSReceiver>::isolate(
            impl__256::<Self, RefImpl<Self, JSReceiver>>(this),
        ));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let frames = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(Isolate::GetSimpleStackTrace(
            isolate,
            RefImpl::<Self, JSReceiver>::v8_object(impl__256::<Self, RefImpl<Self, JSReceiver>>(this)),
        ));
        if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            frames.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        )) == 0
        {
            return __Cr_unique_ptr_3dab3::<Frame, destroyer>::new_157();
        }
        CreateFrameFromInternal(
            frames,
            0,
            isolate,
            RefImpl::<Self, JSReceiver>::store(impl__256::<Self, RefImpl<Self, JSReceiver>>(this)),
        )
    }

    /// may be empty, origin first
    pub unsafe fn trace(ret: *mut vec_unique_ptr_Frame_destroyer, this: *const Self) {
        let isolate = RefImpl::<Self, JSReceiver>::isolate(impl__256::<Self, RefImpl<Self, JSReceiver>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let frames = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(Isolate::GetSimpleStackTrace(
            isolate,
            RefImpl::<Self, JSReceiver>::v8_object(impl__256::<Self, RefImpl<Self, JSReceiver>>(this)),
        ));
        let num_frames = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            frames.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        // {num_frames} can be 0; the code below can handle that case.
        vec_unique_ptr_Frame_destroyer::wasm_make_uninitialized_usize_07c61(ret, num_frames as usize);
        let _result = rt::guard(ret);
        for i in 0..num_frames {
            {
                rt::temp!(t_2, __Cr_unique_ptr_3dab3<Frame, destroyer>);
                *t_2.p() = CreateFrameFromInternal(
                    frames,
                    i,
                    isolate,
                    RefImpl::<Self, JSReceiver>::store(impl__256::<Self, RefImpl<Self, JSReceiver>>(this)),
                );
                let a_1 = t_2.live();
                __Cr_unique_ptr_3dab3::<Frame, destroyer>::op_assign_unique_ptr_Frame_destroyer_ref(
                    vec_unique_ptr_Frame_destroyer::wasm_op_index_usize_9cb95(ret, i as usize),
                    a_1,
                );
            }
        }
        core::mem::forget(_result);
    }
}

impl Foreign {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, RefImpl<Self, JSReceiver>>(this);
        if !p_1.is_null() {
            RefImpl::<Self, JSReceiver>::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        RefImpl::<Self, JSReceiver>::wasm_copy_const_793dd(impl__256::<Self, RefImpl<Self, JSReceiver>>(this))
    }

    pub unsafe fn make(store_abs: *mut Store) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        let store = impl_::<Store, StoreImpl>(store_abs);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let isolate = StoreImpl::i_isolate(store);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        RefImpl::<Self, JSReceiver>::make_DirectHandle_JSReceiver(
            store,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(obj),
        )
    }
}

impl Module {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, RefImpl<Self, WasmModuleObject>>(this);
        if !p_1.is_null() {
            RefImpl::<Self, WasmModuleObject>::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        RefImpl::<Self, WasmModuleObject>::wasm_copy_const_cbbf7(impl__256::<Self, RefImpl<Self, WasmModuleObject>>(
            this,
        ))
    }

    pub unsafe fn validate(store_abs: *mut Store, binary: *const vec<i8>) -> bool {
        let isolate = StoreImpl::i_isolate(impl_::<Store, StoreImpl>(store_abs));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let bytes =
            base_VectorOf_T_usize_249_128b5::<u8>(vec::<i8>::get_const(binary) as *const u8, vec::<i8>::size(binary));
        let features = WasmEnabledFeatures::FromIsolate(isolate);
        rt::local!(imports, CompileTimeImports);
        CompileTimeImports::ctor(imports);
        let _imports = rt::guard(imports);
        {
            rt::temp!(t_1, CompileTimeImports);
            WasmEngine::SyncValidate(
                GetWasmEngine(),
                isolate,
                features,
                {
                    CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_1.p(), imports);
                    t_1.live()
                },
                bytes,
            )
        }
    }

    pub unsafe fn make(store_abs: *mut Store, binary: *const vec<i8>) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        let store = impl_::<Store, StoreImpl>(store_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _scope = rt::scoped(HandleScope::new(isolate));
        CheckAndHandleInterrupts(isolate);
        rt::local!(bytes, UniqueArray<u8, *const u8>);
        {
            rt::temp!(t_1, UniqueArray<u8>);
            base_UniqueCopyOf_T_usize_181_0ae59::<u8>(
                t_1.p(),
                vec::<i8>::get_const(binary) as *const u8,
                vec::<i8>::size(binary),
            );
            UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(bytes, t_1.live());
        }
        let _bytes = rt::guard(bytes);
        let features = WasmEnabledFeatures::FromIsolate(isolate);
        rt::local!(imports, CompileTimeImports);
        CompileTimeImports::ctor(imports);
        let _imports = rt::guard(imports);
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, isolate, c"ignored".as_ptr());
        let _thrower = rt::guard(thrower);
        let mut module = DirectHandle::<WasmModuleObject>::new();
        if {
            rt::temp!(t_2, CompileTimeImports);
            rt::temp!(t_3, UniqueArray<u8, *const u8>);
            !WasmEngine::SyncCompile(
                GetWasmEngine(),
                isolate,
                features,
                {
                    CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_2.p(), imports);
                    t_2.live()
                },
                thrower,
                {
                    UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_3.p(), bytes);
                    t_3.live()
                },
                basic_string_view::<i8, char_traits_i8>::new(),
                MaybeDirectHandle::<Map>::new(),
            )
            .internal_ToHandle_T_const_282_87837(&raw mut module)
        } {
            ErrorThrower::Reset(thrower); // The API provides no way to expose the error.
            return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        RefImpl::<Self, WasmModuleObject>::make(store, module)
    }

    pub unsafe fn imports(ret: *mut vec_unique_ptr_ImportType_destroyer, this: *const Self) {
        let isolate =
            RefImpl::<Self, WasmModuleObject>::isolate(impl__256::<Self, RefImpl<Self, WasmModuleObject>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let mut native_module = WasmModuleObject::native_module(
            RefImpl::<Self, WasmModuleObject>::v8_object(impl__256::<Self, RefImpl<Self, WasmModuleObject>>(this))
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        );
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
        let wire_bytes = NativeModule::wire_bytes(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
        let import_table = &raw const (*module).import_table;
        let size = vector_WasmImport::size(import_table);
        vec_unique_ptr_ImportType_destroyer::wasm_make_uninitialized_usize_07c61(ret, size);
        let _imports = rt::guard(ret);
        let mut i: u32 = 0;
        while (i as usize) < size {
            {
                let imp = vector_WasmImport::op_index_const(import_table, i as usize);
                rt::local!(module_name, vec<i8>);
                GetNameFromWireBytes(module_name, (*imp).module_name, wire_bytes);
                let _module_name = rt::guard(module_name);
                rt::local!(name, vec<i8>);
                GetNameFromWireBytes(name, (*imp).field_name, wire_bytes);
                let _name = rt::guard(name);
                let mut type_ = GetImportExportType(module, (*imp).kind, (*imp).index);
                let _type = rt::guard(&raw mut type_);
                {
                    rt::temp!(t_2, __Cr_unique_ptr_3dab3<ImportType, destroyer>);
                    *t_2.p() = ImportType::make(module_name, name, &raw mut type_);
                    let a_1 = t_2.live();
                    __Cr_unique_ptr_3dab3::<ImportType, destroyer>::op_assign_unique_ptr_ImportType_destroyer_ref(
                        vec_unique_ptr_ImportType_destroyer::wasm_op_index_usize_9cb95(ret, i as usize),
                        a_1,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        core::mem::forget(_imports);
    }
}

pub unsafe fn ExportsImpl(ret: *mut vec_unique_ptr_ExportType_destroyer, module_obj: DirectHandle<WasmModuleObject>) {
    let mut native_module =
        WasmModuleObject::native_module(module_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _native_module = rt::guard(&raw mut native_module);
    let module = NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
    let wire_bytes = NativeModule::wire_bytes(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
    let export_table = &raw const (*module).export_table;
    let size = vector_WasmExport::size(export_table);
    vec_unique_ptr_ExportType_destroyer::wasm_make_uninitialized_usize_07c61(ret, size);
    let _exports = rt::guard(ret);
    let mut i: u32 = 0;
    while (i as usize) < size {
        {
            let exp = vector_WasmExport::op_index_const(export_table, i as usize);
            rt::local!(name, vec<i8>);
            GetNameFromWireBytes(name, (*exp).name, wire_bytes);
            let _name = rt::guard(name);
            let mut type_ = GetImportExportType(module, (*exp).kind, (*exp).index);
            let _type = rt::guard(&raw mut type_);
            {
                rt::temp!(t_2, __Cr_unique_ptr_3dab3<ExportType, destroyer>);
                *t_2.p() = ExportType::make(name, &raw mut type_);
                let a_1 = t_2.live();
                __Cr_unique_ptr_3dab3::<ExportType, destroyer>::op_assign_unique_ptr_ExportType_destroyer_ref(
                    vec_unique_ptr_ExportType_destroyer::wasm_op_index_usize_9cb95(ret, i as usize),
                    a_1,
                );
            }
        }
        i = i.wrapping_add(1);
    }
    core::mem::forget(_exports);
}

impl Module {
    pub unsafe fn exports(ret: *mut vec_unique_ptr_ExportType_destroyer, this: *const Self) {
        let isolate =
            RefImpl::<Self, WasmModuleObject>::isolate(impl__256::<Self, RefImpl<Self, WasmModuleObject>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        ExportsImpl(
            ret,
            RefImpl::<Self, WasmModuleObject>::v8_object(impl__256::<Self, RefImpl<Self, WasmModuleObject>>(this)),
        );
    }

    pub unsafe fn serialize(ret: *mut vec<i8>, this: *const Self) {
        let isolate =
            RefImpl::<Self, WasmModuleObject>::isolate(impl__256::<Self, RefImpl<Self, WasmModuleObject>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let mut native_module = WasmModuleObject::native_module(
            RefImpl::<Self, WasmModuleObject>::v8_object(impl__256::<Self, RefImpl<Self, WasmModuleObject>>(this))
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        );
        let _native_module = rt::guard(&raw mut native_module);
        CompilationState::TierUpAllFunctions(NativeModule::compilation_state(
            CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module),
        ));
        let wire_bytes = NativeModule::wire_bytes(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
        let binary_size = wire_bytes.size();
        rt::local!(serializer, WasmSerializer);
        WasmSerializer::ctor(serializer, CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module));
        let _serializer = rt::guard(serializer);
        let serial_size = WasmSerializer::GetSerializedNativeModuleSize(serializer);
        let size_size = LEBHelper::sizeof_u64v(binary_size);
        vec::<i8>::wasm_make_uninitialized_usize_5e58d(
            ret,
            size_size.wrapping_add(binary_size).wrapping_add(serial_size),
        );
        let _buffer = rt::guard(ret);
        let mut ptr = vec::<i8>::get(ret);
        LEBHelper::write_u64v(&raw mut ptr as *mut *mut u8, binary_size);
        rt::memcpy(ptr as *mut rt::c_void, wire_bytes.begin() as *const rt::c_void, binary_size);
        ptr = ptr.add(binary_size);
        if !WasmSerializer::SerializeNativeModule(
            serializer,
            base_Vector_02473::<u8>::new_T_usize(ptr as *mut u8, serial_size),
        ) {
            // Serialization fails if no TurboFan code is present. This may happen
            // because the module does not have any functions, or because another thread
            // modifies the {NativeModule} concurrently. In this case, the serialized
            // module just contains the wire bytes.
            {
                rt::temp!(t_1, vec<i8>);
                vec::<i8>::wasm_make_uninitialized_usize_5e58d(t_1.p(), size_size.wrapping_add(binary_size));
                vec::<i8>::op_assign_Name_ref(ret, t_1.live());
            }
            let mut pointer = vec::<i8>::get(ret);
            LEBHelper::write_u64v(&raw mut pointer as *mut *mut u8, binary_size);
            rt::memcpy(pointer as *mut rt::c_void, wire_bytes.begin() as *const rt::c_void, binary_size);
        }
        core::mem::forget(_buffer);
    }

    pub unsafe fn deserialize(
        store_abs: *mut Store,
        serialized: *const vec<i8>,
    ) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        let store = impl_::<Store, StoreImpl>(store_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut ptr = vec::<i8>::get_const(serialized);
        let binary_size = ReadLebU64(&raw mut ptr);
        let size_size: isize = rt::ptr_diff(ptr, vec::<i8>::get_const(serialized));
        let serial_size = vec::<i8>::size(serialized).wrapping_sub(size_size as usize).wrapping_sub(binary_size);
        rt::local!(wire_bytes, UniqueArray<u8, *const u8>);
        {
            rt::temp!(t_1, UniqueArray<u8>);
            base_UniqueCopyOf_T_usize_181_0ae59::<u8>(t_1.p(), ptr as *const u8, binary_size);
            UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(wire_bytes, t_1.live());
        }
        let _wire_bytes = rt::guard(wire_bytes);
        let mut module_obj = DirectHandle::<WasmModuleObject>::new();
        if serial_size > 0 {
            // The C-API does not allow passing compile imports.
            // We thus use an empty `CompileTimeImports` object, analogous to module
            // creation.
            rt::local!(compile_imports, CompileTimeImports);
            CompileTimeImports::ctor(compile_imports);
            let _compile_imports = rt::guard(compile_imports);
            let features = WasmEnabledFeatures::FromIsolate(isolate);
            if !DeserializeNativeModule(
                isolate,
                features,
                base_Vector_d161b::<u8>::new_T_usize(ptr.add(binary_size) as *const u8, serial_size),
                wire_bytes,
                compile_imports,
                basic_string_view::<i8, char_traits_i8>::new(),
            )
            .internal_ToHandle_T_const_282_87837(&raw mut module_obj)
            {
                // We were given a serialized module, but failed to deserialize. Report
                // this as an error.
                return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
        } else {
            // No serialized module was given. This is fine, just create a module from
            // scratch.
            let mut binary = rt::room!(vec<i8>);
            vec::<i8>::wasm_make_uninitialized_usize_5e58d(&raw mut binary, binary_size);
            let _binary = rt::guard(&raw mut binary);
            rt::memcpy(vec::<i8>::get(&raw mut binary) as *mut rt::c_void, ptr as *const rt::c_void, binary_size);
            return Self::make(store_abs, &raw const binary);
        }
        RefImpl::<Self, WasmModuleObject>::make(store, module_obj)
    }
}

impl Shared_Module {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, vec<i8>>(this);
        if !p_1.is_null() {
            vec::<i8>::wasm_dtor_2bfef(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }
}

impl Module {
    pub unsafe fn share(this: *const Self) -> __Cr_unique_ptr_3dab3<Shared_Module, destroyer> {
        let p_1 = rt::operator_new(size_of::<vec<i8>>()) as *mut vec<i8>;
        Self::serialize(p_1, this);
        let shared = seal::<vec<i8>, Shared_Module>(p_1);
        make_own::<Shared_Module>(shared)
    }

    pub unsafe fn obtain(store: *mut Store, shared: *const Shared_Module) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        Self::deserialize(store, impl__256::<Shared_Module, vec<i8>>(shared))
    }
}

impl Extern {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, RefImpl<Self, JSReceiver>>(this);
        if !p_1.is_null() {
            RefImpl::<Self, JSReceiver>::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        RefImpl::<Self, JSReceiver>::wasm_copy_const_793dd(impl__256::<Self, RefImpl<Self, JSReceiver>>(this))
    }

    pub unsafe fn kind(this: *const Self) -> ExternKind {
        let isolate = RefImpl::<Self, JSReceiver>::isolate(impl__256::<Self, RefImpl<Self, JSReceiver>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let obj = RefImpl::<Self, JSReceiver>::v8_object(impl__256::<Self, RefImpl<Self, JSReceiver>>(this));
        if WasmExternalFunction::IsWasmExternalFunction(Tagged_Object::new_TaggedImpl_1_usize(
            obj.internal_op_deref_const_6bcd5().base.base,
        )) {
            return extern_kind::FUNC;
        }
        if IsWasmGlobalObject_Tagged_HeapObject(obj.internal_op_deref_const_6bcd5().base) {
            return extern_kind::GLOBAL;
        }
        if IsWasmTableObject_Tagged_HeapObject(obj.internal_op_deref_const_6bcd5().base) {
            return extern_kind::TABLE;
        }
        if IsWasmMemoryObject_Tagged_HeapObject(obj.internal_op_deref_const_6bcd5().base) {
            return extern_kind::MEMORY;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn type_(this: *const Self) -> __Cr_unique_ptr_3dab3<ExternType, destroyer> {
        match Self::kind(this) {
            extern_kind::FUNC => {
                return __Cr_unique_ptr_3dab3::<ExternType, destroyer>::__Cr_new_T_192_d4ff1::<FuncType>(
                    &mut rt::scoped(Func::type_(Self::func_const(this))).0,
                );
            }
            extern_kind::GLOBAL => {
                return __Cr_unique_ptr_3dab3::<ExternType, destroyer>::__Cr_new_T_192_d4ff1::<GlobalType>(
                    &mut rt::scoped(Global::type_(Self::global_const(this))).0,
                );
            }
            extern_kind::TABLE => {
                return __Cr_unique_ptr_3dab3::<ExternType, destroyer>::__Cr_new_T_192_d4ff1::<TableType>(
                    &mut rt::scoped(Table::type_(Self::table_const(this))).0,
                );
            }
            extern_kind::MEMORY => {
                return __Cr_unique_ptr_3dab3::<ExternType, destroyer>::__Cr_new_T_192_d4ff1::<MemoryType>(
                    &mut rt::scoped(Memory::type_(Self::memory_const(this))).0,
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn func(this: *mut Self) -> *mut Func {
        if Self::kind(this) == extern_kind::FUNC { this as *mut Func } else { std::ptr::null_mut::<Func>() }
    }

    pub unsafe fn global(this: *mut Self) -> *mut Global {
        if Self::kind(this) == extern_kind::GLOBAL { this as *mut Global } else { std::ptr::null_mut::<Global>() }
    }

    pub unsafe fn table(this: *mut Self) -> *mut Table {
        if Self::kind(this) == extern_kind::TABLE { this as *mut Table } else { std::ptr::null_mut::<Table>() }
    }

    pub unsafe fn memory(this: *mut Self) -> *mut Memory {
        if Self::kind(this) == extern_kind::MEMORY { this as *mut Memory } else { std::ptr::null_mut::<Memory>() }
    }

    pub unsafe fn func_const(this: *const Self) -> *const Func {
        if Self::kind(this) == extern_kind::FUNC { this as *const Func } else { std::ptr::null::<Func>() }
    }

    pub unsafe fn global_const(this: *const Self) -> *const Global {
        if Self::kind(this) == extern_kind::GLOBAL { this as *const Global } else { std::ptr::null::<Global>() }
    }

    pub unsafe fn table_const(this: *const Self) -> *const Table {
        if Self::kind(this) == extern_kind::TABLE { this as *const Table } else { std::ptr::null::<Table>() }
    }

    pub unsafe fn memory_const(this: *const Self) -> *const Memory {
        if Self::kind(this) == extern_kind::MEMORY { this as *const Memory } else { std::ptr::null::<Memory>() }
    }
}

pub unsafe fn extern_to_v8(ex: *const Extern) -> DirectHandle<JSReceiver> {
    RefImpl::<Extern, JSReceiver>::v8_object(impl__256::<Extern, RefImpl<Extern, JSReceiver>>(ex))
}

impl Func {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, RefImpl<Self, JSFunction>>(this);
        if !p_1.is_null() {
            RefImpl::<Self, JSFunction>::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        RefImpl::<Self, JSFunction>::wasm_copy_const_cbbf7(impl__256::<Self, RefImpl<Self, JSFunction>>(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncData {
    pub store: *mut Store,
    pub type_: __Cr_unique_ptr_3dab3<FuncType, destroyer>,
    pub kind: FuncData_Kind,
    pub callback: Option<unsafe fn(*const vec<Val>, *mut vec<Val>) -> __Cr_unique_ptr_3dab3<Trap, destroyer>>,
    pub finalizer: Option<unsafe fn(*mut rt::c_void)>,
    pub env: *mut rt::c_void,
}

impl FuncData {
    #[inline(always)]
    pub unsafe fn callback_with_env(
        &self,
    ) -> *mut Option<unsafe fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> __Cr_unique_ptr_3dab3<Trap, destroyer>>
    {
        &raw const self.callback
            as *mut Option<
                unsafe fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> __Cr_unique_ptr_3dab3<Trap, destroyer>,
            >
    }
}

impl FuncData {
    pub const kTypeID: ManagedTypeId = managed_type_id::kWasmFuncData;
}

pub type FuncData_Kind = u32;
impl FuncData {
    pub const kCallback: FuncData_Kind = 0;
    pub const kCallbackWithEnv: FuncData_Kind = 1;

    #[inline]
    pub unsafe fn new(store: *mut Store, type_: *const FuncType, kind: FuncData_Kind) -> Self {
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
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).finalizer.is_some() {
            rt::known((*this).finalizer)((*this).env);
        }
        __Cr_unique_ptr_3dab3::<FuncType, destroyer>::__Cr_dtor_2f47f(&raw mut (*this).type_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureHelper {
    pub _empty: u8,
}

impl SignatureHelper {
    #[inline]
    pub unsafe fn Canonicalize(type_: *mut FuncType) -> CanonicalTypeIndex {
        let mut types = vector_ValueType::new();
        let _types = rt::guard(&raw mut types);
        vector_ValueType::__Cr_reserve_usize_4df19(
            &raw mut types,
            vec_unique_ptr_ValType_destroyer::size(FuncType::results(type_))
                .wrapping_add(vec_unique_ptr_ValType_destroyer::size(FuncType::params(type_))),
        );
        // TODO(jkummerow): Consider making vec<> range-based for-iterable.
        let mut i: usize = 0;
        while i < vec_unique_ptr_ValType_destroyer::size(FuncType::results(type_)) {
            vector_ValueType::__Cr_push_back_T_780bf(
                &raw mut types,
                WasmValKindToV8(ValType::kind(
                    (*vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_const_964e9(FuncType::results(type_), i))
                        .op_arrow(),
                )),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < vec_unique_ptr_ValType_destroyer::size(FuncType::params(type_)) {
            vector_ValueType::__Cr_push_back_T_780bf(
                &raw mut types,
                WasmValKindToV8(ValType::kind(
                    (*vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_const_964e9(FuncType::params(type_), i))
                        .op_arrow(),
                )),
            );
            i += 1;
        }
        let non_canonical_sig = Signature::<ValueType>::new(
            vec_unique_ptr_ValType_destroyer::size(FuncType::results(type_)),
            vec_unique_ptr_ValType_destroyer::size(FuncType::params(type_)),
            vector_ValueType::data(&raw mut types),
        );
        TypeCanonicalizer::AddRecursiveGroup(GetTypeCanonicalizer(), &raw const non_canonical_sig)
    }

    #[inline]
    pub unsafe fn FromV8Sig(sig: *const CanonicalSig) -> __Cr_unique_ptr_3dab3<FuncType, destroyer> {
        let result_arity =
            Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) as i32;
        let param_arity =
            Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) as i32;
        let mut results = rt::room!(vec_unique_ptr_ValType_destroyer);
        vec_unique_ptr_ValType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut results, result_arity as usize);
        let _results = rt::guard(&raw mut results);
        let mut params = rt::room!(vec_unique_ptr_ValType_destroyer);
        vec_unique_ptr_ValType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut params, param_arity as usize);
        let _params = rt::guard(&raw mut params);
        for i in 0..result_arity {
            {
                rt::temp!(t_2, __Cr_unique_ptr_3dab3<ValType, destroyer>);
                *t_2.p() = ValType::make(V8ValueTypeToWasm_CanonicalValueType(
                    Signature::<CanonicalValueType>::GetReturn(sig as *const Signature<CanonicalValueType>, i as usize),
                ));
                let a_1 = t_2.live();
                __Cr_unique_ptr_3dab3::<ValType, destroyer>::op_assign_unique_ptr_ValType_destroyer_ref(
                    vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_9cb95(&raw mut results, i as usize),
                    a_1,
                );
            }
        }
        for i in 0..param_arity {
            {
                rt::temp!(t_4, __Cr_unique_ptr_3dab3<ValType, destroyer>);
                *t_4.p() = ValType::make(V8ValueTypeToWasm_CanonicalValueType(
                    Signature::<CanonicalValueType>::GetParam(sig as *const Signature<CanonicalValueType>, i as usize),
                ));
                let a_3 = t_4.live();
                __Cr_unique_ptr_3dab3::<ValType, destroyer>::op_assign_unique_ptr_ValType_destroyer_ref(
                    vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_9cb95(&raw mut params, i as usize),
                    a_3,
                );
            }
        }
        FuncType::make(&raw mut params, &raw mut results)
    }

    #[inline]
    pub unsafe fn GetSig(function: DirectHandle<JSFunction>) -> *const CanonicalSig {
        WasmCapiFunction::sig(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, WasmCapiFunction>(
                function.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
    }
}

pub unsafe fn make_func(
    store_abs: *mut Store,
    mut data: shared_ptr<FuncData>,
) -> __Cr_unique_ptr_3dab3<Func, destroyer> {
    let _data = rt::guard(&raw mut data);
    let store = impl_::<Store, StoreImpl>(store_abs);
    let isolate = StoreImpl::i_isolate(store);
    let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    CheckAndHandleInterrupts(isolate);
    let embedder_data = DirectHandle::<CppGCManaged<FuncData>>::internal_new_T_674_f08ef(
        CppGCManaged::<FuncData>::Create_shared_ptr_FuncData(
            isolate,
            size_of::<FuncData>(),
            <shared_ptr<FuncData>>::__Cr_new_T_d58d3(data),
            allocation_type::kYoung,
        ),
    );
    let sig_index = SignatureHelper::Canonicalize((*data.op_arrow()).type_.get());
    let sig = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), sig_index);
    let function = WasmCapiFunction::New(
        isolate,
        rt::fn_address(FuncData::v8_callback as unsafe fn(usize, usize) -> usize),
        DirectHandle::<CppGCManagedBase>::new_T_669::<CppGCManaged<FuncData>>(embedder_data),
        sig,
    );
    WasmImportData::set_callable(
        internal_TrustedCast_T_SourceLocation_390_30c0d::<
            internal_Union_e13b5<WasmTrustedInstanceData, WasmImportData>,
            WasmImportData,
        >(
            WasmInternalFunction::implicit_arg(
                WasmFunctionData::internal(
                    SharedFunctionInfo::wasm_capi_function_data(
                        JSFunction::shared(
                            function.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSFunction
                        )
                        .op_arrow(),
                    )
                    .op_arrow() as *const WasmFunctionData,
                )
                .op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
        Tagged_Union_JSReceiver_Undefined::internal_new_T_674_418ab::<WasmCapiFunction>(
            function.internal_op_deref_const_6bcd5(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    let mut func =
        RefImpl::<Func, JSFunction>::make(store, DirectHandle::<JSFunction>::new_T_669::<WasmCapiFunction>(function));
    let _func = rt::guard(&raw mut func);
    core::mem::forget(_func);
    func
}

impl Func {
    pub unsafe fn make(
        store: *mut Store,
        type_: *const FuncType,
        callback: Option<unsafe fn(*const vec<Val>, *mut vec<Val>) -> __Cr_unique_ptr_3dab3<Trap, destroyer>>,
    ) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        let mut data = make_shared_FuncData_2bcc(store, type_, FuncData::kCallback);
        let _data = rt::guard(&raw mut data);
        (*data.op_arrow()).callback = callback;
        make_func(store, <shared_ptr<FuncData>>::__Cr_new_T_d58d3(data))
    }

    pub unsafe fn make_void_ptr(
        store: *mut Store,
        type_: *const FuncType,
        callback: Option<
            unsafe fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> __Cr_unique_ptr_3dab3<Trap, destroyer>,
        >,
        env: *mut rt::c_void,
        finalizer: Option<unsafe fn(*mut rt::c_void)>,
    ) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        let mut data = make_shared_FuncData_2bcc(store, type_, FuncData::kCallbackWithEnv);
        let _data = rt::guard(&raw mut data);
        *(*data.op_arrow()).callback_with_env() = callback;
        (*data.op_arrow()).env = env;
        (*data.op_arrow()).finalizer = finalizer;
        make_func(store, <shared_ptr<FuncData>>::__Cr_new_T_d58d3(data))
    }

    pub unsafe fn type_(this: *const Self) -> __Cr_unique_ptr_3dab3<FuncType, destroyer> {
        let isolate = RefImpl::<Self, JSFunction>::isolate(impl__256::<Self, RefImpl<Self, JSFunction>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let func = RefImpl::<Self, JSFunction>::v8_object(impl__256::<Self, RefImpl<Self, JSFunction>>(this));
        if WasmCapiFunction::IsWasmCapiFunction(Tagged_Object::new_TaggedImpl_1_usize(
            func.internal_op_deref_const_6bcd5().base.base,
        )) {
            return SignatureHelper::FromV8Sig(SignatureHelper::GetSig(func));
        }
        let function = internal_Cast_T_SourceLocation_520_cef79::<JSFunction, WasmExportedFunction>(
            func,
            SourceLocation::CurrentIfDebug(),
        );
        let data = SharedFunctionInfo::wasm_exported_function_data(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSFunction)
                .op_arrow(),
        );
        FunctionSigToFuncType(
            (*vector_WasmFunction::op_index_const(
                &raw const (*WasmTrustedInstanceData::module(
                    WasmExportedFunctionData::instance_data(data.op_arrow()).op_arrow(),
                ))
                .functions,
                WasmExportedFunctionData::function_index(data.op_arrow()) as usize,
            ))
            .sig,
        )
    }

    pub unsafe fn param_arity(this: *const Self) -> usize {
        let isolate = RefImpl::<Self, JSFunction>::isolate(impl__256::<Self, RefImpl<Self, JSFunction>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let func = RefImpl::<Self, JSFunction>::v8_object(impl__256::<Self, RefImpl<Self, JSFunction>>(this));
        if WasmCapiFunction::IsWasmCapiFunction(Tagged_Object::new_TaggedImpl_1_usize(
            func.internal_op_deref_const_6bcd5().base.base,
        )) {
            return Signature::<CanonicalValueType>::parameter_count(
                SignatureHelper::GetSig(func) as *const Signature<CanonicalValueType>
            );
        }
        let function = internal_Cast_T_SourceLocation_520_cef79::<JSFunction, WasmExportedFunction>(
            func,
            SourceLocation::CurrentIfDebug(),
        );
        let data = SharedFunctionInfo::wasm_exported_function_data(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSFunction)
                .op_arrow(),
        );
        let sig = (*vector_WasmFunction::op_index_const(
            &raw const (*WasmTrustedInstanceData::module(
                WasmExportedFunctionData::instance_data(data.op_arrow()).op_arrow(),
            ))
            .functions,
            WasmExportedFunctionData::function_index(data.op_arrow()) as usize,
        ))
        .sig;
        Signature::<ValueType>::parameter_count(sig)
    }

    pub unsafe fn result_arity(this: *const Self) -> usize {
        let isolate = RefImpl::<Self, JSFunction>::isolate(impl__256::<Self, RefImpl<Self, JSFunction>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let func = RefImpl::<Self, JSFunction>::v8_object(impl__256::<Self, RefImpl<Self, JSFunction>>(this));
        if WasmCapiFunction::IsWasmCapiFunction(Tagged_Object::new_TaggedImpl_1_usize(
            func.internal_op_deref_const_6bcd5().base.base,
        )) {
            return Signature::<CanonicalValueType>::return_count(
                SignatureHelper::GetSig(func) as *const Signature<CanonicalValueType>
            );
        }
        let function = internal_Cast_T_SourceLocation_520_cef79::<JSFunction, WasmExportedFunction>(
            func,
            SourceLocation::CurrentIfDebug(),
        );
        let data = SharedFunctionInfo::wasm_exported_function_data(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSFunction)
                .op_arrow(),
        );
        let sig = (*vector_WasmFunction::op_index_const(
            &raw const (*WasmTrustedInstanceData::module(
                WasmExportedFunctionData::instance_data(data.op_arrow()).op_arrow(),
            ))
            .functions,
            WasmExportedFunctionData::function_index(data.op_arrow()) as usize,
        ))
        .sig;
        Signature::<ValueType>::return_count(sig)
    }
}

pub unsafe fn V8RefValueToWasm(
    store: *mut StoreImpl,
    mut value: DirectHandle<Object>,
) -> __Cr_unique_ptr_3dab3<Ref, destroyer> {
    if IsNull(value.internal_op_deref_const_1a7e3()) || IsWasmNull(value.internal_op_deref_const_1a7e3()) {
        return __Cr_unique_ptr_3dab3::<Ref, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    if IsWasmFuncRef(value.internal_op_deref_const_1a7e3()) {
        let isolate = StoreImpl::i_isolate(store);
        value = DirectHandle::<Object>::new_T_669::<JSFunction>(WasmInternalFunction::GetOrCreateExternal(
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmInternalFunction>(
                WasmFuncRef::internal(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmFuncRef>(
                        value.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                ),
                isolate,
            ),
        ));
    }
    RefImpl::<Ref, JSReceiver>::make_DirectHandle_JSReceiver(
        store,
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(value, SourceLocation::CurrentIfDebug()),
    )
}

pub unsafe fn WasmRefToWasmValue(isolate: *mut Isolate, ref_: *const Ref, use_wasm_null: bool) -> Tagged_Object {
    if ref_.is_null() {
        return if use_wasm_null {
            internal_Cast_T_SourceLocation_520_aeb07::<WasmNull>(FactoryBase::<Factory>::internal_wasm_null_b62c8(Isolate::factory(isolate) as *mut FactoryBase<Factory>).internal_op_deref_const_a21ff(), SourceLocation::CurrentIfDebug())
        } else {
            internal_Cast_T_SourceLocation_520_aeb07::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_deref_const_a21ff(),
                SourceLocation::CurrentIfDebug(),
            )
        };
    }
    let obj = RefImpl::<Ref, JSReceiver>::v8_object(impl__256::<Ref, RefImpl<Ref, JSReceiver>>(ref_))
        .internal_op_deref_const_6bcd5();
    if use_wasm_null {
        rt::check!(
            WasmExternalFunction::IsWasmExternalFunction(Tagged_Object::new_TaggedImpl_1_usize(obj.base.base)),
            V8_Fatal,
            c"i::WasmExternalFunction::IsWasmExternalFunction(obj)"
        );
        return Tagged_Object::new_TaggedImpl_1_usize(
            WasmExternalFunction::func_ref(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, WasmExternalFunction>(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .base
            .base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(obj.base.base)
}

pub unsafe fn PrepareFunctionData(
    isolate: *mut Isolate,
    function_data: DirectHandle<WasmExportedFunctionData>,
    sig: *const CanonicalSig,
) {
    // If the data is already populated, return immediately.
    // TODO(saelo): We need to use full pointer comparison here while not all Code
    // objects have migrated into trusted space.
    if !WasmExportedFunctionData::c_wrapper_code(
        function_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    )
    .base
    .base
    .SafeEquals_1(
        Builtins::code_handle(Isolate::builtins(isolate), builtin::Illegal).internal_op_deref_const_a21ff().base.base,
    ) {
        return;
    }
    // Compile wrapper code.
    let wrapper_code = DirectHandle::<Code>::internal_new_T_674_f08ef(CompileCWasmEntry(isolate, sig));
    WasmExportedFunctionData::set_c_wrapper_code(
        function_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        wrapper_code.internal_op_deref_const_6bcd5(),
        UPDATE_WRITE_BARRIER,
    );
    // Compute packed args size.
    WasmExportedFunctionData::set_packed_args_size(
        function_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        CWasmArgumentsPacker::TotalSize(sig),
    );
}

pub unsafe fn PushArgs(
    sig: *const CanonicalSig,
    args: *const vec<Val>,
    packer: *mut CWasmArgumentsPacker,
    store: *mut StoreImpl,
) {
    let mut i: usize = 0;
    while i < Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) {
        let type_ = Signature::<CanonicalValueType>::GetParam(sig as *const Signature<CanonicalValueType>, i);
        match type_.base.kind() {
            kI32 => {
                CWasmArgumentsPacker::Push::<i32>(
                    packer,
                    Val::i32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, i)),
                );
            }
            kI64 => {
                CWasmArgumentsPacker::Push::<isize>(
                    packer,
                    Val::i64_(vec::<Val>::wasm_op_index_usize_const_964e9(args, i)),
                );
            }
            kF32 => {
                CWasmArgumentsPacker::Push::<f32>(
                    packer,
                    Val::f32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, i)),
                );
            }
            kF64 => {
                CWasmArgumentsPacker::Push::<f64>(
                    packer,
                    Val::f64__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, i)),
                );
            }
            kRef | kRefNull => {
                // TODO(14034): Make sure this works for all heap types.
                CWasmArgumentsPacker::Push::<usize>(
                    packer,
                    WasmRefToWasmValue(
                        StoreImpl::i_isolate(store),
                        Val::ref_(vec::<Val>::wasm_op_index_usize_const_964e9(args, i)),
                        type_.base.use_wasm_null(),
                    )
                    .base
                    .ptr(),
                );
            }
            kS128 => {
                // TODO(14034): Implement.
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            kI8 | kI16 | kF16 | kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        i += 1;
    }
}

pub unsafe fn PopArgs(
    sig: *const CanonicalSig,
    results: *mut vec<Val>,
    packer: *mut CWasmArgumentsPacker,
    store: *mut StoreImpl,
) {
    CWasmArgumentsPacker::Reset(packer);
    let isolate = StoreImpl::i_isolate(store);
    let mut ref_values = DirectHandleVector::<Object>::new_T::<Isolate>(isolate);
    let _ref_values = rt::guard(&raw mut ref_values);
    let mut i: usize = 0;
    while i < Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) {
        let type_ = Signature::<CanonicalValueType>::GetReturn(sig as *const Signature<CanonicalValueType>, i);
        match type_.base.kind() {
            kI32 => {
                rt::temp!(t_2, Val);
                *t_2.p() = Val::new_i32(CWasmArgumentsPacker::Pop::<i32>(packer));
                let a_1 = t_2.live();
                Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, i), a_1);
            }
            kI64 => {
                rt::temp!(t_4, Val);
                *t_4.p() = Val::new_isize(CWasmArgumentsPacker::Pop::<isize>(packer));
                let a_3 = t_4.live();
                Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, i), a_3);
            }
            kF32 => {
                rt::temp!(t_6, Val);
                *t_6.p() = Val::new_f32(CWasmArgumentsPacker::Pop::<f32>(packer));
                let a_5 = t_6.live();
                Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, i), a_5);
            }
            kF64 => {
                rt::temp!(t_8, Val);
                *t_8.p() = Val::new_f64(CWasmArgumentsPacker::Pop::<f64>(packer));
                let a_7 = t_8.live();
                Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, i), a_7);
            }
            kRef | kRefNull => {
                let raw = CWasmArgumentsPacker::Pop::<usize>(packer);
                DirectHandleVector::<Object>::emplace_back_Tagged_Object_Isolate_ptr_ref(
                    &raw mut ref_values,
                    Tagged_Object::new_usize(raw),
                    isolate,
                );
            }
            kS128 => {
                // TODO(14034): Implement.
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            kI8 | kI16 | kF16 | kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        i += 1;
    }
    if DirectHandleVector::<Object>::empty(&raw const ref_values) {
        return;
    }
    let mut ref_index: usize = 0;
    let mut i: usize = 0;
    while i < Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) {
        if Signature::<CanonicalValueType>::GetReturn(sig as *const Signature<CanonicalValueType>, i).base.is_ref() {
            // TODO(14034): Make sure this works for all heap types.
            {
                rt::temp!(t_10, __Cr_unique_ptr_3dab3<Ref, destroyer>);
                rt::temp!(t_11, Val);
                *t_10.p() =
                    V8RefValueToWasm(store, *DirectHandleVector::<Object>::op_index(&raw mut ref_values, ref_index));
                *t_11.p() = Val::new_unique_ptr_Ref_destroyer_ref(t_10.live());
                let a_9 = t_11.live();
                Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, i), a_9);
            }
            ref_index = ref_index.wrapping_add(1);
        }
        i += 1;
    }
}

pub unsafe fn CallWasmCapiFunction(
    data: internal_Tagged_c3d49<WasmCapiFunctionData>,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    let mut func_data = CppGCManaged::<FuncData>::ptr::<{ TypeIdForManaged::<FuncData>::internal_value_1803a }>(
        internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<FuncData>>(
            WasmCapiFunctionData::embedder_data(data.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
    );
    let _func_data = rt::guard(&raw mut func_data);
    if (*CppGCManaged_Ptr::<FuncData>::op_arrow(&raw mut func_data)).kind == FuncData::kCallback {
        return rt::known((*CppGCManaged_Ptr::<FuncData>::op_arrow(&raw mut func_data)).callback)(args, results);
    }
    rt::known(*(*CppGCManaged_Ptr::<FuncData>::op_arrow(&raw mut func_data)).callback_with_env())(
        (*CppGCManaged_Ptr::<FuncData>::op_arrow(&raw mut func_data)).env,
        args,
        results,
    )
}

pub unsafe fn GetProperException(
    isolate: *mut Isolate,
    maybe_exception: DirectHandle<Object>,
) -> DirectHandle<JSReceiver> {
    if IsJSReceiver(maybe_exception.internal_op_deref_const_1a7e3()) {
        return internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
            maybe_exception,
            SourceLocation::CurrentIfDebug(),
        );
    }
    if IsTerminationException(maybe_exception.internal_op_deref_const_1a7e3()) {
        let mut string = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"TerminationException".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        return DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(
            Factory::NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::error_function(isolate)),
                string,
                DirectHandle::<Object>::new(),
            ),
        );
    }
    let maybe_string = Object::ToString_Object_DirectHandle(isolate, maybe_exception);
    let mut string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
        FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    if !maybe_string.internal_ToHandle_T_const_282_87837(&raw mut string) {
        // If converting the {maybe_exception} to string threw another exception,
        // just give up and leave {string} as the empty string.
        Isolate::clear_exception(isolate);
    }
    // {NewError} cannot fail when its input is a plain String, so we always
    // get an Error object here.
    DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(
        internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSReceiver>(
            Factory::NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::error_function(isolate)),
                string,
                DirectHandle::<Object>::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        ),
    )
}

impl Func {
    pub unsafe fn call(
        this: *const Self,
        args: *const vec<Val>,
        results: *mut vec<Val>,
    ) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
        let func = impl__256::<Self, RefImpl<Self, JSFunction>>(this);
        let store = RefImpl::<Self, JSFunction>::store(func);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let raw_function_data = SharedFunctionInfo::GetTrustedData(
            JSFunction::shared(
                RefImpl::<Self, JSFunction>::v8_object(func).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
            .op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        );
        // WasmCapiFunctions can be called directly.
        let mut data = <internal_Tagged_c3d49<WasmCapiFunctionData>>::new();
        if TryCast_a155(raw_function_data, &raw mut data) {
            return CallWasmCapiFunction(data, args, results);
        }
        let function_data = DirectHandle::<WasmExportedFunctionData>::internal_new_T_Isolate_ptr_439a9(
            SbxCast_0230(raw_function_data, SourceLocation::CurrentIfDebug()),
            isolate,
        );
        let instance_data = DirectHandle::<WasmTrustedInstanceData>::internal_new_T_Isolate_ptr_439a9(
            WasmExportedFunctionData::instance_data(
                function_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            isolate,
        );
        let function_index = WasmExportedFunctionData::function_index(
            function_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        let module =
            WasmTrustedInstanceData::module(instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        // Caching {sig} would reduce overhead substantially.
        let sig = TypeCanonicalizer::LookupFunctionSignature(
            GetTypeCanonicalizer(),
            WasmModule::canonical_sig_id(
                module,
                (*vector_WasmFunction::op_index_const(&raw const (*module).functions, function_index as usize))
                    .sig_index,
            ),
        );
        PrepareFunctionData(isolate, function_data, sig);
        let wrapper_code = DirectHandle::<Code>::internal_new_T_Isolate_ptr_439a9(
            WasmExportedFunctionData::c_wrapper_code(
                function_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        let call_target = WasmInternalFunction::call_target(
            WasmFunctionData::internal(
                function_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const WasmFunctionData
            )
            .op_arrow(),
        );
        rt::local!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(
            packer,
            WasmExportedFunctionData::packed_args_size(
                function_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ) as usize,
        );
        let _packer = rt::guard(packer);
        PushArgs(sig, args, packer, store);
        let object_ref: DirectHandle<Object>;
        if function_index < (*module).num_imported_functions as i32 {
            object_ref = direct_handle_Object(
                WasmDispatchTableForImports::implicit_arg(
                    WasmTrustedInstanceData::dispatch_table_for_imports(
                        instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .op_arrow(),
                    function_index,
                ),
                isolate,
            );
            if Is_WasmImportData_Object(object_ref.internal_op_deref_const_1a7e3()) {
                let import_data = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<WasmImportData>(
                    object_ref.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                );
                let jsfunc = internal_Cast_T_SourceLocation_520_31341::<
                    internal_Union_e13b5<JSReceiver, Undefined>,
                    JSFunction,
                >(
                    WasmImportData::callable(import_data.op_arrow()), SourceLocation::CurrentIfDebug()
                );
                let mut data = SharedFunctionInfo::GetTrustedData(
                    JSFunction::shared(jsfunc.op_arrow()).op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                );
                let mut trusted_data = <internal_Tagged_c3d49<WasmCapiFunctionData>>::new();
                if TryCast_a155(data, &raw mut trusted_data) {
                    return CallWasmCapiFunction(trusted_data, args, results);
                }
                // TODO(jkummerow): Imported and then re-exported JavaScript functions
                // are not supported yet. If we support C-API + JavaScript, we'll need
                // to call those here.
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            } else {
                // A WasmFunction from another module.
            }
        } else {
            // TODO(42204563): Avoid crashing if the instance object is not available.
            rt::check!(
                WasmTrustedInstanceData::has_instance_object(
                    instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
                c"instance_data->has_instance_object()"
            );
            object_ref = DirectHandle::<Object>::new_T_669::<WasmInstanceObject>(
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmInstanceObject>(
                    WasmTrustedInstanceData::instance_object(
                        instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    isolate,
                ),
            );
        }
        Execution::CallWasm(isolate, wrapper_code, call_target, object_ref, CWasmArgumentsPacker::argv(packer));
        if Isolate::has_exception(isolate) {
            let exception = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
            Isolate::clear_exception(isolate);
            return RefImpl::<Trap, JSReceiver>::make_DirectHandle_JSReceiver(
                store,
                GetProperException(isolate, exception),
            );
        }
        PopArgs(sig, results, packer, store);
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl FuncData {
    pub unsafe fn v8_callback(host_data_foreign: usize, argv: usize) -> usize {
        let mut self_ = CppGCManaged::<Self>::ptr::<{ TypeIdForManaged::<Self>::internal_value_1803a }>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<CppGCManaged<Self>>(
                Tagged_Object::new_usize(host_data_foreign),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        let _self = rt::guard(&raw mut self_);
        let store = impl_::<Store, StoreImpl>((*CppGCManaged_Ptr::<Self>::op_arrow(&raw mut self_)).store);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _scope = rt::scoped(HandleScope::new(isolate));
        Isolate::set_context(
            isolate,
            <internal_Tagged_c3d49<crate::src::objects::contexts::Context>>::internal_new_T_768_2b277::<NativeContext>(
                Utils::OpenDirectHandle_Context_ptr(Local::<Context>::op_deref(&StoreImpl::context(store)), false)
                    .internal_op_deref_const_6bcd5(),
            ),
        );
        let param_types = FuncType::params((*CppGCManaged_Ptr::<Self>::op_arrow(&raw mut self_)).type_.op_arrow());
        let result_types = FuncType::results((*CppGCManaged_Ptr::<Self>::op_arrow(&raw mut self_)).type_.op_arrow());
        let num_param_types = vec_unique_ptr_ValType_destroyer::size(param_types) as i32;
        let num_result_types = vec_unique_ptr_ValType_destroyer::size(result_types) as i32;
        let mut params = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut params, num_param_types as usize);
        let _params = rt::guard(&raw mut params);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut results, num_result_types as usize);
        let _results = rt::guard(&raw mut results);
        let mut ref_params = DirectHandleVector::<Object>::new_T::<Isolate>(isolate);
        let _ref_params = rt::guard(&raw mut ref_params);
        let mut p = argv;
        for i in 0..num_param_types {
            match ValType::kind(
                (*vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_const_964e9(param_types, i as usize))
                    .op_arrow(),
            ) {
                val_kind::I32 => {
                    {
                        rt::temp!(t_2, Val);
                        *t_2.p() = Val::new_i32(base_ReadUnalignedValue_usize_28_77a81::<i32>(p));
                        let a_1 = t_2.live();
                        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut params, i as usize), a_1);
                    }
                    p = p.wrapping_add(4);
                }
                val_kind::I64 => {
                    {
                        rt::temp!(t_4, Val);
                        *t_4.p() = Val::new_isize(base_ReadUnalignedValue_usize_28_77a81::<isize>(p));
                        let a_3 = t_4.live();
                        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut params, i as usize), a_3);
                    }
                    p = p.wrapping_add(8);
                }
                val_kind::F32 => {
                    {
                        rt::temp!(t_6, Val);
                        *t_6.p() = Val::new_f32(base_ReadUnalignedValue_usize_28_77a81::<f32>(p));
                        let a_5 = t_6.live();
                        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut params, i as usize), a_5);
                    }
                    p = p.wrapping_add(4);
                }
                val_kind::F64 => {
                    {
                        rt::temp!(t_8, Val);
                        *t_8.p() = Val::new_f64(base_ReadUnalignedValue_usize_28_77a81::<f64>(p));
                        let a_7 = t_8.live();
                        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut params, i as usize), a_7);
                    }
                    p = p.wrapping_add(8);
                }
                val_kind::EXTERNREF | val_kind::FUNCREF => {
                    let raw = base_ReadUnalignedValue_usize_28_77a81::<usize>(p);
                    p = p.wrapping_add(size_of::<usize>());
                    DirectHandleVector::<Object>::emplace_back_Tagged_Object_Isolate_ptr_ref(
                        &raw mut ref_params,
                        Tagged_Object::new_usize(raw),
                        isolate,
                    );
                }
                _ => {}
            }
        }
        if !DirectHandleVector::<Object>::empty(&raw const ref_params) {
            let mut ref_index: usize = 0;
            for i in 0..num_param_types {
                if ValType::is_ref(
                    (*vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_const_964e9(param_types, i as usize))
                        .op_arrow(),
                ) {
                    {
                        rt::temp!(t_10, __Cr_unique_ptr_3dab3<Ref, destroyer>);
                        rt::temp!(t_11, Val);
                        *t_10.p() = V8RefValueToWasm(
                            store,
                            *DirectHandleVector::<Object>::op_index(&raw mut ref_params, ref_index),
                        );
                        *t_11.p() = Val::new_unique_ptr_Ref_destroyer_ref(t_10.live());
                        let a_9 = t_11.live();
                        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut params, i as usize), a_9);
                    }
                    ref_index = ref_index.wrapping_add(1);
                }
            }
        }
        let mut trap = __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_157();
        let _trap = rt::guard(&raw mut trap);
        if (*CppGCManaged_Ptr::<Self>::op_arrow(&raw mut self_)).kind == Self::kCallbackWithEnv {
            __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
                &raw mut trap,
                &mut rt::scoped(rt::known(*(*CppGCManaged_Ptr::<Self>::op_arrow(&raw mut self_)).callback_with_env())(
                    (*CppGCManaged_Ptr::<Self>::op_arrow(&raw mut self_)).env,
                    &raw const params,
                    &raw mut results,
                ))
                .0,
            );
        } else {
            __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
                &raw mut trap,
                &mut rt::scoped(rt::known((*CppGCManaged_Ptr::<Self>::op_arrow(&raw mut self_)).callback)(
                    &raw const params,
                    &raw mut results,
                ))
                .0,
            );
        }
        if trap.to_bool() {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    RefImpl::<Trap, JSReceiver>::v8_object(impl_::<Trap, RefImpl<Trap, JSReceiver>>(trap.get()))
                        .internal_op_deref_const_6bcd5()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            let ex = Isolate::exception(isolate);
            Isolate::clear_exception(isolate);
            return ex.base.ptr();
        }
        let mut p = argv;
        for i in 0..num_result_types {
            match ValType::kind(
                (*vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_const_964e9(result_types, i as usize))
                    .op_arrow(),
            ) {
                val_kind::I32 => {
                    base_WriteUnalignedValue_usize_T_53_e5471::<i32>(
                        p,
                        Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, i as usize)),
                    );
                    p = p.wrapping_add(4);
                }
                val_kind::I64 => {
                    base_WriteUnalignedValue_usize_T_53_e5471::<isize>(
                        p,
                        Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, i as usize)),
                    );
                    p = p.wrapping_add(8);
                }
                val_kind::F32 => {
                    base_WriteUnalignedValue_usize_T_53_e5471::<f32>(
                        p,
                        Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, i as usize)),
                    );
                    p = p.wrapping_add(4);
                }
                val_kind::F64 => {
                    base_WriteUnalignedValue_usize_T_53_e5471::<f64>(
                        p,
                        Val::f64__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, i as usize)),
                    );
                    p = p.wrapping_add(8);
                }
                val_kind::EXTERNREF | val_kind::FUNCREF => {
                    let use_wasm_null = ValType::kind(
                        (*vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_const_964e9(result_types, i as usize))
                            .op_arrow(),
                    ) == val_kind::FUNCREF;
                    base_WriteUnalignedValue_usize_T_53_e5471::<usize>(
                        p,
                        WasmRefToWasmValue(
                            isolate,
                            Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, i as usize)),
                            use_wasm_null,
                        )
                        .base
                        .ptr(),
                    );
                    p = p.wrapping_add(size_of::<usize>());
                }
                _ => {}
            }
        }
        kNullAddress
    }
}

impl Global {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, RefImpl<Self, WasmGlobalObject>>(this);
        if !p_1.is_null() {
            RefImpl::<Self, WasmGlobalObject>::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        RefImpl::<Self, WasmGlobalObject>::wasm_copy_const_cbbf7(impl__256::<Self, RefImpl<Self, WasmGlobalObject>>(
            this,
        ))
    }

    pub unsafe fn make(
        store_abs: *mut Store,
        type_: *const GlobalType,
        val: *const Val,
    ) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        let store = impl_::<Store, StoreImpl>(store_abs);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let isolate = StoreImpl::i_isolate(store);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        CheckAndHandleInterrupts(isolate);
        let i_type = WasmValKindToV8(ValType::kind(GlobalType::content(type_)));
        let is_mutable = GlobalType::mutability(type_) == mutability::VAR;
        let offset: i32 = 0;
        let obj = WasmGlobalObject::New(
            isolate,
            DirectHandle::<WasmTrustedInstanceData>::new(),
            MaybeDirectHandle_Union_ByteArray_FixedArray::new(),
            i_type,
            offset,
            is_mutable,
            MaybeDirectHandle::<Map>::new(),
        )
        .ToHandleChecked();
        let mut global = RefImpl::<Self, WasmGlobalObject>::make(store, obj);
        let _global = rt::guard(&raw mut global);
        Self::set(global.op_arrow(), val);
        core::mem::forget(_global);
        global
    }

    pub unsafe fn type_(this: *const Self) -> __Cr_unique_ptr_3dab3<GlobalType, destroyer> {
        let v8_global =
            RefImpl::<Self, WasmGlobalObject>::v8_object(impl__256::<Self, RefImpl<Self, WasmGlobalObject>>(this));
        let kind = V8ValueTypeToWasm_ValueType(WasmGlobalObject::unsafe_type(
            v8_global.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        let mutability: Mutability =
            if WasmGlobalObject::is_mutable(v8_global.op_arrow().internal_op_arrow_const_e867b().op_arrow()) != 0 {
                mutability::VAR
            } else {
                mutability::CONST
            };
        GlobalType::make(&mut rt::scoped(ValType::make(kind)).0, mutability)
    }

    pub unsafe fn get(ret: *mut Val, this: *const Self) {
        let isolate =
            RefImpl::<Self, WasmGlobalObject>::isolate(impl__256::<Self, RefImpl<Self, WasmGlobalObject>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let v8_global =
            RefImpl::<Self, WasmGlobalObject>::v8_object(impl__256::<Self, RefImpl<Self, WasmGlobalObject>>(this));
        match WasmGlobalObject::unsafe_type(v8_global.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.kind()
        {
            kI32 => {
                *ret = Val::new_i32(WasmGlobalObject::GetI32(
                    v8_global.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ));
                return;
            }
            kI64 => {
                *ret = Val::new_isize(WasmGlobalObject::GetI64(
                    v8_global.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ));
                return;
            }
            kF32 => {
                *ret = Val::new_f32(WasmGlobalObject::GetF32(
                    v8_global.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ));
                return;
            }
            kF64 => {
                *ret = Val::new_f64(WasmGlobalObject::GetF64(
                    v8_global.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ));
                return;
            }
            kRef | kRefNull => {
                // TODO(14034): Handle types other than funcref and externref if needed.
                let store =
                    RefImpl::<Self, WasmGlobalObject>::store(impl__256::<Self, RefImpl<Self, WasmGlobalObject>>(this));
                let _scope = rt::scoped(HandleScope::new(StoreImpl::i_isolate(store)));
                *ret = {
                    Val::new_unique_ptr_Ref_destroyer_ref(
                        &mut rt::scoped(V8RefValueToWasm(
                            store,
                            WasmGlobalObject::GetRef(v8_global.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        ))
                        .0,
                    )
                };
                return;
            }
            kS128 => {
                // TODO(14034): Implement these.
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            kI8 | kI16 | kF16 | kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn set(this: *mut Self, val: *const Val) {
        let _isolate_scope =
            rt::scoped(Isolate_Scope::new(StoreImpl::isolate(RefImpl::<Self, WasmGlobalObject>::store(impl_::<
                Self,
                RefImpl<Self, WasmGlobalObject>,
            >(
                this
            )))));
        let v8_global =
            RefImpl::<Self, WasmGlobalObject>::v8_object(impl_::<Self, RefImpl<Self, WasmGlobalObject>>(this));
        match Val::kind(val) {
            val_kind::I32 => {
                WasmGlobalObject::SetI32(
                    v8_global.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    Val::i32__const(val),
                );
            }
            val_kind::I64 => {
                WasmGlobalObject::SetI64(
                    v8_global.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    Val::i64_(val),
                );
            }
            val_kind::F32 => {
                WasmGlobalObject::SetF32(
                    v8_global.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    Val::f32__const(val),
                );
            }
            val_kind::F64 => {
                WasmGlobalObject::SetF64(
                    v8_global.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    Val::f64__const(val),
                );
            }
            val_kind::EXTERNREF | val_kind::FUNCREF => {
                let isolate = StoreImpl::i_isolate(RefImpl::<Self, WasmGlobalObject>::store(impl_::<
                    Self,
                    RefImpl<Self, WasmGlobalObject>,
                >(this)));
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                let internal = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                    WasmRefToWasmValue(
                        isolate,
                        Val::ref_(val),
                        WasmGlobalObject::unsafe_type(v8_global.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            .base
                            .use_wasm_null(),
                    ),
                    isolate,
                );
                WasmGlobalObject::SetRef(v8_global.op_arrow().internal_op_arrow_const_e867b().op_arrow(), internal);
            }
            _ => {
                // TODO(wasm+): support new value types
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

impl Table {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, RefImpl<Self, WasmTableObject>>(this);
        if !p_1.is_null() {
            RefImpl::<Self, WasmTableObject>::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        RefImpl::<Self, WasmTableObject>::wasm_copy_const_cbbf7(impl__256::<Self, RefImpl<Self, WasmTableObject>>(this))
    }

    pub unsafe fn make(
        store_abs: *mut Store,
        type_: *const TableType,
        ref_: *const Ref,
    ) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        let store = impl_::<Store, StoreImpl>(store_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _scope = rt::scoped(HandleScope::new(isolate));
        CheckAndHandleInterrupts(isolate);
        // Get "element".
        let i_type: ValueType;
        let canonical_type: CanonicalValueType;
        match ValType::kind(TableType::element(type_)) {
            val_kind::FUNCREF => {
                i_type = kWasmFuncRef.base.to_ValueType();
                canonical_type = kWasmFuncRef.base.to_CanonicalValueType();
            }
            val_kind::EXTERNREF => {
                // See Engine::make().
                i_type = kWasmExternRef.base.to_ValueType();
                canonical_type = kWasmExternRef.base.to_CanonicalValueType();
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        let limits = TableType::limits(type_);
        let minimum = (*limits).min;
        if minimum > max_table_init_entries() {
            return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let maximum = (*limits).max;
        let mut has_maximum = false;
        if maximum != Limits::new(0, u32::MAX).max {
            has_maximum = true;
            if maximum < minimum {
                return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            if maximum > max_table_init_entries() {
                return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
        }
        let initial_value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            WasmRefToWasmValue(isolate, ref_, i_type.base.use_wasm_null()),
            isolate,
        );
        let table_obj = WasmTableObject::New(
            isolate,
            DirectHandle::<WasmTrustedInstanceData>::new(),
            i_type,
            canonical_type,
            minimum,
            has_maximum,
            maximum as usize,
            initial_value,
            address_type::kI32,
            std::ptr::null_mut::<DirectHandle<WasmDispatchTable>>(),
            MaybeDirectHandle::<Map>::new(),
        );
        RefImpl::<Self, WasmTableObject>::make(store, table_obj)
    }

    pub unsafe fn type_(this: *const Self) -> __Cr_unique_ptr_3dab3<TableType, destroyer> {
        let table =
            RefImpl::<Self, WasmTableObject>::v8_object(impl__256::<Self, RefImpl<Self, WasmTableObject>>(this));
        let min = WasmTableObject::current_length(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32;
        // Note: The C-API is not updated for memory64 yet; limits use uint32_t. Thus
        // truncate the actual declared maximum to kMaxUint32.
        let max = (kMaxUInt32 as usize).min(__Cr_optional_15d95::<usize>::value_or_u32_ref(
            &mut WasmTableObject::maximum_length_u64(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            kMaxUInt32_.p(),
        )) as u32;
        let kind: ValKind =
            match WasmTableObject::unsafe_type(table.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .base
                .raw_bit_field()
            {
                5189 => val_kind::FUNCREF,
                6149 => val_kind::EXTERNREF,
                _ => rt::fatal!(V8_Fatal, c"unreachable code"),
            };
        TableType::make(&mut rt::scoped(ValType::make(kind)).0, Limits::new(min, max))
    }

    pub unsafe fn get(this: *const Self, index: u32) -> __Cr_unique_ptr_3dab3<Ref, destroyer> {
        let isolate =
            RefImpl::<Self, WasmTableObject>::isolate(impl__256::<Self, RefImpl<Self, WasmTableObject>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let table =
            RefImpl::<Self, WasmTableObject>::v8_object(impl__256::<Self, RefImpl<Self, WasmTableObject>>(this));
        if index >= WasmTableObject::current_length(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32
        {
            return __Cr_unique_ptr_3dab3::<Ref, destroyer>::new_157();
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let result = WasmTableObject::Get(isolate, table, index);
        V8RefValueToWasm(
            RefImpl::<Self, WasmTableObject>::store(impl__256::<Self, RefImpl<Self, WasmTableObject>>(this)),
            result,
        )
    }

    pub unsafe fn set(this: *mut Self, index: u32, ref_: *const Ref) -> bool {
        let isolate = RefImpl::<Self, WasmTableObject>::isolate(impl_::<Self, RefImpl<Self, WasmTableObject>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let table = RefImpl::<Self, WasmTableObject>::v8_object(impl_::<Self, RefImpl<Self, WasmTableObject>>(this));
        if index >= WasmTableObject::current_length(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32
        {
            return false;
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let obj_as_wasm = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            WasmRefToWasmValue(
                isolate,
                ref_,
                WasmTableObject::unsafe_type(table.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .use_wasm_null(),
            ),
            isolate,
        );
        let dispatch_table = DirectHandle::<WasmDispatchTable>::internal_new_T_Isolate_ptr_439a9(
            WasmTableObject::trusted_dispatch_table(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        WasmTableObject::Set(isolate, table, dispatch_table, index, obj_as_wasm);
        true
    }

    pub unsafe fn size(this: *const Self) -> u32 {
        let isolate =
            RefImpl::<Self, WasmTableObject>::isolate(impl__256::<Self, RefImpl<Self, WasmTableObject>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        WasmTableObject::current_length(
            RefImpl::<Self, WasmTableObject>::v8_object(impl__256::<Self, RefImpl<Self, WasmTableObject>>(this))
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ) as u32
    }

    pub unsafe fn grow(this: *mut Self, delta: u32, ref_: *const Ref) -> bool {
        let isolate = RefImpl::<Self, WasmTableObject>::isolate(impl_::<Self, RefImpl<Self, WasmTableObject>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let table = RefImpl::<Self, WasmTableObject>::v8_object(impl_::<Self, RefImpl<Self, WasmTableObject>>(this));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let obj_as_wasm = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            WasmRefToWasmValue(
                isolate,
                ref_,
                WasmTableObject::unsafe_type(table.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .use_wasm_null(),
            ),
            isolate,
        );
        let dispatch_table = DirectHandle::<WasmDispatchTable>::internal_new_T_Isolate_ptr_439a9(
            WasmTableObject::trusted_dispatch_table(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        let result = WasmTableObject::Grow(isolate, table, dispatch_table, delta, obj_as_wasm);
        result >= 0
    }
}

impl Memory {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, RefImpl<Self, WasmMemoryObject>>(this);
        if !p_1.is_null() {
            RefImpl::<Self, WasmMemoryObject>::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        RefImpl::<Self, WasmMemoryObject>::wasm_copy_const_cbbf7(impl__256::<Self, RefImpl<Self, WasmMemoryObject>>(
            this,
        ))
    }

    pub unsafe fn make(store_abs: *mut Store, type_: *const MemoryType) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        let store = impl_::<Store, StoreImpl>(store_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _scope = rt::scoped(HandleScope::new(isolate));
        CheckAndHandleInterrupts(isolate);
        let limits = MemoryType::limits(type_);
        let minimum = (*limits).min;
        // The max_mem_pages limit is only spec'ed for JS embeddings, so we'll
        // directly use the maximum pages limit here.
        if minimum as usize > kSpecMaxMemory32Pages {
            return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let maximum = (*limits).max;
        if maximum != Limits::new(0, u32::MAX).max {
            if maximum < minimum {
                return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            if maximum as usize > kSpecMaxMemory32Pages {
                return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
        }
        // TODO(wasm+): Support shared memory and memory64.
        let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false);
        let address_type = address_type::kI32;
        let mut memory_obj = DirectHandle::<WasmMemoryObject>::new();
        if !WasmMemoryObject::New(
            isolate,
            minimum as i32,
            maximum as i32,
            shared,
            address_type,
            MaybeDirectHandle::<Map>::new(),
        )
        .internal_ToHandle_T_const_282_87837(&raw mut memory_obj)
        {
            return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_157();
        }
        RefImpl::<Self, WasmMemoryObject>::make(store, memory_obj)
    }

    pub unsafe fn type_(this: *const Self) -> __Cr_unique_ptr_3dab3<MemoryType, destroyer> {
        let isolate =
            RefImpl::<Self, WasmMemoryObject>::isolate(impl__256::<Self, RefImpl<Self, WasmMemoryObject>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let memory =
            RefImpl::<Self, WasmMemoryObject>::v8_object(impl__256::<Self, RefImpl<Self, WasmMemoryObject>>(this));
        let min = (BackingStore::byte_length(
            CppGCManaged_Ptr::<BackingStore>::op_arrow(
                &mut rt::scoped(WasmMemoryObject::backing_store(
                    memory.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            ),
            memory_order_relaxed,
        ) / kWasmPageSize) as u32;
        let max: u32 =
            if WasmMemoryObject::has_maximum_pages(memory.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                WasmMemoryObject::maximum_pages(memory.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32
            } else {
                0xFFFFFFFF
            };
        MemoryType::make(Limits::new(min, max))
    }

    pub unsafe fn data(this: *const Self) -> *mut i8 {
        let isolate =
            RefImpl::<Self, WasmMemoryObject>::isolate(impl__256::<Self, RefImpl<Self, WasmMemoryObject>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        BackingStore::buffer_start(CppGCManaged_Ptr::<BackingStore>::op_arrow(
            &mut rt::scoped(WasmMemoryObject::backing_store(
                RefImpl::<Self, WasmMemoryObject>::v8_object(impl__256::<Self, RefImpl<Self, WasmMemoryObject>>(this))
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
            ))
            .0,
        )) as *mut i8
    }

    pub unsafe fn data_size(this: *const Self) -> usize {
        let isolate =
            RefImpl::<Self, WasmMemoryObject>::isolate(impl__256::<Self, RefImpl<Self, WasmMemoryObject>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        BackingStore::byte_length(
            CppGCManaged_Ptr::<BackingStore>::op_arrow(
                &mut rt::scoped(WasmMemoryObject::backing_store(
                    RefImpl::<Self, WasmMemoryObject>::v8_object(impl__256::<Self, RefImpl<Self, WasmMemoryObject>>(
                        this,
                    ))
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                ))
                .0,
            ),
            memory_order_relaxed,
        )
    }

    pub unsafe fn size(this: *const Self) -> u32 {
        let isolate =
            RefImpl::<Self, WasmMemoryObject>::isolate(impl__256::<Self, RefImpl<Self, WasmMemoryObject>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        (BackingStore::byte_length(
            CppGCManaged_Ptr::<BackingStore>::op_arrow(
                &mut rt::scoped(WasmMemoryObject::backing_store(
                    RefImpl::<Self, WasmMemoryObject>::v8_object(impl__256::<Self, RefImpl<Self, WasmMemoryObject>>(
                        this,
                    ))
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                ))
                .0,
            ),
            memory_order_relaxed,
        ) / kWasmPageSize) as u32
    }

    pub unsafe fn grow(this: *mut Self, delta: u32) -> bool {
        let isolate = RefImpl::<Self, WasmMemoryObject>::isolate(impl_::<Self, RefImpl<Self, WasmMemoryObject>>(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let memory = RefImpl::<Self, WasmMemoryObject>::v8_object(impl_::<Self, RefImpl<Self, WasmMemoryObject>>(this));
        let old = WasmMemoryObject::Grow(isolate, memory, delta, grow_mode::kGrowBy);
        old != -1
    }
}

impl Instance {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl_::<Self, RefImpl<Self, WasmInstanceObject>>(this);
        if !p_1.is_null() {
            RefImpl::<Self, WasmInstanceObject>::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        RefImpl::<Self, WasmInstanceObject>::wasm_copy_const_cbbf7(
            impl__256::<Self, RefImpl<Self, WasmInstanceObject>>(this),
        )
    }

    pub unsafe fn make(
        store_abs: *mut Store,
        module_abs: *const Module,
        imports: *const vec<*mut Extern>,
        trap: *mut __Cr_unique_ptr_3dab3<Trap, destroyer>,
    ) -> __Cr_unique_ptr_3dab3<Self, destroyer> {
        let store = impl_::<Store, StoreImpl>(store_abs);
        let module = impl__256::<Module, RefImpl<Module, WasmModuleObject>>(module_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        CheckAndHandleInterrupts(isolate);
        if !trap.is_null() {
            __Cr_unique_ptr_3dab3::<Trap, destroyer>::__Cr_op_assign_mutrtcvoid_d2b5d(
                trap,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        rt::local!(import_types, vec_unique_ptr_ImportType_destroyer);
        Module::imports(import_types, module_abs);
        let _import_types = rt::guard(import_types);
        let imports_obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut i: usize = 0;
        while i < vec_unique_ptr_ImportType_destroyer::size(import_types) {
            {
                let type_ = (*vec_unique_ptr_ImportType_destroyer::wasm_op_index_usize_9cb95(import_types, i)).get();
                let module_str = VecToString(isolate, ImportType::module(type_));
                let name_str = VecToString(isolate, ImportType::name(type_));
                rt::local!(module_it, LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                    module_it,
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<JSObject>(imports_obj),
                    DirectHandle::<Name>::new_T_669::<String_>(module_str),
                    LookupIterator::OWN_SKIP_INTERCEPTOR,
                );
                let module_obj: DirectHandle<JSObject>;
                if Maybe::<bool>::v8_ToChecked_const_dd023(&JSReceiver::HasProperty(module_it)) {
                    module_obj =
                        DirectHandle::<JSObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                            Object,
                            JSObject,
                        >(
                            Object::GetProperty(module_it, false).ToHandleChecked(),
                            SourceLocation::CurrentIfDebug(),
                        ));
                } else {
                    module_obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
                        Isolate::factory(isolate),
                        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
                        allocation_type::kYoung,
                        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                    ));
                    ignore_MaybeHandle_Object(Object::SetProperty_Isolate_ptr(
                        isolate,
                        DirectHandle::<JSAny>::new_T_669::<JSObject>(imports_obj),
                        DirectHandle::<Name>::new_T_669::<String_>(module_str),
                        DirectHandle::<Object>::new_T_669::<JSObject>(module_obj),
                        store_origin::kMaybeKeyed,
                        v8_Nothing_135_f3b17(),
                    ));
                }
                ignore_MaybeHandle_Object(Object::SetProperty_Isolate_ptr(
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<JSObject>(module_obj),
                    DirectHandle::<Name>::new_T_669::<String_>(name_str),
                    DirectHandle::<Object>::new_T_669::<JSReceiver>(RefImpl::<Extern, JSReceiver>::v8_object(impl_::<
                        Extern,
                        RefImpl<Extern, JSReceiver>,
                    >(
                        *vec::<*mut Extern>::wasm_op_index_usize_const_57e7d(imports, i),
                    ))),
                    store_origin::kMaybeKeyed,
                    v8_Nothing_135_f3b17(),
                ));
            }
            i += 1;
        }
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, isolate, c"instantiation".as_ptr());
        let _thrower = rt::guard(thrower);
        let instance_obj = WasmEngine::SyncInstantiate(
            GetWasmEngine(),
            isolate,
            thrower,
            RefImpl::<Module, WasmModuleObject>::v8_object(module),
            MaybeDirectHandle::<JSReceiver>::new_T_259::<JSObject>(imports_obj),
            MaybeDirectHandle::<Map>::new(),
        );
        if !trap.is_null() {
            if ErrorThrower::error(thrower) {
                __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
                    trap,
                    &mut rt::scoped(RefImpl::<Trap, JSReceiver>::make_DirectHandle_JSReceiver(
                        store,
                        GetProperException(
                            isolate,
                            DirectHandle::<Object>::new_T_669::<JSObject>(ErrorThrower::Reify(thrower)),
                        ),
                    ))
                    .0,
                );
                return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_157();
            } else if Isolate::has_exception(isolate) {
                let maybe_exception =
                    DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
                __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
                    trap,
                    &mut rt::scoped(RefImpl::<Trap, JSReceiver>::make_DirectHandle_JSReceiver(
                        store,
                        GetProperException(isolate, maybe_exception),
                    ))
                    .0,
                );
                Isolate::clear_exception(isolate);
                return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_157();
            }
        } else if instance_obj.is_null() {
            // If no {trap} output is specified, silently swallow all errors.
            ErrorThrower::Reset(thrower);
            Isolate::clear_exception(isolate);
            return __Cr_unique_ptr_3dab3::<Self, destroyer>::new_157();
        }
        RefImpl::<Self, WasmInstanceObject>::make(store, instance_obj.ToHandleChecked())
    }
}

pub unsafe fn GetInstance(
    store: *mut StoreImpl,
    instance: DirectHandle<WasmInstanceObject>,
) -> __Cr_unique_ptr_3dab3<Instance, destroyer> {
    RefImpl::<Instance, WasmInstanceObject>::make(store, instance)
}

impl Instance {
    pub unsafe fn exports(ret: *mut vec_unique_ptr_Extern_destroyer, this: *const Self) {
        let instance = impl__256::<Self, RefImpl<Self, WasmInstanceObject>>(this);
        let store = RefImpl::<Self, WasmInstanceObject>::store(instance);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        CheckAndHandleInterrupts(isolate);
        let instance_obj = RefImpl::<Self, WasmInstanceObject>::v8_object(instance);
        let module_obj = DirectHandle::<WasmModuleObject>::internal_new_T_Isolate_ptr_439a9(
            WasmInstanceObject::module_object(instance_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let exports_obj = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSObject>(
                WasmInstanceObject::exports_object(instance_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        rt::local!(export_types, vec_unique_ptr_ExportType_destroyer);
        ExportsImpl(export_types, module_obj);
        let _export_types = rt::guard(export_types);
        let mut exports = rt::room!(vec_unique_ptr_Extern_destroyer);
        vec_unique_ptr_Extern_destroyer::wasm_make_uninitialized_usize_07c61(
            &raw mut exports,
            vec_unique_ptr_ExportType_destroyer::size(export_types),
        );
        let _exports = rt::guard(&raw mut exports);
        if !vec_unique_ptr_Extern_destroyer::to_bool(&raw const exports) {
            vec_unique_ptr_Extern_destroyer::invalid(ret);
            return;
        }
        let mut i: usize = 0;
        while i < vec_unique_ptr_ExportType_destroyer::size(export_types) {
            let name = ExportType::name(
                (*vec_unique_ptr_ExportType_destroyer::wasm_op_index_usize_9cb95(export_types, i)).op_arrow(),
            );
            let name_str = VecToString(isolate, name);
            let obj = DirectHandle::<Object>::internal_new_T_674_f08ef(
                Object::GetProperty_Isolate_ptr(
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<JSObject>(exports_obj),
                    DirectHandle::<Name>::new_T_669::<String_>(name_str),
                )
                .ToHandleChecked(),
            );
            let type_ = ExportType::type_(
                (*vec_unique_ptr_ExportType_destroyer::wasm_op_index_usize_9cb95(export_types, i)).op_arrow(),
            );
            match ExternType::kind(type_) {
                extern_kind::FUNC => {
                    rt::temp!(t_2, __Cr_unique_ptr_3dab3<Func, destroyer>);
                    *t_2.p() = RefImpl::<Func, JSFunction>::make(
                        store,
                        DirectHandle::<JSFunction>::new_T_669::<WasmExternalFunction>(
                            internal_Cast_T_SourceLocation_520_cef79::<Object, WasmExternalFunction>(
                                obj,
                                SourceLocation::CurrentIfDebug(),
                            ),
                        ),
                    );
                    let a_1 = t_2.live();
                    __Cr_unique_ptr_3dab3::<Extern, destroyer>::__Cr_op_assign_T_213_bdc4b::<Func>(
                        vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_9cb95(&raw mut exports, i),
                        a_1,
                    );
                }
                extern_kind::GLOBAL => {
                    rt::temp!(t_4, __Cr_unique_ptr_3dab3<Global, destroyer>);
                    *t_4.p() = RefImpl::<Global, WasmGlobalObject>::make(
                        store,
                        internal_Cast_T_SourceLocation_520_cef79::<Object, WasmGlobalObject>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                    let a_3 = t_4.live();
                    __Cr_unique_ptr_3dab3::<Extern, destroyer>::__Cr_op_assign_T_213_bdc4b::<Global>(
                        vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_9cb95(&raw mut exports, i),
                        a_3,
                    );
                }
                extern_kind::TABLE => {
                    rt::temp!(t_6, __Cr_unique_ptr_3dab3<Table, destroyer>);
                    *t_6.p() = RefImpl::<Table, WasmTableObject>::make(
                        store,
                        internal_Cast_T_SourceLocation_520_cef79::<Object, WasmTableObject>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                    let a_5 = t_6.live();
                    __Cr_unique_ptr_3dab3::<Extern, destroyer>::__Cr_op_assign_T_213_bdc4b::<Table>(
                        vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_9cb95(&raw mut exports, i),
                        a_5,
                    );
                }
                extern_kind::MEMORY => {
                    rt::temp!(t_8, __Cr_unique_ptr_3dab3<Memory, destroyer>);
                    *t_8.p() = RefImpl::<Memory, WasmMemoryObject>::make(
                        store,
                        internal_Cast_T_SourceLocation_520_cef79::<Object, WasmMemoryObject>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                    let a_7 = t_8.live();
                    __Cr_unique_ptr_3dab3::<Extern, destroyer>::__Cr_op_assign_T_213_bdc4b::<Memory>(
                        vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_9cb95(&raw mut exports, i),
                        a_7,
                    );
                }
                _ => {}
            }
            i += 1;
        }
        *ret = vec_unique_ptr_Extern_destroyer::new(&raw mut exports);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct borrowed_vec_i8 {
    pub it: vec<i8>,
}

impl rt::Destroy for borrowed_vec_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut borrowed_vec_i8) { borrowed_vec_i8::dtor(this) }
}

impl borrowed_vec_i8 {
    #[inline]
    pub unsafe fn new(v: *mut vec<i8>) -> Self { Self { it: vec::<i8>::new(v) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vec::<i8>::release(&raw mut (*this).it);
        vec::<i8>::wasm_dtor_2bfef(&raw mut (*this).it);
    }
}

// Byte vectors

#[inline]
pub unsafe fn adopt_byte_vec(ret: *mut vec<i8>, v: *mut wasm_byte_vec_t) {
    // Byte vectors

    vec::<i8>::adopt(ret, (*v).size, reveal_byte_vec((*v).data));
}

#[inline]
pub unsafe fn borrow_byte_vec(ret: *mut borrowed_vec_i8, v: *const wasm_byte_vec_t) {
    // Byte vectors

    *ret = {
        rt::temp!(t_1, vec<i8>);
        vec::<i8>::adopt(t_1.p(), (*v).size, reveal_byte_vec((*v).data));
        borrowed_vec_i8::new(t_1.live())
    };
}

#[inline]
pub unsafe fn hide_byte_vec_Name_ref(v: *const vec<i8>) -> *const wasm_byte_vec_t {
    // Byte vectors

    v as *const wasm_byte_vec_t
}

#[inline]
pub unsafe fn hide_byte_vec(v: *mut i8) -> *mut i8 {
    // Byte vectors

    v
}

#[inline]
pub unsafe fn release_byte_vec(v: *mut vec<i8>) -> wasm_byte_vec_t {
    // Byte vectors

    let v2 = wasm_byte_vec_t { size: vec::<i8>::size(v), data: hide_byte_vec(vec::<i8>::release(v)) };
    v2
}

#[inline]
pub unsafe fn reveal_byte_vec(v: *mut i8) -> *mut i8 {
    // Byte vectors

    v
}

pub unsafe fn wasm_byte_vec_copy(out: *mut wasm_byte_vec_t, v: *const wasm_byte_vec_t) {
    // Byte vectors

    wasm_byte_vec_new(out, (*v).size, (*v).data);
}

pub unsafe fn wasm_byte_vec_delete(v: *mut wasm_byte_vec_t) {
    // Byte vectors

    {
        rt::temp!(t_1, vec<i8>);
        adopt_byte_vec(t_1.p(), v);
        t_1.live();
    }
}

pub unsafe fn wasm_byte_vec_new(out: *mut wasm_byte_vec_t, size: usize, data: *const i8) {
    // Byte vectors

    let mut v2 = rt::room!(vec<i8>);
    vec::<i8>::wasm_make_uninitialized_usize_5e58d(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    if vec::<i8>::size(&raw const v2) != 0 {
        rt::memcpy(vec::<i8>::get(&raw mut v2) as *mut rt::c_void, data as *const rt::c_void, size * size_of::<i8>());
    }
    *out = release_byte_vec(&raw mut v2);
}

pub unsafe fn wasm_byte_vec_new_empty(out: *mut wasm_byte_vec_t) {
    // Byte vectors

    wasm_byte_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_byte_vec_new_uninitialized(out: *mut wasm_byte_vec_t, size: usize) {
    // Byte vectors

    {
        rt::temp!(t_1, vec<i8>);
        vec::<i8>::wasm_make_uninitialized_usize_5e58d(t_1.p(), size);
        *out = release_byte_vec(t_1.live());
    }
}

//
// Runtime Environment

// Configuration

#[inline]
pub unsafe fn adopt_config(x: *mut wasm_config_t) -> __Cr_unique_ptr_3dab3<Config, destroyer> {
    //
    // Runtime Environment

    // Configuration

    __Cr_unique_ptr_3dab3::<Config, destroyer>::__Cr_new_T_192_d4ff1::<wasm_config_t>(
        &mut rt::scoped(make_own::<wasm_config_t>(x)).0,
    )
}

#[inline]
pub unsafe fn hide_config(x: *mut Config) -> *mut wasm_config_t {
    //
    // Runtime Environment

    // Configuration

    x as *mut wasm_config_t
}

#[inline]
pub unsafe fn release_config(x: *mut __Cr_unique_ptr_3dab3<Config, destroyer>) -> *mut wasm_config_t {
    //
    // Runtime Environment

    // Configuration

    hide_config(__Cr_unique_ptr_3dab3::<Config, destroyer>::release(x))
}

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

pub unsafe fn wasm_config_new() -> *mut wasm_config_t { release_config(&mut rt::scoped(Config::make()).0) }

// Engine

#[inline]
pub unsafe fn hide_engine(x: *mut Engine) -> *mut wasm_engine_t {
    // Engine

    x as *mut wasm_engine_t
}

#[inline]
pub unsafe fn release_engine(x: *mut __Cr_unique_ptr_3dab3<Engine, destroyer>) -> *mut wasm_engine_t {
    // Engine

    hide_engine(__Cr_unique_ptr_3dab3::<Engine, destroyer>::release(x))
}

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

pub unsafe fn wasm_engine_new() -> *mut wasm_engine_t {
    release_engine(&mut rt::scoped(Engine::make(&mut rt::scoped(Config::make()).0)).0)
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
pub unsafe fn release_store(x: *mut __Cr_unique_ptr_3dab3<Store, destroyer>) -> *mut wasm_store_t {
    // Stores

    hide_store(__Cr_unique_ptr_3dab3::<Store, destroyer>::release(x))
}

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

pub unsafe fn wasm_store_new(engine: *mut wasm_engine_t) -> *mut wasm_store_t {
    release_store(&mut rt::scoped(Store::make(engine as *mut Engine)).0)
}

#[inline]
pub unsafe fn hide_mutability(mutability: Mutability) -> u8 { mutability }

#[inline]
pub unsafe fn reveal_mutability(mutability: u8) -> Mutability { mutability }

#[inline]
pub unsafe fn hide_limits(limits: *const Limits) -> *const wasm_limits_t { limits as *const wasm_limits_t }

#[inline]
pub unsafe fn reveal_limits(limits: wasm_limits_t) -> Limits { Limits::new(limits.min, limits.max) }

#[inline]
pub unsafe fn hide_valkind(kind: ValKind) -> u8 { kind }

#[inline]
pub unsafe fn reveal_valkind(kind: u8) -> ValKind { kind }

#[inline]
pub unsafe fn hide_externkind(kind: ExternKind) -> u8 { kind }

// Value Types

#[inline]
pub unsafe fn adopt_valtype(x: *mut wasm_valtype_t) -> __Cr_unique_ptr_3dab3<ValType, destroyer> {
    // Value Types

    __Cr_unique_ptr_3dab3::<ValType, destroyer>::__Cr_new_T_192_d4ff1::<wasm_valtype_t>(
        &mut rt::scoped(make_own::<wasm_valtype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_valtype_vec(ret: *mut vec_unique_ptr_ValType_destroyer, v: *mut wasm_valtype_vec_t) {
    // Value Types

    vec_unique_ptr_ValType_destroyer::adopt(ret, (*v).size, reveal_valtype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_valtype_ValType_ptr_86e9f(x: *const ValType) -> *const wasm_valtype_t {
    // Value Types

    x as *const wasm_valtype_t
}

#[inline]
pub unsafe fn hide_valtype_ValType_ptr_a7b71(x: *mut ValType) -> *mut wasm_valtype_t {
    // Value Types

    x as *mut wasm_valtype_t
}

#[inline]
pub unsafe fn hide_valtype_vec_vec_unique_ptr_ValType_destroyer_ref(
    v: *const vec_unique_ptr_ValType_destroyer,
) -> *const wasm_valtype_vec_t {
    // Value Types

    v as *const wasm_valtype_vec_t
}

#[inline]
pub unsafe fn hide_valtype_vec(v: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>) -> *mut *mut wasm_valtype_t {
    // Value Types

    v as *mut *mut wasm_valtype_t
}

#[inline]
pub unsafe fn release_valtype(x: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>) -> *mut wasm_valtype_t {
    // Value Types

    hide_valtype_ValType_ptr_a7b71(__Cr_unique_ptr_3dab3::<ValType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_valtype_vec(v: *mut vec_unique_ptr_ValType_destroyer) -> wasm_valtype_vec_t {
    // Value Types

    let v2 = wasm_valtype_vec_t {
        size: vec_unique_ptr_ValType_destroyer::size(v),
        data: hide_valtype_vec(vec_unique_ptr_ValType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_valtype_vec(v: *mut *mut wasm_valtype_t) -> *mut __Cr_unique_ptr_3dab3<ValType, destroyer> {
    // Value Types

    v as *mut __Cr_unique_ptr_3dab3<ValType, destroyer>
}

pub unsafe fn wasm_valtype_copy(t: *const wasm_valtype_t) -> *mut wasm_valtype_t {
    // Value Types

    release_valtype(&mut rt::scoped(ValType::copy(t as *const ValType)).0)
}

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

pub unsafe fn wasm_valtype_vec_copy(out: *mut wasm_valtype_vec_t, v: *const wasm_valtype_vec_t) {
    // Value Types

    let mut v2 = rt::room!(vec_unique_ptr_ValType_destroyer);
    vec_unique_ptr_ValType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ValType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            *t_2.p() = adopt_valtype(wasm_valtype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::op_assign_unique_ptr_ValType_destroyer_ref(
                vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_valtype_vec(&raw mut v2);
}

pub unsafe fn wasm_valtype_vec_delete(v: *mut wasm_valtype_vec_t) {
    // Value Types

    {
        rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
        adopt_valtype_vec(t_1.p(), v);
        t_1.live();
    }
}

pub unsafe fn wasm_valtype_vec_new(out: *mut wasm_valtype_vec_t, size: usize, data: *const *mut wasm_valtype_t) {
    // Value Types

    let mut v2 = rt::room!(vec_unique_ptr_ValType_destroyer);
    vec_unique_ptr_ValType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ValType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            *t_2.p() = adopt_valtype(*data.add(i));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::op_assign_unique_ptr_ValType_destroyer_ref(
                vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_valtype_vec(&raw mut v2);
}

pub unsafe fn wasm_valtype_vec_new_empty(out: *mut wasm_valtype_vec_t) {
    // Value Types

    wasm_valtype_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_valtype_vec_new_uninitialized(out: *mut wasm_valtype_vec_t, size: usize) {
    // Value Types

    {
        rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
        vec_unique_ptr_ValType_destroyer::wasm_make_uninitialized_usize_07c61(t_1.p(), size);
        *out = release_valtype_vec(t_1.live());
    }
}

// Value Types
const _: () =
    assert!(size_of::<wasm_valtype_vec_t>() == size_of::<vec_unique_ptr_ValType_destroyer>(), "C/C++ incompatibility");

pub unsafe fn wasm_valtype_new(k: u8) -> *mut wasm_valtype_t {
    release_valtype(&mut rt::scoped(ValType::make(reveal_valkind(k))).0)
}

pub unsafe fn wasm_valtype_kind(t: *const wasm_valtype_t) -> u8 { hide_valkind(ValType::kind(t as *const ValType)) }

// Function Types

#[inline]
pub unsafe fn adopt_functype(x: *mut wasm_functype_t) -> __Cr_unique_ptr_3dab3<FuncType, destroyer> {
    // Function Types

    __Cr_unique_ptr_3dab3::<FuncType, destroyer>::__Cr_new_T_192_d4ff1::<wasm_functype_t>(
        &mut rt::scoped(make_own::<wasm_functype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_functype_vec(ret: *mut vec_unique_ptr_FuncType_destroyer, v: *mut wasm_functype_vec_t) {
    // Function Types

    vec_unique_ptr_FuncType_destroyer::adopt(ret, (*v).size, reveal_functype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_functype_FuncType_ptr_e9b6d(x: *const FuncType) -> *const wasm_functype_t {
    // Function Types

    x as *const wasm_functype_t
}

#[inline]
pub unsafe fn hide_functype_FuncType_ptr_288fd(x: *mut FuncType) -> *mut wasm_functype_t {
    // Function Types

    x as *mut wasm_functype_t
}

#[inline]
pub unsafe fn hide_functype_vec(v: *mut __Cr_unique_ptr_3dab3<FuncType, destroyer>) -> *mut *mut wasm_functype_t {
    // Function Types

    v as *mut *mut wasm_functype_t
}

#[inline]
pub unsafe fn release_functype(x: *mut __Cr_unique_ptr_3dab3<FuncType, destroyer>) -> *mut wasm_functype_t {
    // Function Types

    hide_functype_FuncType_ptr_288fd(__Cr_unique_ptr_3dab3::<FuncType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_functype_vec(v: *mut vec_unique_ptr_FuncType_destroyer) -> wasm_functype_vec_t {
    // Function Types

    let v2 = wasm_functype_vec_t {
        size: vec_unique_ptr_FuncType_destroyer::size(v),
        data: hide_functype_vec(vec_unique_ptr_FuncType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_functype_vec(v: *mut *mut wasm_functype_t) -> *mut __Cr_unique_ptr_3dab3<FuncType, destroyer> {
    // Function Types

    v as *mut __Cr_unique_ptr_3dab3<FuncType, destroyer>
}

pub unsafe fn wasm_functype_copy(t: *const wasm_functype_t) -> *mut wasm_functype_t {
    // Function Types

    release_functype(&mut rt::scoped(FuncType::copy(t as *const FuncType)).0)
}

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

pub unsafe fn wasm_functype_vec_copy(out: *mut wasm_functype_vec_t, v: *const wasm_functype_vec_t) {
    // Function Types

    let mut v2 = rt::room!(vec_unique_ptr_FuncType_destroyer);
    vec_unique_ptr_FuncType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_FuncType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<FuncType, destroyer>);
            *t_2.p() = adopt_functype(wasm_functype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<FuncType, destroyer>::op_assign_unique_ptr_FuncType_destroyer_ref(
                vec_unique_ptr_FuncType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_functype_vec(&raw mut v2);
}

pub unsafe fn wasm_functype_vec_delete(v: *mut wasm_functype_vec_t) {
    // Function Types

    {
        rt::temp!(t_1, vec_unique_ptr_FuncType_destroyer);
        adopt_functype_vec(t_1.p(), v);
        t_1.live();
    }
}

pub unsafe fn wasm_functype_vec_new(out: *mut wasm_functype_vec_t, size: usize, data: *const *mut wasm_functype_t) {
    // Function Types

    let mut v2 = rt::room!(vec_unique_ptr_FuncType_destroyer);
    vec_unique_ptr_FuncType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_FuncType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<FuncType, destroyer>);
            *t_2.p() = adopt_functype(*data.add(i));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<FuncType, destroyer>::op_assign_unique_ptr_FuncType_destroyer_ref(
                vec_unique_ptr_FuncType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_functype_vec(&raw mut v2);
}

pub unsafe fn wasm_functype_vec_new_empty(out: *mut wasm_functype_vec_t) {
    // Function Types

    wasm_functype_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_functype_vec_new_uninitialized(out: *mut wasm_functype_vec_t, size: usize) {
    // Function Types

    {
        rt::temp!(t_1, vec_unique_ptr_FuncType_destroyer);
        vec_unique_ptr_FuncType_destroyer::wasm_make_uninitialized_usize_07c61(t_1.p(), size);
        *out = release_functype_vec(t_1.live());
    }
}

// Function Types
const _: () = assert!(
    size_of::<wasm_functype_vec_t>() == size_of::<vec_unique_ptr_FuncType_destroyer>(),
    "C/C++ incompatibility"
);

pub unsafe fn wasm_functype_new(
    params: *mut wasm_valtype_vec_t,
    results: *mut wasm_valtype_vec_t,
) -> *mut wasm_functype_t {
    rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
    rt::temp!(t_2, vec_unique_ptr_ValType_destroyer);
    rt::temp!(t_3, __Cr_unique_ptr_3dab3<FuncType, destroyer>);
    adopt_valtype_vec(t_1.p(), params);
    *t_3.p() = FuncType::make(t_1.live(), {
        adopt_valtype_vec(t_2.p(), results);
        t_2.live()
    });
    release_functype(t_3.live())
}

pub unsafe fn wasm_functype_params(ft: *const wasm_functype_t) -> *const wasm_valtype_vec_t {
    hide_valtype_vec_vec_unique_ptr_ValType_destroyer_ref(FuncType::params(ft as *const FuncType))
}

pub unsafe fn wasm_functype_results(ft: *const wasm_functype_t) -> *const wasm_valtype_vec_t {
    hide_valtype_vec_vec_unique_ptr_ValType_destroyer_ref(FuncType::results(ft as *const FuncType))
}

// Global Types

#[inline]
pub unsafe fn adopt_globaltype(x: *mut wasm_globaltype_t) -> __Cr_unique_ptr_3dab3<GlobalType, destroyer> {
    // Global Types

    __Cr_unique_ptr_3dab3::<GlobalType, destroyer>::__Cr_new_T_192_d4ff1::<wasm_globaltype_t>(
        &mut rt::scoped(make_own::<wasm_globaltype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_globaltype_vec(ret: *mut vec_unique_ptr_GlobalType_destroyer, v: *mut wasm_globaltype_vec_t) {
    // Global Types

    vec_unique_ptr_GlobalType_destroyer::adopt(ret, (*v).size, reveal_globaltype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_globaltype_GlobalType_ptr_612a8(x: *const GlobalType) -> *const wasm_globaltype_t {
    // Global Types

    x as *const wasm_globaltype_t
}

#[inline]
pub unsafe fn hide_globaltype_GlobalType_ptr_4d796(x: *mut GlobalType) -> *mut wasm_globaltype_t {
    // Global Types

    x as *mut wasm_globaltype_t
}

#[inline]
pub unsafe fn hide_globaltype_vec(v: *mut __Cr_unique_ptr_3dab3<GlobalType, destroyer>) -> *mut *mut wasm_globaltype_t {
    // Global Types

    v as *mut *mut wasm_globaltype_t
}

#[inline]
pub unsafe fn release_globaltype(x: *mut __Cr_unique_ptr_3dab3<GlobalType, destroyer>) -> *mut wasm_globaltype_t {
    // Global Types

    hide_globaltype_GlobalType_ptr_4d796(__Cr_unique_ptr_3dab3::<GlobalType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_globaltype_vec(v: *mut vec_unique_ptr_GlobalType_destroyer) -> wasm_globaltype_vec_t {
    // Global Types

    let v2 = wasm_globaltype_vec_t {
        size: vec_unique_ptr_GlobalType_destroyer::size(v),
        data: hide_globaltype_vec(vec_unique_ptr_GlobalType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_globaltype_vec(
    v: *mut *mut wasm_globaltype_t,
) -> *mut __Cr_unique_ptr_3dab3<GlobalType, destroyer> {
    // Global Types

    v as *mut __Cr_unique_ptr_3dab3<GlobalType, destroyer>
}

pub unsafe fn wasm_globaltype_copy(t: *const wasm_globaltype_t) -> *mut wasm_globaltype_t {
    // Global Types

    release_globaltype(&mut rt::scoped(GlobalType::copy(t as *const GlobalType)).0)
}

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

pub unsafe fn wasm_globaltype_vec_copy(out: *mut wasm_globaltype_vec_t, v: *const wasm_globaltype_vec_t) {
    // Global Types

    let mut v2 = rt::room!(vec_unique_ptr_GlobalType_destroyer);
    vec_unique_ptr_GlobalType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_GlobalType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<GlobalType, destroyer>);
            *t_2.p() = adopt_globaltype(wasm_globaltype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<GlobalType, destroyer>::op_assign_unique_ptr_GlobalType_destroyer_ref(
                vec_unique_ptr_GlobalType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_globaltype_vec(&raw mut v2);
}

pub unsafe fn wasm_globaltype_vec_delete(v: *mut wasm_globaltype_vec_t) {
    // Global Types

    {
        rt::temp!(t_1, vec_unique_ptr_GlobalType_destroyer);
        adopt_globaltype_vec(t_1.p(), v);
        t_1.live();
    }
}

pub unsafe fn wasm_globaltype_vec_new(
    out: *mut wasm_globaltype_vec_t,
    size: usize,
    data: *const *mut wasm_globaltype_t,
) {
    // Global Types

    let mut v2 = rt::room!(vec_unique_ptr_GlobalType_destroyer);
    vec_unique_ptr_GlobalType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_GlobalType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<GlobalType, destroyer>);
            *t_2.p() = adopt_globaltype(*data.add(i));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<GlobalType, destroyer>::op_assign_unique_ptr_GlobalType_destroyer_ref(
                vec_unique_ptr_GlobalType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_globaltype_vec(&raw mut v2);
}

pub unsafe fn wasm_globaltype_vec_new_empty(out: *mut wasm_globaltype_vec_t) {
    // Global Types

    wasm_globaltype_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_globaltype_vec_new_uninitialized(out: *mut wasm_globaltype_vec_t, size: usize) {
    // Global Types

    {
        rt::temp!(t_1, vec_unique_ptr_GlobalType_destroyer);
        vec_unique_ptr_GlobalType_destroyer::wasm_make_uninitialized_usize_07c61(t_1.p(), size);
        *out = release_globaltype_vec(t_1.live());
    }
}

// Global Types
const _: () = assert!(
    size_of::<wasm_globaltype_vec_t>() == size_of::<vec_unique_ptr_GlobalType_destroyer>(),
    "C/C++ incompatibility"
);

pub unsafe fn wasm_globaltype_new(content: *mut wasm_valtype_t, mutability: u8) -> *mut wasm_globaltype_t {
    release_globaltype(
        &mut rt::scoped(GlobalType::make(&mut rt::scoped(adopt_valtype(content)).0, reveal_mutability(mutability))).0,
    )
}

pub unsafe fn wasm_globaltype_content(gt: *const wasm_globaltype_t) -> *const wasm_valtype_t {
    hide_valtype_ValType_ptr_86e9f(GlobalType::content(gt as *const GlobalType))
}

pub unsafe fn wasm_globaltype_mutability(gt: *const wasm_globaltype_t) -> u8 {
    hide_mutability(GlobalType::mutability(gt as *const GlobalType))
}

// Table Types

#[inline]
pub unsafe fn adopt_tabletype(x: *mut wasm_tabletype_t) -> __Cr_unique_ptr_3dab3<TableType, destroyer> {
    // Table Types

    __Cr_unique_ptr_3dab3::<TableType, destroyer>::__Cr_new_T_192_d4ff1::<wasm_tabletype_t>(
        &mut rt::scoped(make_own::<wasm_tabletype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_tabletype_vec(ret: *mut vec_unique_ptr_TableType_destroyer, v: *mut wasm_tabletype_vec_t) {
    // Table Types

    vec_unique_ptr_TableType_destroyer::adopt(ret, (*v).size, reveal_tabletype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_tabletype_TableType_ptr_c74f2(x: *const TableType) -> *const wasm_tabletype_t {
    // Table Types

    x as *const wasm_tabletype_t
}

#[inline]
pub unsafe fn hide_tabletype_TableType_ptr_fed23(x: *mut TableType) -> *mut wasm_tabletype_t {
    // Table Types

    x as *mut wasm_tabletype_t
}

#[inline]
pub unsafe fn hide_tabletype_vec(v: *mut __Cr_unique_ptr_3dab3<TableType, destroyer>) -> *mut *mut wasm_tabletype_t {
    // Table Types

    v as *mut *mut wasm_tabletype_t
}

#[inline]
pub unsafe fn release_tabletype(x: *mut __Cr_unique_ptr_3dab3<TableType, destroyer>) -> *mut wasm_tabletype_t {
    // Table Types

    hide_tabletype_TableType_ptr_fed23(__Cr_unique_ptr_3dab3::<TableType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_tabletype_vec(v: *mut vec_unique_ptr_TableType_destroyer) -> wasm_tabletype_vec_t {
    // Table Types

    let v2 = wasm_tabletype_vec_t {
        size: vec_unique_ptr_TableType_destroyer::size(v),
        data: hide_tabletype_vec(vec_unique_ptr_TableType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_tabletype_vec(v: *mut *mut wasm_tabletype_t) -> *mut __Cr_unique_ptr_3dab3<TableType, destroyer> {
    // Table Types

    v as *mut __Cr_unique_ptr_3dab3<TableType, destroyer>
}

pub unsafe fn wasm_tabletype_copy(t: *const wasm_tabletype_t) -> *mut wasm_tabletype_t {
    // Table Types

    release_tabletype(&mut rt::scoped(TableType::copy(t as *const TableType)).0)
}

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

pub unsafe fn wasm_tabletype_vec_copy(out: *mut wasm_tabletype_vec_t, v: *const wasm_tabletype_vec_t) {
    // Table Types

    let mut v2 = rt::room!(vec_unique_ptr_TableType_destroyer);
    vec_unique_ptr_TableType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_TableType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<TableType, destroyer>);
            *t_2.p() = adopt_tabletype(wasm_tabletype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<TableType, destroyer>::op_assign_unique_ptr_TableType_destroyer_ref(
                vec_unique_ptr_TableType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_tabletype_vec(&raw mut v2);
}

pub unsafe fn wasm_tabletype_vec_delete(v: *mut wasm_tabletype_vec_t) {
    // Table Types

    {
        rt::temp!(t_1, vec_unique_ptr_TableType_destroyer);
        adopt_tabletype_vec(t_1.p(), v);
        t_1.live();
    }
}

pub unsafe fn wasm_tabletype_vec_new(out: *mut wasm_tabletype_vec_t, size: usize, data: *const *mut wasm_tabletype_t) {
    // Table Types

    let mut v2 = rt::room!(vec_unique_ptr_TableType_destroyer);
    vec_unique_ptr_TableType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_TableType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<TableType, destroyer>);
            *t_2.p() = adopt_tabletype(*data.add(i));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<TableType, destroyer>::op_assign_unique_ptr_TableType_destroyer_ref(
                vec_unique_ptr_TableType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_tabletype_vec(&raw mut v2);
}

pub unsafe fn wasm_tabletype_vec_new_empty(out: *mut wasm_tabletype_vec_t) {
    // Table Types

    wasm_tabletype_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_tabletype_vec_new_uninitialized(out: *mut wasm_tabletype_vec_t, size: usize) {
    // Table Types

    {
        rt::temp!(t_1, vec_unique_ptr_TableType_destroyer);
        vec_unique_ptr_TableType_destroyer::wasm_make_uninitialized_usize_07c61(t_1.p(), size);
        *out = release_tabletype_vec(t_1.live());
    }
}

// Table Types
const _: () = assert!(
    size_of::<wasm_tabletype_vec_t>() == size_of::<vec_unique_ptr_TableType_destroyer>(),
    "C/C++ incompatibility"
);

pub unsafe fn wasm_tabletype_new(element: *mut wasm_valtype_t, limits: *const wasm_limits_t) -> *mut wasm_tabletype_t {
    release_tabletype(
        &mut rt::scoped(TableType::make(&mut rt::scoped(adopt_valtype(element)).0, reveal_limits(*limits))).0,
    )
}

pub unsafe fn wasm_tabletype_element(tt: *const wasm_tabletype_t) -> *const wasm_valtype_t {
    hide_valtype_ValType_ptr_86e9f(TableType::element(tt as *const TableType))
}

pub unsafe fn wasm_tabletype_limits(tt: *const wasm_tabletype_t) -> *const wasm_limits_t {
    hide_limits(TableType::limits(tt as *const TableType))
}

// Memory Types

#[inline]
pub unsafe fn adopt_memorytype(x: *mut wasm_memorytype_t) -> __Cr_unique_ptr_3dab3<MemoryType, destroyer> {
    // Memory Types

    __Cr_unique_ptr_3dab3::<MemoryType, destroyer>::__Cr_new_T_192_d4ff1::<wasm_memorytype_t>(
        &mut rt::scoped(make_own::<wasm_memorytype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_memorytype_vec(ret: *mut vec_unique_ptr_MemoryType_destroyer, v: *mut wasm_memorytype_vec_t) {
    // Memory Types

    vec_unique_ptr_MemoryType_destroyer::adopt(ret, (*v).size, reveal_memorytype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_memorytype_MemoryType_ptr_f6b4f(x: *const MemoryType) -> *const wasm_memorytype_t {
    // Memory Types

    x as *const wasm_memorytype_t
}

#[inline]
pub unsafe fn hide_memorytype_MemoryType_ptr_3c8e9(x: *mut MemoryType) -> *mut wasm_memorytype_t {
    // Memory Types

    x as *mut wasm_memorytype_t
}

#[inline]
pub unsafe fn hide_memorytype_vec(v: *mut __Cr_unique_ptr_3dab3<MemoryType, destroyer>) -> *mut *mut wasm_memorytype_t {
    // Memory Types

    v as *mut *mut wasm_memorytype_t
}

#[inline]
pub unsafe fn release_memorytype(x: *mut __Cr_unique_ptr_3dab3<MemoryType, destroyer>) -> *mut wasm_memorytype_t {
    // Memory Types

    hide_memorytype_MemoryType_ptr_3c8e9(__Cr_unique_ptr_3dab3::<MemoryType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_memorytype_vec(v: *mut vec_unique_ptr_MemoryType_destroyer) -> wasm_memorytype_vec_t {
    // Memory Types

    let v2 = wasm_memorytype_vec_t {
        size: vec_unique_ptr_MemoryType_destroyer::size(v),
        data: hide_memorytype_vec(vec_unique_ptr_MemoryType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_memorytype_vec(
    v: *mut *mut wasm_memorytype_t,
) -> *mut __Cr_unique_ptr_3dab3<MemoryType, destroyer> {
    // Memory Types

    v as *mut __Cr_unique_ptr_3dab3<MemoryType, destroyer>
}

pub unsafe fn wasm_memorytype_copy(t: *const wasm_memorytype_t) -> *mut wasm_memorytype_t {
    // Memory Types

    release_memorytype(&mut rt::scoped(MemoryType::copy(t as *const MemoryType)).0)
}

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

pub unsafe fn wasm_memorytype_vec_copy(out: *mut wasm_memorytype_vec_t, v: *const wasm_memorytype_vec_t) {
    // Memory Types

    let mut v2 = rt::room!(vec_unique_ptr_MemoryType_destroyer);
    vec_unique_ptr_MemoryType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_MemoryType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<MemoryType, destroyer>);
            *t_2.p() = adopt_memorytype(wasm_memorytype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<MemoryType, destroyer>::op_assign_unique_ptr_MemoryType_destroyer_ref(
                vec_unique_ptr_MemoryType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_memorytype_vec(&raw mut v2);
}

pub unsafe fn wasm_memorytype_vec_delete(v: *mut wasm_memorytype_vec_t) {
    // Memory Types

    {
        rt::temp!(t_1, vec_unique_ptr_MemoryType_destroyer);
        adopt_memorytype_vec(t_1.p(), v);
        t_1.live();
    }
}

pub unsafe fn wasm_memorytype_vec_new(
    out: *mut wasm_memorytype_vec_t,
    size: usize,
    data: *const *mut wasm_memorytype_t,
) {
    // Memory Types

    let mut v2 = rt::room!(vec_unique_ptr_MemoryType_destroyer);
    vec_unique_ptr_MemoryType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_MemoryType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<MemoryType, destroyer>);
            *t_2.p() = adopt_memorytype(*data.add(i));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<MemoryType, destroyer>::op_assign_unique_ptr_MemoryType_destroyer_ref(
                vec_unique_ptr_MemoryType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_memorytype_vec(&raw mut v2);
}

pub unsafe fn wasm_memorytype_vec_new_empty(out: *mut wasm_memorytype_vec_t) {
    // Memory Types

    wasm_memorytype_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_memorytype_vec_new_uninitialized(out: *mut wasm_memorytype_vec_t, size: usize) {
    // Memory Types

    {
        rt::temp!(t_1, vec_unique_ptr_MemoryType_destroyer);
        vec_unique_ptr_MemoryType_destroyer::wasm_make_uninitialized_usize_07c61(t_1.p(), size);
        *out = release_memorytype_vec(t_1.live());
    }
}

// Memory Types
const _: () = assert!(
    size_of::<wasm_memorytype_vec_t>() == size_of::<vec_unique_ptr_MemoryType_destroyer>(),
    "C/C++ incompatibility"
);

pub unsafe fn wasm_memorytype_new(limits: *const wasm_limits_t) -> *mut wasm_memorytype_t {
    release_memorytype(&mut rt::scoped(MemoryType::make(reveal_limits(*limits))).0)
}

pub unsafe fn wasm_memorytype_limits(mt: *const wasm_memorytype_t) -> *const wasm_limits_t {
    hide_limits(MemoryType::limits(mt as *const MemoryType))
}

// Extern Types

#[inline]
pub unsafe fn adopt_externtype(x: *mut wasm_externtype_t) -> __Cr_unique_ptr_3dab3<ExternType, destroyer> {
    // Extern Types

    __Cr_unique_ptr_3dab3::<ExternType, destroyer>::__Cr_new_T_192_d4ff1::<wasm_externtype_t>(
        &mut rt::scoped(make_own::<wasm_externtype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_externtype_vec(ret: *mut vec_unique_ptr_ExternType_destroyer, v: *mut wasm_externtype_vec_t) {
    // Extern Types

    vec_unique_ptr_ExternType_destroyer::adopt(ret, (*v).size, reveal_externtype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_externtype_ExternType_ptr_3055e(x: *const ExternType) -> *const wasm_externtype_t {
    // Extern Types

    x as *const wasm_externtype_t
}

#[inline]
pub unsafe fn hide_externtype_ExternType_ptr_9675e(x: *mut ExternType) -> *mut wasm_externtype_t {
    // Extern Types

    x as *mut wasm_externtype_t
}

#[inline]
pub unsafe fn hide_externtype_vec(v: *mut __Cr_unique_ptr_3dab3<ExternType, destroyer>) -> *mut *mut wasm_externtype_t {
    // Extern Types

    v as *mut *mut wasm_externtype_t
}

#[inline]
pub unsafe fn release_externtype(x: *mut __Cr_unique_ptr_3dab3<ExternType, destroyer>) -> *mut wasm_externtype_t {
    // Extern Types

    hide_externtype_ExternType_ptr_9675e(__Cr_unique_ptr_3dab3::<ExternType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_externtype_vec(v: *mut vec_unique_ptr_ExternType_destroyer) -> wasm_externtype_vec_t {
    // Extern Types

    let v2 = wasm_externtype_vec_t {
        size: vec_unique_ptr_ExternType_destroyer::size(v),
        data: hide_externtype_vec(vec_unique_ptr_ExternType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_externtype_wasm_externtype_t_ptr_cb3d9(x: *const wasm_externtype_t) -> *const ExternType {
    // Extern Types

    x as *const ExternType
}

#[inline]
pub unsafe fn reveal_externtype_wasm_externtype_t_ptr_ce185(x: *mut wasm_externtype_t) -> *mut ExternType {
    // Extern Types

    x as *mut ExternType
}

#[inline]
pub unsafe fn reveal_externtype_vec(
    v: *mut *mut wasm_externtype_t,
) -> *mut __Cr_unique_ptr_3dab3<ExternType, destroyer> {
    // Extern Types

    v as *mut __Cr_unique_ptr_3dab3<ExternType, destroyer>
}

pub unsafe fn wasm_externtype_copy(t: *const wasm_externtype_t) -> *mut wasm_externtype_t {
    // Extern Types

    release_externtype(&mut rt::scoped(ExternType::copy(t as *const ExternType)).0)
}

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

pub unsafe fn wasm_externtype_vec_copy(out: *mut wasm_externtype_vec_t, v: *const wasm_externtype_vec_t) {
    // Extern Types

    let mut v2 = rt::room!(vec_unique_ptr_ExternType_destroyer);
    vec_unique_ptr_ExternType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ExternType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<ExternType, destroyer>);
            *t_2.p() = adopt_externtype(wasm_externtype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<ExternType, destroyer>::op_assign_unique_ptr_ExternType_destroyer_ref(
                vec_unique_ptr_ExternType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_externtype_vec(&raw mut v2);
}

pub unsafe fn wasm_externtype_vec_delete(v: *mut wasm_externtype_vec_t) {
    // Extern Types

    {
        rt::temp!(t_1, vec_unique_ptr_ExternType_destroyer);
        adopt_externtype_vec(t_1.p(), v);
        t_1.live();
    }
}

pub unsafe fn wasm_externtype_vec_new(
    out: *mut wasm_externtype_vec_t,
    size: usize,
    data: *const *mut wasm_externtype_t,
) {
    // Extern Types

    let mut v2 = rt::room!(vec_unique_ptr_ExternType_destroyer);
    vec_unique_ptr_ExternType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ExternType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<ExternType, destroyer>);
            *t_2.p() = adopt_externtype(*data.add(i));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<ExternType, destroyer>::op_assign_unique_ptr_ExternType_destroyer_ref(
                vec_unique_ptr_ExternType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_externtype_vec(&raw mut v2);
}

pub unsafe fn wasm_externtype_vec_new_empty(out: *mut wasm_externtype_vec_t) {
    // Extern Types

    wasm_externtype_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_externtype_vec_new_uninitialized(out: *mut wasm_externtype_vec_t, size: usize) {
    // Extern Types

    {
        rt::temp!(t_1, vec_unique_ptr_ExternType_destroyer);
        vec_unique_ptr_ExternType_destroyer::wasm_make_uninitialized_usize_07c61(t_1.p(), size);
        *out = release_externtype_vec(t_1.live());
    }
}

// Extern Types
const _: () = assert!(
    size_of::<wasm_externtype_vec_t>() == size_of::<vec_unique_ptr_ExternType_destroyer>(),
    "C/C++ incompatibility"
);

pub unsafe fn wasm_externtype_kind(et: *const wasm_externtype_t) -> u8 {
    hide_externkind(ExternType::kind(et as *const ExternType))
}

pub unsafe fn wasm_functype_as_externtype(ft: *mut wasm_functype_t) -> *mut wasm_externtype_t {
    hide_externtype_ExternType_ptr_9675e(ft as *mut ExternType)
}

pub unsafe fn wasm_globaltype_as_externtype(gt: *mut wasm_globaltype_t) -> *mut wasm_externtype_t {
    hide_externtype_ExternType_ptr_9675e(gt as *mut ExternType)
}

pub unsafe fn wasm_tabletype_as_externtype(tt: *mut wasm_tabletype_t) -> *mut wasm_externtype_t {
    hide_externtype_ExternType_ptr_9675e(tt as *mut ExternType)
}

pub unsafe fn wasm_memorytype_as_externtype(mt: *mut wasm_memorytype_t) -> *mut wasm_externtype_t {
    hide_externtype_ExternType_ptr_9675e(mt as *mut ExternType)
}

pub unsafe fn wasm_functype_as_externtype_const(ft: *const wasm_functype_t) -> *const wasm_externtype_t {
    hide_externtype_ExternType_ptr_3055e(ft as *const ExternType)
}

pub unsafe fn wasm_globaltype_as_externtype_const(gt: *const wasm_globaltype_t) -> *const wasm_externtype_t {
    hide_externtype_ExternType_ptr_3055e(gt as *const ExternType)
}

pub unsafe fn wasm_tabletype_as_externtype_const(tt: *const wasm_tabletype_t) -> *const wasm_externtype_t {
    hide_externtype_ExternType_ptr_3055e(tt as *const ExternType)
}

pub unsafe fn wasm_memorytype_as_externtype_const(mt: *const wasm_memorytype_t) -> *const wasm_externtype_t {
    hide_externtype_ExternType_ptr_3055e(mt as *const ExternType)
}

pub unsafe fn wasm_externtype_as_functype(et: *mut wasm_externtype_t) -> *mut wasm_functype_t {
    if ExternType::kind(et as *const ExternType) == extern_kind::FUNC {
        hide_functype_FuncType_ptr_288fd(reveal_externtype_wasm_externtype_t_ptr_ce185(et) as *mut FuncType)
    } else {
        std::ptr::null_mut::<wasm_functype_t>()
    }
}

pub unsafe fn wasm_externtype_as_globaltype(et: *mut wasm_externtype_t) -> *mut wasm_globaltype_t {
    if ExternType::kind(et as *const ExternType) == extern_kind::GLOBAL {
        hide_globaltype_GlobalType_ptr_4d796(reveal_externtype_wasm_externtype_t_ptr_ce185(et) as *mut GlobalType)
    } else {
        std::ptr::null_mut::<wasm_globaltype_t>()
    }
}

pub unsafe fn wasm_externtype_as_tabletype(et: *mut wasm_externtype_t) -> *mut wasm_tabletype_t {
    if ExternType::kind(et as *const ExternType) == extern_kind::TABLE {
        hide_tabletype_TableType_ptr_fed23(reveal_externtype_wasm_externtype_t_ptr_ce185(et) as *mut TableType)
    } else {
        std::ptr::null_mut::<wasm_tabletype_t>()
    }
}

pub unsafe fn wasm_externtype_as_memorytype(et: *mut wasm_externtype_t) -> *mut wasm_memorytype_t {
    if ExternType::kind(et as *const ExternType) == extern_kind::MEMORY {
        hide_memorytype_MemoryType_ptr_3c8e9(reveal_externtype_wasm_externtype_t_ptr_ce185(et) as *mut MemoryType)
    } else {
        std::ptr::null_mut::<wasm_memorytype_t>()
    }
}

pub unsafe fn wasm_externtype_as_functype_const(et: *const wasm_externtype_t) -> *const wasm_functype_t {
    if ExternType::kind(et as *const ExternType) == extern_kind::FUNC {
        hide_functype_FuncType_ptr_e9b6d(reveal_externtype_wasm_externtype_t_ptr_cb3d9(et) as *const FuncType)
    } else {
        std::ptr::null::<wasm_functype_t>()
    }
}

pub unsafe fn wasm_externtype_as_globaltype_const(et: *const wasm_externtype_t) -> *const wasm_globaltype_t {
    if ExternType::kind(et as *const ExternType) == extern_kind::GLOBAL {
        hide_globaltype_GlobalType_ptr_612a8(reveal_externtype_wasm_externtype_t_ptr_cb3d9(et) as *const GlobalType)
    } else {
        std::ptr::null::<wasm_globaltype_t>()
    }
}

pub unsafe fn wasm_externtype_as_tabletype_const(et: *const wasm_externtype_t) -> *const wasm_tabletype_t {
    if ExternType::kind(et as *const ExternType) == extern_kind::TABLE {
        hide_tabletype_TableType_ptr_c74f2(reveal_externtype_wasm_externtype_t_ptr_cb3d9(et) as *const TableType)
    } else {
        std::ptr::null::<wasm_tabletype_t>()
    }
}

pub unsafe fn wasm_externtype_as_memorytype_const(et: *const wasm_externtype_t) -> *const wasm_memorytype_t {
    if ExternType::kind(et as *const ExternType) == extern_kind::MEMORY {
        hide_memorytype_MemoryType_ptr_f6b4f(reveal_externtype_wasm_externtype_t_ptr_cb3d9(et) as *const MemoryType)
    } else {
        std::ptr::null::<wasm_memorytype_t>()
    }
}

// Import Types

#[inline]
pub unsafe fn adopt_importtype(x: *mut wasm_importtype_t) -> __Cr_unique_ptr_3dab3<ImportType, destroyer> {
    // Import Types

    __Cr_unique_ptr_3dab3::<ImportType, destroyer>::__Cr_new_T_192_d4ff1::<wasm_importtype_t>(
        &mut rt::scoped(make_own::<wasm_importtype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_importtype_vec(ret: *mut vec_unique_ptr_ImportType_destroyer, v: *mut wasm_importtype_vec_t) {
    // Import Types

    vec_unique_ptr_ImportType_destroyer::adopt(ret, (*v).size, reveal_importtype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_importtype(x: *mut ImportType) -> *mut wasm_importtype_t {
    // Import Types

    x as *mut wasm_importtype_t
}

#[inline]
pub unsafe fn hide_importtype_vec(v: *mut __Cr_unique_ptr_3dab3<ImportType, destroyer>) -> *mut *mut wasm_importtype_t {
    // Import Types

    v as *mut *mut wasm_importtype_t
}

#[inline]
pub unsafe fn release_importtype(x: *mut __Cr_unique_ptr_3dab3<ImportType, destroyer>) -> *mut wasm_importtype_t {
    // Import Types

    hide_importtype(__Cr_unique_ptr_3dab3::<ImportType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_importtype_vec(v: *mut vec_unique_ptr_ImportType_destroyer) -> wasm_importtype_vec_t {
    // Import Types

    let v2 = wasm_importtype_vec_t {
        size: vec_unique_ptr_ImportType_destroyer::size(v),
        data: hide_importtype_vec(vec_unique_ptr_ImportType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_importtype_vec(
    v: *mut *mut wasm_importtype_t,
) -> *mut __Cr_unique_ptr_3dab3<ImportType, destroyer> {
    // Import Types

    v as *mut __Cr_unique_ptr_3dab3<ImportType, destroyer>
}

pub unsafe fn wasm_importtype_copy(t: *const wasm_importtype_t) -> *mut wasm_importtype_t {
    // Import Types

    release_importtype(&mut rt::scoped(ImportType::copy(t as *const ImportType)).0)
}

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

pub unsafe fn wasm_importtype_vec_copy(out: *mut wasm_importtype_vec_t, v: *const wasm_importtype_vec_t) {
    // Import Types

    let mut v2 = rt::room!(vec_unique_ptr_ImportType_destroyer);
    vec_unique_ptr_ImportType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ImportType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<ImportType, destroyer>);
            *t_2.p() = adopt_importtype(wasm_importtype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<ImportType, destroyer>::op_assign_unique_ptr_ImportType_destroyer_ref(
                vec_unique_ptr_ImportType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_importtype_vec(&raw mut v2);
}

pub unsafe fn wasm_importtype_vec_delete(v: *mut wasm_importtype_vec_t) {
    // Import Types

    {
        rt::temp!(t_1, vec_unique_ptr_ImportType_destroyer);
        adopt_importtype_vec(t_1.p(), v);
        t_1.live();
    }
}

pub unsafe fn wasm_importtype_vec_new(
    out: *mut wasm_importtype_vec_t,
    size: usize,
    data: *const *mut wasm_importtype_t,
) {
    // Import Types

    let mut v2 = rt::room!(vec_unique_ptr_ImportType_destroyer);
    vec_unique_ptr_ImportType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ImportType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<ImportType, destroyer>);
            *t_2.p() = adopt_importtype(*data.add(i));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<ImportType, destroyer>::op_assign_unique_ptr_ImportType_destroyer_ref(
                vec_unique_ptr_ImportType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_importtype_vec(&raw mut v2);
}

pub unsafe fn wasm_importtype_vec_new_empty(out: *mut wasm_importtype_vec_t) {
    // Import Types

    wasm_importtype_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_importtype_vec_new_uninitialized(out: *mut wasm_importtype_vec_t, size: usize) {
    // Import Types

    {
        rt::temp!(t_1, vec_unique_ptr_ImportType_destroyer);
        vec_unique_ptr_ImportType_destroyer::wasm_make_uninitialized_usize_07c61(t_1.p(), size);
        *out = release_importtype_vec(t_1.live());
    }
}

// Import Types
const _: () = assert!(
    size_of::<wasm_importtype_vec_t>() == size_of::<vec_unique_ptr_ImportType_destroyer>(),
    "C/C++ incompatibility"
);

pub unsafe fn wasm_importtype_new(
    module: *mut wasm_byte_vec_t,
    name: *mut wasm_byte_vec_t,
    type_: *mut wasm_externtype_t,
) -> *mut wasm_importtype_t {
    rt::temp!(t_1, vec<i8>);
    rt::temp!(t_2, vec<i8>);
    rt::temp!(t_3, __Cr_unique_ptr_3dab3<ExternType, destroyer>);
    rt::temp!(t_4, __Cr_unique_ptr_3dab3<ImportType, destroyer>);
    adopt_byte_vec(t_1.p(), module);
    *t_4.p() = ImportType::make(
        t_1.live(),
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

pub unsafe fn wasm_importtype_module(it: *const wasm_importtype_t) -> *const wasm_byte_vec_t {
    hide_byte_vec_Name_ref(ImportType::module(it as *const ImportType))
}

pub unsafe fn wasm_importtype_name(it: *const wasm_importtype_t) -> *const wasm_byte_vec_t {
    hide_byte_vec_Name_ref(ImportType::name(it as *const ImportType))
}

pub unsafe fn wasm_importtype_type(it: *const wasm_importtype_t) -> *const wasm_externtype_t {
    hide_externtype_ExternType_ptr_3055e(ImportType::type_(it as *const ImportType))
}

// Export Types

#[inline]
pub unsafe fn adopt_exporttype(x: *mut wasm_exporttype_t) -> __Cr_unique_ptr_3dab3<ExportType, destroyer> {
    // Export Types

    __Cr_unique_ptr_3dab3::<ExportType, destroyer>::__Cr_new_T_192_d4ff1::<wasm_exporttype_t>(
        &mut rt::scoped(make_own::<wasm_exporttype_t>(x)).0,
    )
}

#[inline]
pub unsafe fn adopt_exporttype_vec(ret: *mut vec_unique_ptr_ExportType_destroyer, v: *mut wasm_exporttype_vec_t) {
    // Export Types

    vec_unique_ptr_ExportType_destroyer::adopt(ret, (*v).size, reveal_exporttype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_exporttype(x: *mut ExportType) -> *mut wasm_exporttype_t {
    // Export Types

    x as *mut wasm_exporttype_t
}

#[inline]
pub unsafe fn hide_exporttype_vec(v: *mut __Cr_unique_ptr_3dab3<ExportType, destroyer>) -> *mut *mut wasm_exporttype_t {
    // Export Types

    v as *mut *mut wasm_exporttype_t
}

#[inline]
pub unsafe fn release_exporttype(x: *mut __Cr_unique_ptr_3dab3<ExportType, destroyer>) -> *mut wasm_exporttype_t {
    // Export Types

    hide_exporttype(__Cr_unique_ptr_3dab3::<ExportType, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_exporttype_vec(v: *mut vec_unique_ptr_ExportType_destroyer) -> wasm_exporttype_vec_t {
    // Export Types

    let v2 = wasm_exporttype_vec_t {
        size: vec_unique_ptr_ExportType_destroyer::size(v),
        data: hide_exporttype_vec(vec_unique_ptr_ExportType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_exporttype_vec(
    v: *mut *mut wasm_exporttype_t,
) -> *mut __Cr_unique_ptr_3dab3<ExportType, destroyer> {
    // Export Types

    v as *mut __Cr_unique_ptr_3dab3<ExportType, destroyer>
}

pub unsafe fn wasm_exporttype_copy(t: *const wasm_exporttype_t) -> *mut wasm_exporttype_t {
    // Export Types

    release_exporttype(&mut rt::scoped(ExportType::copy(t as *const ExportType)).0)
}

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

pub unsafe fn wasm_exporttype_vec_copy(out: *mut wasm_exporttype_vec_t, v: *const wasm_exporttype_vec_t) {
    // Export Types

    let mut v2 = rt::room!(vec_unique_ptr_ExportType_destroyer);
    vec_unique_ptr_ExportType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ExportType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<ExportType, destroyer>);
            *t_2.p() = adopt_exporttype(wasm_exporttype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<ExportType, destroyer>::op_assign_unique_ptr_ExportType_destroyer_ref(
                vec_unique_ptr_ExportType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_exporttype_vec(&raw mut v2);
}

pub unsafe fn wasm_exporttype_vec_delete(v: *mut wasm_exporttype_vec_t) {
    // Export Types

    {
        rt::temp!(t_1, vec_unique_ptr_ExportType_destroyer);
        adopt_exporttype_vec(t_1.p(), v);
        t_1.live();
    }
}

pub unsafe fn wasm_exporttype_vec_new(
    out: *mut wasm_exporttype_vec_t,
    size: usize,
    data: *const *mut wasm_exporttype_t,
) {
    // Export Types

    let mut v2 = rt::room!(vec_unique_ptr_ExportType_destroyer);
    vec_unique_ptr_ExportType_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ExportType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<ExportType, destroyer>);
            *t_2.p() = adopt_exporttype(*data.add(i));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<ExportType, destroyer>::op_assign_unique_ptr_ExportType_destroyer_ref(
                vec_unique_ptr_ExportType_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_exporttype_vec(&raw mut v2);
}

pub unsafe fn wasm_exporttype_vec_new_empty(out: *mut wasm_exporttype_vec_t) {
    // Export Types

    wasm_exporttype_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_exporttype_vec_new_uninitialized(out: *mut wasm_exporttype_vec_t, size: usize) {
    // Export Types

    {
        rt::temp!(t_1, vec_unique_ptr_ExportType_destroyer);
        vec_unique_ptr_ExportType_destroyer::wasm_make_uninitialized_usize_07c61(t_1.p(), size);
        *out = release_exporttype_vec(t_1.live());
    }
}

// Export Types
const _: () = assert!(
    size_of::<wasm_exporttype_vec_t>() == size_of::<vec_unique_ptr_ExportType_destroyer>(),
    "C/C++ incompatibility"
);

pub unsafe fn wasm_exporttype_new(name: *mut wasm_byte_vec_t, type_: *mut wasm_externtype_t) -> *mut wasm_exporttype_t {
    rt::temp!(t_1, vec<i8>);
    rt::temp!(t_2, __Cr_unique_ptr_3dab3<ExternType, destroyer>);
    rt::temp!(t_3, __Cr_unique_ptr_3dab3<ExportType, destroyer>);
    adopt_byte_vec(t_1.p(), name);
    *t_3.p() = ExportType::make(t_1.live(), {
        *t_2.p() = adopt_externtype(type_);
        t_2.live()
    });
    release_exporttype(t_3.live())
}

pub unsafe fn wasm_exporttype_name(et: *const wasm_exporttype_t) -> *const wasm_byte_vec_t {
    hide_byte_vec_Name_ref(ExportType::name(et as *const ExportType))
}

pub unsafe fn wasm_exporttype_type(et: *const wasm_exporttype_t) -> *const wasm_externtype_t {
    hide_externtype_ExternType_ptr_3055e(ExportType::type_(et as *const ExportType))
}

#[inline]
pub unsafe fn adopt_ref(x: *mut wasm_ref_t) -> __Cr_unique_ptr_3dab3<Ref, destroyer> {
    __Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<wasm_ref_t>(
        &mut rt::scoped(make_own::<wasm_ref_t>(x)).0,
    )
}

#[inline]
pub unsafe fn hide_ref_Ref_ptr_8274a(x: *const Ref) -> *const wasm_ref_t { x as *const wasm_ref_t }

#[inline]
pub unsafe fn hide_ref_Ref_ptr_5b53c(x: *mut Ref) -> *mut wasm_ref_t { x as *mut wasm_ref_t }

#[inline]
pub unsafe fn release_ref(x: *mut __Cr_unique_ptr_3dab3<Ref, destroyer>) -> *mut wasm_ref_t {
    hide_ref_Ref_ptr_5b53c(__Cr_unique_ptr_3dab3::<Ref, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_ref_wasm_ref_t_ptr_9da14(x: *const wasm_ref_t) -> *const Ref { x as *const Ref }

#[inline]
pub unsafe fn reveal_ref_wasm_ref_t_ptr_c213f(x: *mut wasm_ref_t) -> *mut Ref { x as *mut Ref }

pub unsafe fn wasm_ref_copy(t: *const wasm_ref_t) -> *mut wasm_ref_t {
    release_ref(&mut rt::scoped(Ref::copy(t as *const Ref)).0)
}

pub unsafe fn wasm_ref_delete(x: *mut wasm_ref_t) {
    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_ref_get_host_info(r: *const wasm_ref_t) -> *mut rt::c_void { Ref::get_host_info(r as *const Ref) }

pub unsafe fn wasm_ref_same(t1: *const wasm_ref_t, t2: *const wasm_ref_t) -> bool {
    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_ref_set_host_info(r: *mut wasm_ref_t, info: *mut rt::c_void) {
    Ref::set_host_info(r as *mut Ref, info, None);
}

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
    let mut v2 = wasm_val_t { kind: hide_valkind(Val::kind(v)), of: wasm_val_t_Union { i64_: 0 } };
    match Val::kind(v) {
        val_kind::I32 => {
            *v2.of.i32_() = Val::i32__const(v);
        }
        val_kind::I64 => {
            v2.of.i64_ = Val::i64_(v);
        }
        val_kind::F32 => {
            *v2.of.f32_() = Val::f32__const(v);
        }
        val_kind::F64 => {
            *v2.of.f64_() = Val::f64__const(v);
        }
        val_kind::EXTERNREF | val_kind::FUNCREF => {
            *v2.of.ref_() = release_ref(&mut rt::scoped(Val::release_ref(v)).0);
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    v2
}

#[inline]
pub unsafe fn adopt_val(ret: *mut Val, mut v: wasm_val_t) {
    match reveal_valkind(v.kind) {
        val_kind::I32 => {
            *ret = Val::new_i32(*v.of.i32_());
        }
        val_kind::I64 => {
            *ret = Val::new_isize(v.of.i64_);
        }
        val_kind::F32 => {
            *ret = Val::new_f32(*v.of.f32_());
        }
        val_kind::F64 => {
            *ret = Val::new_f64(*v.of.f64_());
        }
        val_kind::EXTERNREF | val_kind::FUNCREF => {
            *ret = { Val::new_unique_ptr_Ref_destroyer_ref(&mut rt::scoped(adopt_ref(*v.of.ref_())).0) };
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct borrowed_val {
    pub it: Val,
}

impl rt::Destroy for borrowed_val {
    #[inline(always)]
    unsafe fn destroy(this: *mut borrowed_val) { borrowed_val::dtor(this) }
}

impl borrowed_val {
    #[inline]
    pub unsafe fn new(v: *mut Val) -> Self { Self { it: Val::new_Val_ref(v) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Val::is_ref(&raw const (*this).it) {
            __Cr_unique_ptr_3dab3::<Ref, destroyer>::release(&mut rt::scoped(Val::release_ref(&raw mut (*this).it)).0);
        }
        Val::dtor(&raw mut (*this).it);
    }
}

#[inline]
pub unsafe fn borrow_val(ret: *mut borrowed_val, v: *const wasm_val_t) {
    let mut v2 = Val::new();
    let _v2 = rt::guard(&raw mut v2);
    match reveal_valkind((*v).kind) {
        val_kind::I32 => {
            Val::op_assign(&raw mut v2, &mut rt::scoped(Val::new_i32(*(*v).of.i32_())).0);
        }
        val_kind::I64 => {
            Val::op_assign(&raw mut v2, &mut rt::scoped(Val::new_isize((*v).of.i64_)).0);
        }
        val_kind::F32 => {
            Val::op_assign(&raw mut v2, &mut rt::scoped(Val::new_f32(*(*v).of.f32_())).0);
        }
        val_kind::F64 => {
            Val::op_assign(&raw mut v2, &mut rt::scoped(Val::new_f64(*(*v).of.f64_())).0);
        }
        val_kind::EXTERNREF | val_kind::FUNCREF => {
            Val::op_assign(
                &raw mut v2,
                &mut rt::scoped(Val::new_unique_ptr_Ref_destroyer_ref(&mut rt::scoped(adopt_ref(*(*v).of.ref_())).0)).0,
            );
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    *ret = borrowed_val::new(&raw mut v2);
}

#[inline]
pub unsafe fn adopt_val_vec_wasm_val_vec_t_ptr_96b83(ret: *mut vec<Val>, v: *const wasm_val_vec_t) {
    vec::<Val>::adopt(ret, (*v).size, reveal_val_vec((*v).data));
}

#[inline]
pub unsafe fn adopt_val_vec_wasm_val_vec_t_ptr_1b769(ret: *mut vec<Val>, v: *mut wasm_val_vec_t) {
    vec::<Val>::adopt(ret, (*v).size, reveal_val_vec((*v).data));
}

#[inline]
pub unsafe fn hide_val_vec_vec_Val_ref_3494d(v: *const vec<Val>) -> *const wasm_val_vec_t { v as *const wasm_val_vec_t }

#[inline]
pub unsafe fn hide_val_vec_vec_Val_ref_89085(v: *mut vec<Val>) -> *mut wasm_val_vec_t { v as *mut wasm_val_vec_t }

#[inline]
pub unsafe fn hide_val_vec(v: *mut Val) -> *mut wasm_val_t { v as *mut wasm_val_t }

#[inline]
pub unsafe fn release_val_vec(v: *mut vec<Val>) -> wasm_val_vec_t {
    let v2 = wasm_val_vec_t { size: vec::<Val>::size(v), data: hide_val_vec(vec::<Val>::release(v)) };
    v2
}

#[inline]
pub unsafe fn reveal_val_vec(v: *mut wasm_val_t) -> *mut Val { v as *mut Val }

pub unsafe fn wasm_val_vec_delete(v: *mut wasm_val_vec_t) {
    {
        rt::temp!(t_1, vec<Val>);
        adopt_val_vec_wasm_val_vec_t_ptr_1b769(t_1.p(), v);
        t_1.live();
    }
}

pub unsafe fn wasm_val_vec_new_empty(out: *mut wasm_val_vec_t) { wasm_val_vec_new_uninitialized(out, 0); }

pub unsafe fn wasm_val_vec_new_uninitialized(out: *mut wasm_val_vec_t, size: usize) {
    {
        rt::temp!(t_1, vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(t_1.p(), size);
        *out = release_val_vec(t_1.live());
    }
}

const _: () = assert!(size_of::<wasm_val_t>() == size_of::<Val>(), "C/C++ incompatibility");

pub unsafe fn wasm_val_vec_new(out: *mut wasm_val_vec_t, size: usize, data: *const wasm_val_t) {
    let mut v2 = rt::room!(vec<Val>);
    vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<Val>::size(&raw const v2) {
        {
            rt::temp!(t_1, Val);
            adopt_val(t_1.p(), *data.add(i));
            let a_2 = t_1.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut v2, i), a_2);
        }
        i += 1;
    }
    *out = release_val_vec(&raw mut v2);
}

pub unsafe fn wasm_val_vec_copy(out: *mut wasm_val_vec_t, v: *const wasm_val_vec_t) {
    let mut v2 = rt::room!(vec<Val>);
    vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec::<Val>::size(&raw const v2) {
        {
            let val = rt::room!(wasm_val_t);
            wasm_val_copy((*v).data.add(i), &raw const val);
            {
                rt::temp!(t_1, Val);
                adopt_val(t_1.p(), val);
                let a_2 = t_1.live();
                Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut v2, i), a_2);
            }
        }
        i += 1;
    }
    *out = release_val_vec(&raw mut v2);
}

pub unsafe fn wasm_val_delete(v: *mut wasm_val_t) {
    if is_ref(reveal_valkind((*v).kind)) {
        &mut rt::scoped(adopt_ref(*(*v).of.ref_())).0 as *mut __Cr_unique_ptr_3dab3<Ref, destroyer>;
    }
}

pub unsafe fn wasm_val_copy(out: *mut wasm_val_t, v: *const wasm_val_t) {
    *out = *v;
    if is_ref(reveal_valkind((*v).kind)) {
        {
            rt::temp!(t_1, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            *(*out).of.ref_() = if !(*(*v).of.ref_()).is_null() {
                *t_1.p() = Ref::copy(*(*v).of.ref_() as *const Ref);
                release_ref(t_1.live())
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
pub unsafe fn adopt_frame(x: *mut wasm_frame_t) -> __Cr_unique_ptr_3dab3<Frame, destroyer> {
    //
    // Runtime Objects

    // Frames

    __Cr_unique_ptr_3dab3::<Frame, destroyer>::__Cr_new_T_192_d4ff1::<wasm_frame_t>(
        &mut rt::scoped(make_own::<wasm_frame_t>(x)).0,
    )
}

#[inline]
pub unsafe fn hide_frame(x: *mut Frame) -> *mut wasm_frame_t {
    //
    // Runtime Objects

    // Frames

    x as *mut wasm_frame_t
}

#[inline]
pub unsafe fn release_frame(x: *mut __Cr_unique_ptr_3dab3<Frame, destroyer>) -> *mut wasm_frame_t {
    //
    // Runtime Objects

    // Frames

    hide_frame(__Cr_unique_ptr_3dab3::<Frame, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_frame(x: *const wasm_frame_t) -> *const Frame {
    //
    // Runtime Objects

    // Frames

    x as *const Frame
}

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
pub unsafe fn adopt_frame_vec(ret: *mut vec_unique_ptr_Frame_destroyer, v: *mut wasm_frame_vec_t) {
    vec_unique_ptr_Frame_destroyer::adopt(ret, (*v).size, reveal_frame_vec((*v).data));
}

#[inline]
pub unsafe fn hide_frame_vec(v: *mut __Cr_unique_ptr_3dab3<Frame, destroyer>) -> *mut *mut wasm_frame_t {
    v as *mut *mut wasm_frame_t
}

#[inline]
pub unsafe fn release_frame_vec(v: *mut vec_unique_ptr_Frame_destroyer) -> wasm_frame_vec_t {
    let v2 = wasm_frame_vec_t {
        size: vec_unique_ptr_Frame_destroyer::size(v),
        data: hide_frame_vec(vec_unique_ptr_Frame_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_frame_vec(v: *mut *mut wasm_frame_t) -> *mut __Cr_unique_ptr_3dab3<Frame, destroyer> {
    v as *mut __Cr_unique_ptr_3dab3<Frame, destroyer>
}

pub unsafe fn wasm_frame_vec_copy(out: *mut wasm_frame_vec_t, v: *const wasm_frame_vec_t) {
    let mut v2 = rt::room!(vec_unique_ptr_Frame_destroyer);
    vec_unique_ptr_Frame_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_Frame_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<Frame, destroyer>);
            *t_2.p() = adopt_frame(wasm_frame_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<Frame, destroyer>::op_assign_unique_ptr_Frame_destroyer_ref(
                vec_unique_ptr_Frame_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_frame_vec(&raw mut v2);
}

pub unsafe fn wasm_frame_vec_delete(v: *mut wasm_frame_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_Frame_destroyer);
        adopt_frame_vec(t_1.p(), v);
        t_1.live();
    }
}

pub unsafe fn wasm_frame_vec_new(out: *mut wasm_frame_vec_t, size: usize, data: *const *mut wasm_frame_t) {
    let mut v2 = rt::room!(vec_unique_ptr_Frame_destroyer);
    vec_unique_ptr_Frame_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_Frame_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<Frame, destroyer>);
            *t_2.p() = adopt_frame(*data.add(i));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<Frame, destroyer>::op_assign_unique_ptr_Frame_destroyer_ref(
                vec_unique_ptr_Frame_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_frame_vec(&raw mut v2);
}

pub unsafe fn wasm_frame_vec_new_empty(out: *mut wasm_frame_vec_t) { wasm_frame_vec_new_uninitialized(out, 0); }

pub unsafe fn wasm_frame_vec_new_uninitialized(out: *mut wasm_frame_vec_t, size: usize) {
    {
        rt::temp!(t_1, vec_unique_ptr_Frame_destroyer);
        vec_unique_ptr_Frame_destroyer::wasm_make_uninitialized_usize_07c61(t_1.p(), size);
        *out = release_frame_vec(t_1.live());
    }
}

const _: () =
    assert!(size_of::<wasm_frame_vec_t>() == size_of::<vec_unique_ptr_Frame_destroyer>(), "C/C++ incompatibility");

pub unsafe fn wasm_frame_copy(frame: *const wasm_frame_t) -> *mut wasm_frame_t {
    release_frame(&mut rt::scoped(Frame::copy(frame as *const Frame)).0)
}

// Defined below along with wasm_instance_t.

pub unsafe fn wasm_frame_func_index(frame: *const wasm_frame_t) -> u32 { Frame::func_index(reveal_frame(frame)) }

pub unsafe fn wasm_frame_func_offset(frame: *const wasm_frame_t) -> usize { Frame::func_offset(reveal_frame(frame)) }

pub unsafe fn wasm_frame_module_offset(frame: *const wasm_frame_t) -> usize {
    Frame::module_offset(reveal_frame(frame))
}

// Traps

#[inline]
pub unsafe fn adopt_trap(x: *mut wasm_trap_t) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    // Traps

    __Cr_unique_ptr_3dab3::<Trap, destroyer>::__Cr_new_T_192_d4ff1::<wasm_trap_t>(
        &mut rt::scoped(make_own::<wasm_trap_t>(x)).0,
    )
}

#[inline]
pub unsafe fn hide_trap_Trap_ptr_78294(x: *const Trap) -> *const wasm_trap_t {
    // Traps

    x as *const wasm_trap_t
}

#[inline]
pub unsafe fn hide_trap_Trap_ptr_c7da4(x: *mut Trap) -> *mut wasm_trap_t {
    // Traps

    x as *mut wasm_trap_t
}

#[inline]
pub unsafe fn release_trap(x: *mut __Cr_unique_ptr_3dab3<Trap, destroyer>) -> *mut wasm_trap_t {
    // Traps

    hide_trap_Trap_ptr_c7da4(__Cr_unique_ptr_3dab3::<Trap, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_trap_wasm_trap_t_ptr_3dda1(x: *const wasm_trap_t) -> *const Trap {
    // Traps

    x as *const Trap
}

#[inline]
pub unsafe fn reveal_trap_wasm_trap_t_ptr_32eac(x: *mut wasm_trap_t) -> *mut Trap {
    // Traps

    x as *mut Trap
}

pub unsafe fn wasm_ref_as_trap(r: *mut wasm_ref_t) -> *mut wasm_trap_t {
    // Traps

    hide_trap_Trap_ptr_c7da4(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Trap)
}

pub unsafe fn wasm_ref_as_trap_const(r: *const wasm_ref_t) -> *const wasm_trap_t {
    // Traps

    hide_trap_Trap_ptr_78294(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Trap)
}

pub unsafe fn wasm_trap_as_ref(r: *mut wasm_trap_t) -> *mut wasm_ref_t {
    // Traps

    hide_ref_Ref_ptr_5b53c(reveal_trap_wasm_trap_t_ptr_32eac(r) as *mut Ref)
}

pub unsafe fn wasm_trap_as_ref_const(r: *const wasm_trap_t) -> *const wasm_ref_t {
    // Traps

    hide_ref_Ref_ptr_8274a(reveal_trap_wasm_trap_t_ptr_3dda1(r) as *const Ref)
}

pub unsafe fn wasm_trap_copy(t: *const wasm_trap_t) -> *mut wasm_trap_t {
    // Traps

    release_trap(&mut rt::scoped(Trap::copy(t as *const Trap)).0)
}

pub unsafe fn wasm_trap_delete(x: *mut wasm_trap_t) {
    // Traps

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_trap_get_host_info(r: *const wasm_trap_t) -> *mut rt::c_void {
    // Traps

    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_trap_same(t1: *const wasm_trap_t, t2: *const wasm_trap_t) -> bool {
    // Traps

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_trap_set_host_info(r: *mut wasm_trap_t, info: *mut rt::c_void) {
    // Traps

    Ref::set_host_info(r as *mut Ref, info, None);
}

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

pub unsafe fn wasm_trap_new(store: *mut wasm_store_t, message: *const wasm_byte_vec_t) -> *mut wasm_trap_t {
    let mut message_ = rt::room!(borrowed_vec_i8);
    borrow_byte_vec(&raw mut message_, message);
    let _message_ = rt::guard(&raw mut message_);
    release_trap(&mut rt::scoped(Trap::make(store as *mut Store, &raw const message_.it)).0)
}

pub unsafe fn wasm_trap_message(trap: *const wasm_trap_t, out: *mut wasm_byte_vec_t) {
    {
        rt::temp!(t_1, vec<i8>);
        Trap::message(t_1.p(), reveal_trap_wasm_trap_t_ptr_3dda1(trap));
        *out = release_byte_vec(t_1.live());
    }
}

pub unsafe fn wasm_trap_origin(trap: *const wasm_trap_t) -> *mut wasm_frame_t {
    release_frame(&mut rt::scoped(Trap::origin(reveal_trap_wasm_trap_t_ptr_3dda1(trap))).0)
}

pub unsafe fn wasm_trap_trace(trap: *const wasm_trap_t, out: *mut wasm_frame_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_Frame_destroyer);
        Trap::trace(t_1.p(), reveal_trap_wasm_trap_t_ptr_3dda1(trap));
        *out = release_frame_vec(t_1.live());
    }
}

// Foreign Objects

#[inline]
pub unsafe fn hide_foreign_Foreign_ptr_e36dd(x: *const Foreign) -> *const wasm_foreign_t {
    // Foreign Objects

    x as *const wasm_foreign_t
}

#[inline]
pub unsafe fn hide_foreign_Foreign_ptr_d2555(x: *mut Foreign) -> *mut wasm_foreign_t {
    // Foreign Objects

    x as *mut wasm_foreign_t
}

#[inline]
pub unsafe fn release_foreign(x: *mut __Cr_unique_ptr_3dab3<Foreign, destroyer>) -> *mut wasm_foreign_t {
    // Foreign Objects

    hide_foreign_Foreign_ptr_d2555(__Cr_unique_ptr_3dab3::<Foreign, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_foreign_wasm_foreign_t_ptr_65277(x: *const wasm_foreign_t) -> *const Foreign {
    // Foreign Objects

    x as *const Foreign
}

#[inline]
pub unsafe fn reveal_foreign_wasm_foreign_t_ptr_34123(x: *mut wasm_foreign_t) -> *mut Foreign {
    // Foreign Objects

    x as *mut Foreign
}

pub unsafe fn wasm_foreign_as_ref(r: *mut wasm_foreign_t) -> *mut wasm_ref_t {
    // Foreign Objects

    hide_ref_Ref_ptr_5b53c(reveal_foreign_wasm_foreign_t_ptr_34123(r) as *mut Ref)
}

pub unsafe fn wasm_foreign_as_ref_const(r: *const wasm_foreign_t) -> *const wasm_ref_t {
    // Foreign Objects

    hide_ref_Ref_ptr_8274a(reveal_foreign_wasm_foreign_t_ptr_65277(r) as *const Ref)
}

pub unsafe fn wasm_foreign_copy(t: *const wasm_foreign_t) -> *mut wasm_foreign_t {
    // Foreign Objects

    release_foreign(&mut rt::scoped(Foreign::copy(t as *const Foreign)).0)
}

pub unsafe fn wasm_foreign_delete(x: *mut wasm_foreign_t) {
    // Foreign Objects

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_foreign_get_host_info(r: *const wasm_foreign_t) -> *mut rt::c_void {
    // Foreign Objects

    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_foreign_same(t1: *const wasm_foreign_t, t2: *const wasm_foreign_t) -> bool {
    // Foreign Objects

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_foreign_set_host_info(r: *mut wasm_foreign_t, info: *mut rt::c_void) {
    // Foreign Objects

    Ref::set_host_info(r as *mut Ref, info, None);
}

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

pub unsafe fn wasm_ref_as_foreign(r: *mut wasm_ref_t) -> *mut wasm_foreign_t {
    // Foreign Objects

    hide_foreign_Foreign_ptr_d2555(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Foreign)
}

pub unsafe fn wasm_ref_as_foreign_const(r: *const wasm_ref_t) -> *const wasm_foreign_t {
    // Foreign Objects

    hide_foreign_Foreign_ptr_e36dd(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Foreign)
}

pub unsafe fn wasm_foreign_new(store: *mut wasm_store_t) -> *mut wasm_foreign_t {
    release_foreign(&mut rt::scoped(Foreign::make(store as *mut Store)).0)
}

// Modules

#[inline]
pub unsafe fn hide_module_Module_ptr_e3485(x: *const Module) -> *const wasm_module_t {
    // Modules

    x as *const wasm_module_t
}

#[inline]
pub unsafe fn hide_module_Module_ptr_19746(x: *mut Module) -> *mut wasm_module_t {
    // Modules

    x as *mut wasm_module_t
}

#[inline]
pub unsafe fn hide_shared_module(x: *mut Shared_Module) -> *mut wasm_shared_module_t {
    // Modules

    x as *mut wasm_shared_module_t
}

#[inline]
pub unsafe fn release_module(x: *mut __Cr_unique_ptr_3dab3<Module, destroyer>) -> *mut wasm_module_t {
    // Modules

    hide_module_Module_ptr_19746(__Cr_unique_ptr_3dab3::<Module, destroyer>::release(x))
}

#[inline]
pub unsafe fn release_shared_module(
    x: *mut __Cr_unique_ptr_3dab3<Shared_Module, destroyer>,
) -> *mut wasm_shared_module_t {
    // Modules

    hide_shared_module(__Cr_unique_ptr_3dab3::<Shared_Module, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_module_wasm_module_t_ptr_503d0(x: *const wasm_module_t) -> *const Module {
    // Modules

    x as *const Module
}

#[inline]
pub unsafe fn reveal_module_wasm_module_t_ptr_cb2d0(x: *mut wasm_module_t) -> *mut Module {
    // Modules

    x as *mut Module
}

pub unsafe fn wasm_module_as_ref(r: *mut wasm_module_t) -> *mut wasm_ref_t {
    // Modules

    hide_ref_Ref_ptr_5b53c(reveal_module_wasm_module_t_ptr_cb2d0(r) as *mut Ref)
}

pub unsafe fn wasm_module_as_ref_const(r: *const wasm_module_t) -> *const wasm_ref_t {
    // Modules

    hide_ref_Ref_ptr_8274a(reveal_module_wasm_module_t_ptr_503d0(r) as *const Ref)
}

pub unsafe fn wasm_module_copy(t: *const wasm_module_t) -> *mut wasm_module_t {
    // Modules

    release_module(&mut rt::scoped(Module::copy(t as *const Module)).0)
}

pub unsafe fn wasm_module_delete(x: *mut wasm_module_t) {
    // Modules

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_module_get_host_info(r: *const wasm_module_t) -> *mut rt::c_void {
    // Modules

    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_module_same(t1: *const wasm_module_t, t2: *const wasm_module_t) -> bool {
    // Modules

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_module_set_host_info(r: *mut wasm_module_t, info: *mut rt::c_void) {
    // Modules

    Ref::set_host_info(r as *mut Ref, info, None);
}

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

pub unsafe fn wasm_ref_as_module(r: *mut wasm_ref_t) -> *mut wasm_module_t {
    // Modules

    hide_module_Module_ptr_19746(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Module)
}

pub unsafe fn wasm_ref_as_module_const(r: *const wasm_ref_t) -> *const wasm_module_t {
    // Modules

    hide_module_Module_ptr_e3485(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Module)
}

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

pub unsafe fn wasm_module_validate(store: *mut wasm_store_t, binary: *const wasm_byte_vec_t) -> bool {
    let mut binary_ = rt::room!(borrowed_vec_i8);
    borrow_byte_vec(&raw mut binary_, binary);
    let _binary_ = rt::guard(&raw mut binary_);
    Module::validate(store as *mut Store, &raw const binary_.it)
}

pub unsafe fn wasm_module_new(store: *mut wasm_store_t, binary: *const wasm_byte_vec_t) -> *mut wasm_module_t {
    let mut binary_ = rt::room!(borrowed_vec_i8);
    borrow_byte_vec(&raw mut binary_, binary);
    let _binary_ = rt::guard(&raw mut binary_);
    release_module(&mut rt::scoped(Module::make(store as *mut Store, &raw const binary_.it)).0)
}

pub unsafe fn wasm_module_imports(module: *const wasm_module_t, out: *mut wasm_importtype_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_ImportType_destroyer);
        Module::imports(t_1.p(), reveal_module_wasm_module_t_ptr_503d0(module));
        *out = release_importtype_vec(t_1.live());
    }
}

pub unsafe fn wasm_module_exports(module: *const wasm_module_t, out: *mut wasm_exporttype_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_ExportType_destroyer);
        Module::exports(t_1.p(), reveal_module_wasm_module_t_ptr_503d0(module));
        *out = release_exporttype_vec(t_1.live());
    }
}

pub unsafe fn wasm_module_serialize(module: *const wasm_module_t, out: *mut wasm_byte_vec_t) {
    {
        rt::temp!(t_1, vec<i8>);
        Module::serialize(t_1.p(), reveal_module_wasm_module_t_ptr_503d0(module));
        *out = release_byte_vec(t_1.live());
    }
}

pub unsafe fn wasm_module_deserialize(store: *mut wasm_store_t, binary: *const wasm_byte_vec_t) -> *mut wasm_module_t {
    let mut binary_ = rt::room!(borrowed_vec_i8);
    borrow_byte_vec(&raw mut binary_, binary);
    let _binary_ = rt::guard(&raw mut binary_);
    release_module(&mut rt::scoped(Module::deserialize(store as *mut Store, &raw const binary_.it)).0)
}

// Modules

pub unsafe fn wasm_module_share(module: *const wasm_module_t) -> *mut wasm_shared_module_t {
    release_shared_module(&mut rt::scoped(Module::share(reveal_module_wasm_module_t_ptr_503d0(module))).0)
}

// Modules

pub unsafe fn wasm_module_obtain(store: *mut wasm_store_t, shared: *const wasm_shared_module_t) -> *mut wasm_module_t {
    release_module(&mut rt::scoped(Module::obtain(store as *mut Store, shared as *const Shared_Module)).0)
}

// Function Instances

#[inline]
pub unsafe fn hide_func_Func_ptr_cc795(x: *const Func) -> *const wasm_func_t {
    // Function Instances

    x as *const wasm_func_t
}

#[inline]
pub unsafe fn hide_func_Func_ptr_1146d(x: *mut Func) -> *mut wasm_func_t {
    // Function Instances

    x as *mut wasm_func_t
}

#[inline]
pub unsafe fn release_func(x: *mut __Cr_unique_ptr_3dab3<Func, destroyer>) -> *mut wasm_func_t {
    // Function Instances

    hide_func_Func_ptr_1146d(__Cr_unique_ptr_3dab3::<Func, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_func_wasm_func_t_ptr_d287f(x: *const wasm_func_t) -> *const Func {
    // Function Instances

    x as *const Func
}

#[inline]
pub unsafe fn reveal_func_wasm_func_t_ptr_efc90(x: *mut wasm_func_t) -> *mut Func {
    // Function Instances

    x as *mut Func
}

pub unsafe fn wasm_func_as_ref(r: *mut wasm_func_t) -> *mut wasm_ref_t {
    // Function Instances

    hide_ref_Ref_ptr_5b53c(reveal_func_wasm_func_t_ptr_efc90(r) as *mut Ref)
}

pub unsafe fn wasm_func_as_ref_const(r: *const wasm_func_t) -> *const wasm_ref_t {
    // Function Instances

    hide_ref_Ref_ptr_8274a(reveal_func_wasm_func_t_ptr_d287f(r) as *const Ref)
}

pub unsafe fn wasm_func_copy(t: *const wasm_func_t) -> *mut wasm_func_t {
    // Function Instances

    release_func(&mut rt::scoped(Func::copy(t as *const Func)).0)
}

pub unsafe fn wasm_func_delete(x: *mut wasm_func_t) {
    // Function Instances

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_func_get_host_info(r: *const wasm_func_t) -> *mut rt::c_void {
    // Function Instances

    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_func_same(t1: *const wasm_func_t, t2: *const wasm_func_t) -> bool {
    // Function Instances

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_func_set_host_info(r: *mut wasm_func_t, info: *mut rt::c_void) {
    // Function Instances

    Ref::set_host_info(r as *mut Ref, info, None);
}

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

pub unsafe fn wasm_ref_as_func(r: *mut wasm_ref_t) -> *mut wasm_func_t {
    // Function Instances

    hide_func_Func_ptr_1146d(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Func)
}

pub unsafe fn wasm_ref_as_func_const(r: *const wasm_ref_t) -> *const wasm_func_t {
    // Function Instances

    hide_func_Func_ptr_cc795(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Func)
}

pub unsafe fn wasm_callback(
    env: *mut rt::c_void,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    let f: Option<unsafe fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t> =
        rt::fn_from_address(env as usize);
    adopt_trap(rt::known(f)(hide_val_vec_vec_Val_ref_3494d(args), hide_val_vec_vec_Val_ref_89085(results)))
}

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
) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    let t = env as *mut wasm_callback_env_t;
    adopt_trap(rt::known((*t).callback)(
        (*t).env,
        hide_val_vec_vec_Val_ref_3494d(args),
        hide_val_vec_vec_Val_ref_89085(results),
    ))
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

pub unsafe fn wasm_func_new(
    store: *mut wasm_store_t,
    type_: *const wasm_functype_t,
    callback: Option<unsafe fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
) -> *mut wasm_func_t {
    release_func(
        &mut rt::scoped(Func::make_void_ptr(
            store as *mut Store,
            type_ as *const FuncType,
            Some(wasm_callback),
            rt::fn_address(callback) as *mut rt::c_void,
            None,
        ))
        .0,
    )
}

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
        &mut rt::scoped(Func::make_void_ptr(
            store as *mut Store,
            type_ as *const FuncType,
            Some(wasm_callback_with_env),
            env2 as *mut rt::c_void,
            Some(wasm_callback_env_finalizer),
        ))
        .0,
    )
}

pub unsafe fn wasm_func_type(func: *const wasm_func_t) -> *mut wasm_functype_t {
    release_functype(&mut rt::scoped(Func::type_(func as *const Func)).0)
}

pub unsafe fn wasm_func_param_arity(func: *const wasm_func_t) -> usize { Func::param_arity(func as *const Func) }

pub unsafe fn wasm_func_result_arity(func: *const wasm_func_t) -> usize { Func::result_arity(func as *const Func) }

pub unsafe fn wasm_func_call(
    func: *const wasm_func_t,
    args: *const wasm_val_vec_t,
    results: *mut wasm_val_vec_t,
) -> *mut wasm_trap_t {
    let mut v8_results = rt::room!(vec<Val>);
    adopt_val_vec_wasm_val_vec_t_ptr_1b769(&raw mut v8_results, results);
    let _v8_results = rt::guard(&raw mut v8_results);
    let ret_: *mut wasm_trap_t = {
        rt::temp!(t_1, vec<Val>);
        rt::temp!(t_2, __Cr_unique_ptr_3dab3<Trap, destroyer>);
        adopt_val_vec_wasm_val_vec_t_ptr_96b83(t_1.p(), args);
        *t_2.p() = Func::call(func as *const Func, t_1.live(), &raw mut v8_results);
        release_trap(t_2.live())
    };
    *results = release_val_vec(&raw mut v8_results);
    ret_
}

// Global Instances

#[inline]
pub unsafe fn hide_global_Global_ptr_fb2c5(x: *const Global) -> *const wasm_global_t {
    // Global Instances

    x as *const wasm_global_t
}

#[inline]
pub unsafe fn hide_global_Global_ptr_4f953(x: *mut Global) -> *mut wasm_global_t {
    // Global Instances

    x as *mut wasm_global_t
}

#[inline]
pub unsafe fn release_global(x: *mut __Cr_unique_ptr_3dab3<Global, destroyer>) -> *mut wasm_global_t {
    // Global Instances

    hide_global_Global_ptr_4f953(__Cr_unique_ptr_3dab3::<Global, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_global_wasm_global_t_ptr_ca999(x: *const wasm_global_t) -> *const Global {
    // Global Instances

    x as *const Global
}

#[inline]
pub unsafe fn reveal_global_wasm_global_t_ptr_0dc85(x: *mut wasm_global_t) -> *mut Global {
    // Global Instances

    x as *mut Global
}

pub unsafe fn wasm_global_as_ref(r: *mut wasm_global_t) -> *mut wasm_ref_t {
    // Global Instances

    hide_ref_Ref_ptr_5b53c(reveal_global_wasm_global_t_ptr_0dc85(r) as *mut Ref)
}

pub unsafe fn wasm_global_as_ref_const(r: *const wasm_global_t) -> *const wasm_ref_t {
    // Global Instances

    hide_ref_Ref_ptr_8274a(reveal_global_wasm_global_t_ptr_ca999(r) as *const Ref)
}

pub unsafe fn wasm_global_copy(t: *const wasm_global_t) -> *mut wasm_global_t {
    // Global Instances

    release_global(&mut rt::scoped(Global::copy(t as *const Global)).0)
}

pub unsafe fn wasm_global_delete(x: *mut wasm_global_t) {
    // Global Instances

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_global_get_host_info(r: *const wasm_global_t) -> *mut rt::c_void {
    // Global Instances

    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_global_same(t1: *const wasm_global_t, t2: *const wasm_global_t) -> bool {
    // Global Instances

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_global_set_host_info(r: *mut wasm_global_t, info: *mut rt::c_void) {
    // Global Instances

    Ref::set_host_info(r as *mut Ref, info, None);
}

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

pub unsafe fn wasm_ref_as_global(r: *mut wasm_ref_t) -> *mut wasm_global_t {
    // Global Instances

    hide_global_Global_ptr_4f953(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Global)
}

pub unsafe fn wasm_ref_as_global_const(r: *const wasm_ref_t) -> *const wasm_global_t {
    // Global Instances

    hide_global_Global_ptr_fb2c5(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Global)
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

pub unsafe fn wasm_global_type(global: *const wasm_global_t) -> *mut wasm_globaltype_t {
    release_globaltype(&mut rt::scoped(Global::type_(global as *const Global)).0)
}

pub unsafe fn wasm_global_get(global: *const wasm_global_t, out: *mut wasm_val_t) {
    {
        rt::temp!(t_1, Val);
        Global::get(t_1.p(), global as *const Global);
        *out = release_val(t_1.live());
    }
}

pub unsafe fn wasm_global_set(global: *mut wasm_global_t, val: *const wasm_val_t) {
    let mut val_ = rt::room!(borrowed_val);
    borrow_val(&raw mut val_, val);
    let _val_ = rt::guard(&raw mut val_);
    Global::set(global as *mut Global, &raw const val_.it);
}

// Table Instances

#[inline]
pub unsafe fn hide_table_Table_ptr_22003(x: *const Table) -> *const wasm_table_t {
    // Table Instances

    x as *const wasm_table_t
}

#[inline]
pub unsafe fn hide_table_Table_ptr_7f1e4(x: *mut Table) -> *mut wasm_table_t {
    // Table Instances

    x as *mut wasm_table_t
}

#[inline]
pub unsafe fn release_table(x: *mut __Cr_unique_ptr_3dab3<Table, destroyer>) -> *mut wasm_table_t {
    // Table Instances

    hide_table_Table_ptr_7f1e4(__Cr_unique_ptr_3dab3::<Table, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_table_wasm_table_t_ptr_20c4e(x: *const wasm_table_t) -> *const Table {
    // Table Instances

    x as *const Table
}

#[inline]
pub unsafe fn reveal_table_wasm_table_t_ptr_62ff2(x: *mut wasm_table_t) -> *mut Table {
    // Table Instances

    x as *mut Table
}

pub unsafe fn wasm_ref_as_table(r: *mut wasm_ref_t) -> *mut wasm_table_t {
    // Table Instances

    hide_table_Table_ptr_7f1e4(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Table)
}

pub unsafe fn wasm_ref_as_table_const(r: *const wasm_ref_t) -> *const wasm_table_t {
    // Table Instances

    hide_table_Table_ptr_22003(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Table)
}

pub unsafe fn wasm_table_as_ref(r: *mut wasm_table_t) -> *mut wasm_ref_t {
    // Table Instances

    hide_ref_Ref_ptr_5b53c(reveal_table_wasm_table_t_ptr_62ff2(r) as *mut Ref)
}

pub unsafe fn wasm_table_as_ref_const(r: *const wasm_table_t) -> *const wasm_ref_t {
    // Table Instances

    hide_ref_Ref_ptr_8274a(reveal_table_wasm_table_t_ptr_20c4e(r) as *const Ref)
}

pub unsafe fn wasm_table_copy(t: *const wasm_table_t) -> *mut wasm_table_t {
    // Table Instances

    release_table(&mut rt::scoped(Table::copy(t as *const Table)).0)
}

pub unsafe fn wasm_table_delete(x: *mut wasm_table_t) {
    // Table Instances

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_table_get_host_info(r: *const wasm_table_t) -> *mut rt::c_void {
    // Table Instances

    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_table_same(t1: *const wasm_table_t, t2: *const wasm_table_t) -> bool {
    // Table Instances

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_table_set_host_info(r: *mut wasm_table_t, info: *mut rt::c_void) {
    // Table Instances

    Ref::set_host_info(r as *mut Ref, info, None);
}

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

pub unsafe fn wasm_table_new(
    store: *mut wasm_store_t,
    type_: *const wasm_tabletype_t,
    ref_: *mut wasm_ref_t,
) -> *mut wasm_table_t {
    release_table(&mut rt::scoped(Table::make(store as *mut Store, type_ as *const TableType, ref_ as *const Ref)).0)
}

pub unsafe fn wasm_table_type(table: *const wasm_table_t) -> *mut wasm_tabletype_t {
    release_tabletype(&mut rt::scoped(Table::type_(table as *const Table)).0)
}

pub unsafe fn wasm_table_get(table: *const wasm_table_t, index: u32) -> *mut wasm_ref_t {
    release_ref(&mut rt::scoped(Table::get(table as *const Table, index)).0)
}

pub unsafe fn wasm_table_set(table: *mut wasm_table_t, index: u32, ref_: *mut wasm_ref_t) -> bool {
    Table::set(table as *mut Table, index, ref_ as *const Ref)
}

pub unsafe fn wasm_table_size(table: *const wasm_table_t) -> u32 { Table::size(table as *const Table) }

pub unsafe fn wasm_table_grow(table: *mut wasm_table_t, delta: u32, ref_: *mut wasm_ref_t) -> bool {
    Table::grow(table as *mut Table, delta, ref_ as *const Ref)
}

// Memory Instances

#[inline]
pub unsafe fn hide_memory_Memory_ptr_a6bba(x: *const Memory) -> *const wasm_memory_t {
    // Memory Instances

    x as *const wasm_memory_t
}

#[inline]
pub unsafe fn hide_memory_Memory_ptr_7885d(x: *mut Memory) -> *mut wasm_memory_t {
    // Memory Instances

    x as *mut wasm_memory_t
}

#[inline]
pub unsafe fn release_memory(x: *mut __Cr_unique_ptr_3dab3<Memory, destroyer>) -> *mut wasm_memory_t {
    // Memory Instances

    hide_memory_Memory_ptr_7885d(__Cr_unique_ptr_3dab3::<Memory, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_memory_wasm_memory_t_ptr_01f64(x: *const wasm_memory_t) -> *const Memory {
    // Memory Instances

    x as *const Memory
}

#[inline]
pub unsafe fn reveal_memory_wasm_memory_t_ptr_261d0(x: *mut wasm_memory_t) -> *mut Memory {
    // Memory Instances

    x as *mut Memory
}

pub unsafe fn wasm_memory_as_ref(r: *mut wasm_memory_t) -> *mut wasm_ref_t {
    // Memory Instances

    hide_ref_Ref_ptr_5b53c(reveal_memory_wasm_memory_t_ptr_261d0(r) as *mut Ref)
}

pub unsafe fn wasm_memory_as_ref_const(r: *const wasm_memory_t) -> *const wasm_ref_t {
    // Memory Instances

    hide_ref_Ref_ptr_8274a(reveal_memory_wasm_memory_t_ptr_01f64(r) as *const Ref)
}

pub unsafe fn wasm_memory_copy(t: *const wasm_memory_t) -> *mut wasm_memory_t {
    // Memory Instances

    release_memory(&mut rt::scoped(Memory::copy(t as *const Memory)).0)
}

pub unsafe fn wasm_memory_delete(x: *mut wasm_memory_t) {
    // Memory Instances

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_memory_get_host_info(r: *const wasm_memory_t) -> *mut rt::c_void {
    // Memory Instances

    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_memory_same(t1: *const wasm_memory_t, t2: *const wasm_memory_t) -> bool {
    // Memory Instances

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_memory_set_host_info(r: *mut wasm_memory_t, info: *mut rt::c_void) {
    // Memory Instances

    Ref::set_host_info(r as *mut Ref, info, None);
}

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

pub unsafe fn wasm_ref_as_memory(r: *mut wasm_ref_t) -> *mut wasm_memory_t {
    // Memory Instances

    hide_memory_Memory_ptr_7885d(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Memory)
}

pub unsafe fn wasm_ref_as_memory_const(r: *const wasm_ref_t) -> *const wasm_memory_t {
    // Memory Instances

    hide_memory_Memory_ptr_a6bba(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Memory)
}

pub unsafe fn wasm_memory_new(store: *mut wasm_store_t, type_: *const wasm_memorytype_t) -> *mut wasm_memory_t {
    release_memory(&mut rt::scoped(Memory::make(store as *mut Store, type_ as *const MemoryType)).0)
}

pub unsafe fn wasm_memory_type(memory: *const wasm_memory_t) -> *mut wasm_memorytype_t {
    release_memorytype(&mut rt::scoped(Memory::type_(memory as *const Memory)).0)
}

pub unsafe fn wasm_memory_data(memory: *mut wasm_memory_t) -> *mut i8 { Memory::data(memory as *const Memory) }

pub unsafe fn wasm_memory_data_size(memory: *const wasm_memory_t) -> usize {
    Memory::data_size(memory as *const Memory)
}

pub unsafe fn wasm_memory_size(memory: *const wasm_memory_t) -> u32 { Memory::size(memory as *const Memory) }

pub unsafe fn wasm_memory_grow(memory: *mut wasm_memory_t, delta: u32) -> bool {
    Memory::grow(memory as *mut Memory, delta)
}

// Externals

#[inline]
pub unsafe fn adopt_extern(x: *mut wasm_extern_t) -> __Cr_unique_ptr_3dab3<Extern, destroyer> {
    // Externals

    __Cr_unique_ptr_3dab3::<Extern, destroyer>::__Cr_new_T_192_d4ff1::<wasm_extern_t>(
        &mut rt::scoped(make_own::<wasm_extern_t>(x)).0,
    )
}

#[inline]
pub unsafe fn hide_extern_Extern_ptr_3fe80(x: *const Extern) -> *const wasm_extern_t {
    // Externals

    x as *const wasm_extern_t
}

#[inline]
pub unsafe fn hide_extern_Extern_ptr_27ebb(x: *mut Extern) -> *mut wasm_extern_t {
    // Externals

    x as *mut wasm_extern_t
}

#[inline]
pub unsafe fn release_extern(x: *mut __Cr_unique_ptr_3dab3<Extern, destroyer>) -> *mut wasm_extern_t {
    // Externals

    hide_extern_Extern_ptr_27ebb(__Cr_unique_ptr_3dab3::<Extern, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_extern_wasm_extern_t_ptr_26f70(x: *const wasm_extern_t) -> *const Extern {
    // Externals

    x as *const Extern
}

#[inline]
pub unsafe fn reveal_extern_wasm_extern_t_ptr_c06d4(x: *mut wasm_extern_t) -> *mut Extern {
    // Externals

    x as *mut Extern
}

pub unsafe fn wasm_extern_as_ref(r: *mut wasm_extern_t) -> *mut wasm_ref_t {
    // Externals

    hide_ref_Ref_ptr_5b53c(reveal_extern_wasm_extern_t_ptr_c06d4(r) as *mut Ref)
}

pub unsafe fn wasm_extern_as_ref_const(r: *const wasm_extern_t) -> *const wasm_ref_t {
    // Externals

    hide_ref_Ref_ptr_8274a(reveal_extern_wasm_extern_t_ptr_26f70(r) as *const Ref)
}

pub unsafe fn wasm_extern_copy(t: *const wasm_extern_t) -> *mut wasm_extern_t {
    // Externals

    release_extern(&mut rt::scoped(Extern::copy(t as *const Extern)).0)
}

pub unsafe fn wasm_extern_delete(x: *mut wasm_extern_t) {
    // Externals

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_extern_get_host_info(r: *const wasm_extern_t) -> *mut rt::c_void {
    // Externals

    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_extern_same(t1: *const wasm_extern_t, t2: *const wasm_extern_t) -> bool {
    // Externals

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_extern_set_host_info(r: *mut wasm_extern_t, info: *mut rt::c_void) {
    // Externals

    Ref::set_host_info(r as *mut Ref, info, None);
}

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

pub unsafe fn wasm_ref_as_extern(r: *mut wasm_ref_t) -> *mut wasm_extern_t {
    // Externals

    hide_extern_Extern_ptr_27ebb(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Extern)
}

pub unsafe fn wasm_ref_as_extern_const(r: *const wasm_ref_t) -> *const wasm_extern_t {
    // Externals

    hide_extern_Extern_ptr_3fe80(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Extern)
}

#[inline]
pub unsafe fn adopt_extern_vec(ret: *mut vec_unique_ptr_Extern_destroyer, v: *mut wasm_extern_vec_t) {
    vec_unique_ptr_Extern_destroyer::adopt(ret, (*v).size, reveal_extern_vec((*v).data));
}

#[inline]
pub unsafe fn hide_extern_vec(v: *mut __Cr_unique_ptr_3dab3<Extern, destroyer>) -> *mut *mut wasm_extern_t {
    v as *mut *mut wasm_extern_t
}

#[inline]
pub unsafe fn release_extern_vec(v: *mut vec_unique_ptr_Extern_destroyer) -> wasm_extern_vec_t {
    let v2 = wasm_extern_vec_t {
        size: vec_unique_ptr_Extern_destroyer::size(v),
        data: hide_extern_vec(vec_unique_ptr_Extern_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_extern_vec(v: *mut *mut wasm_extern_t) -> *mut __Cr_unique_ptr_3dab3<Extern, destroyer> {
    v as *mut __Cr_unique_ptr_3dab3<Extern, destroyer>
}

pub unsafe fn wasm_extern_vec_copy(out: *mut wasm_extern_vec_t, v: *const wasm_extern_vec_t) {
    let mut v2 = rt::room!(vec_unique_ptr_Extern_destroyer);
    vec_unique_ptr_Extern_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_Extern_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<Extern, destroyer>);
            *t_2.p() = adopt_extern(wasm_extern_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<Extern, destroyer>::op_assign_unique_ptr_Extern_destroyer_ref(
                vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_extern_vec(&raw mut v2);
}

pub unsafe fn wasm_extern_vec_delete(v: *mut wasm_extern_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_Extern_destroyer);
        adopt_extern_vec(t_1.p(), v);
        t_1.live();
    }
}

pub unsafe fn wasm_extern_vec_new(out: *mut wasm_extern_vec_t, size: usize, data: *const *mut wasm_extern_t) {
    let mut v2 = rt::room!(vec_unique_ptr_Extern_destroyer);
    vec_unique_ptr_Extern_destroyer::wasm_make_uninitialized_usize_07c61(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_Extern_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<Extern, destroyer>);
            *t_2.p() = adopt_extern(*data.add(i));
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<Extern, destroyer>::op_assign_unique_ptr_Extern_destroyer_ref(
                vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_9cb95(&raw mut v2, i),
                a_1,
            );
        }
        i += 1;
    }
    *out = release_extern_vec(&raw mut v2);
}

pub unsafe fn wasm_extern_vec_new_empty(out: *mut wasm_extern_vec_t) { wasm_extern_vec_new_uninitialized(out, 0); }

pub unsafe fn wasm_extern_vec_new_uninitialized(out: *mut wasm_extern_vec_t, size: usize) {
    {
        rt::temp!(t_1, vec_unique_ptr_Extern_destroyer);
        vec_unique_ptr_Extern_destroyer::wasm_make_uninitialized_usize_07c61(t_1.p(), size);
        *out = release_extern_vec(t_1.live());
    }
}

const _: () =
    assert!(size_of::<wasm_extern_vec_t>() == size_of::<vec_unique_ptr_Extern_destroyer>(), "C/C++ incompatibility");

pub unsafe fn wasm_extern_kind(external: *const wasm_extern_t) -> u8 {
    hide_externkind(Extern::kind(external as *const Extern))
}

pub unsafe fn wasm_extern_type(external: *const wasm_extern_t) -> *mut wasm_externtype_t {
    release_externtype(&mut rt::scoped(Extern::type_(external as *const Extern)).0)
}

pub unsafe fn wasm_func_as_extern(func: *mut wasm_func_t) -> *mut wasm_extern_t {
    hide_extern_Extern_ptr_27ebb(reveal_func_wasm_func_t_ptr_efc90(func) as *mut Extern)
}

pub unsafe fn wasm_global_as_extern(global: *mut wasm_global_t) -> *mut wasm_extern_t {
    hide_extern_Extern_ptr_27ebb(reveal_global_wasm_global_t_ptr_0dc85(global) as *mut Extern)
}

pub unsafe fn wasm_table_as_extern(table: *mut wasm_table_t) -> *mut wasm_extern_t {
    hide_extern_Extern_ptr_27ebb(reveal_table_wasm_table_t_ptr_62ff2(table) as *mut Extern)
}

pub unsafe fn wasm_memory_as_extern(memory: *mut wasm_memory_t) -> *mut wasm_extern_t {
    hide_extern_Extern_ptr_27ebb(reveal_memory_wasm_memory_t_ptr_261d0(memory) as *mut Extern)
}

pub unsafe fn wasm_func_as_extern_const(func: *const wasm_func_t) -> *const wasm_extern_t {
    hide_extern_Extern_ptr_3fe80(reveal_func_wasm_func_t_ptr_d287f(func) as *const Extern)
}

pub unsafe fn wasm_global_as_extern_const(global: *const wasm_global_t) -> *const wasm_extern_t {
    hide_extern_Extern_ptr_3fe80(reveal_global_wasm_global_t_ptr_ca999(global) as *const Extern)
}

pub unsafe fn wasm_table_as_extern_const(table: *const wasm_table_t) -> *const wasm_extern_t {
    hide_extern_Extern_ptr_3fe80(reveal_table_wasm_table_t_ptr_20c4e(table) as *const Extern)
}

pub unsafe fn wasm_memory_as_extern_const(memory: *const wasm_memory_t) -> *const wasm_extern_t {
    hide_extern_Extern_ptr_3fe80(reveal_memory_wasm_memory_t_ptr_01f64(memory) as *const Extern)
}

pub unsafe fn wasm_extern_as_func(external: *mut wasm_extern_t) -> *mut wasm_func_t {
    hide_func_Func_ptr_1146d(Extern::func(external as *mut Extern))
}

pub unsafe fn wasm_extern_as_global(external: *mut wasm_extern_t) -> *mut wasm_global_t {
    hide_global_Global_ptr_4f953(Extern::global(external as *mut Extern))
}

pub unsafe fn wasm_extern_as_table(external: *mut wasm_extern_t) -> *mut wasm_table_t {
    hide_table_Table_ptr_7f1e4(Extern::table(external as *mut Extern))
}

pub unsafe fn wasm_extern_as_memory(external: *mut wasm_extern_t) -> *mut wasm_memory_t {
    hide_memory_Memory_ptr_7885d(Extern::memory(external as *mut Extern))
}

pub unsafe fn wasm_extern_as_func_const(external: *const wasm_extern_t) -> *const wasm_func_t {
    hide_func_Func_ptr_cc795(Extern::func_const(external as *const Extern))
}

pub unsafe fn wasm_extern_as_global_const(external: *const wasm_extern_t) -> *const wasm_global_t {
    hide_global_Global_ptr_fb2c5(Extern::global_const(external as *const Extern))
}

pub unsafe fn wasm_extern_as_table_const(external: *const wasm_extern_t) -> *const wasm_table_t {
    hide_table_Table_ptr_22003(Extern::table_const(external as *const Extern))
}

pub unsafe fn wasm_extern_as_memory_const(external: *const wasm_extern_t) -> *const wasm_memory_t {
    hide_memory_Memory_ptr_a6bba(Extern::memory_const(external as *const Extern))
}

// Module Instances

#[inline]
pub unsafe fn hide_instance_Instance_ptr_f62de(x: *const Instance) -> *const wasm_instance_t {
    // Module Instances

    x as *const wasm_instance_t
}

#[inline]
pub unsafe fn hide_instance_Instance_ptr_97bd9(x: *mut Instance) -> *mut wasm_instance_t {
    // Module Instances

    x as *mut wasm_instance_t
}

#[inline]
pub unsafe fn release_instance(x: *mut __Cr_unique_ptr_3dab3<Instance, destroyer>) -> *mut wasm_instance_t {
    // Module Instances

    hide_instance_Instance_ptr_97bd9(__Cr_unique_ptr_3dab3::<Instance, destroyer>::release(x))
}

#[inline]
pub unsafe fn reveal_instance_wasm_instance_t_ptr_af779(x: *const wasm_instance_t) -> *const Instance {
    // Module Instances

    x as *const Instance
}

#[inline]
pub unsafe fn reveal_instance_wasm_instance_t_ptr_4ef52(x: *mut wasm_instance_t) -> *mut Instance {
    // Module Instances

    x as *mut Instance
}

pub unsafe fn wasm_instance_as_ref(r: *mut wasm_instance_t) -> *mut wasm_ref_t {
    // Module Instances

    hide_ref_Ref_ptr_5b53c(reveal_instance_wasm_instance_t_ptr_4ef52(r) as *mut Ref)
}

pub unsafe fn wasm_instance_as_ref_const(r: *const wasm_instance_t) -> *const wasm_ref_t {
    // Module Instances

    hide_ref_Ref_ptr_8274a(reveal_instance_wasm_instance_t_ptr_af779(r) as *const Ref)
}

pub unsafe fn wasm_instance_copy(t: *const wasm_instance_t) -> *mut wasm_instance_t {
    // Module Instances

    release_instance(&mut rt::scoped(Instance::copy(t as *const Instance)).0)
}

pub unsafe fn wasm_instance_delete(x: *mut wasm_instance_t) {
    // Module Instances

    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_instance_get_host_info(r: *const wasm_instance_t) -> *mut rt::c_void {
    // Module Instances

    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_instance_same(t1: *const wasm_instance_t, t2: *const wasm_instance_t) -> bool {
    // Module Instances

    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_instance_set_host_info(r: *mut wasm_instance_t, info: *mut rt::c_void) {
    // Module Instances

    Ref::set_host_info(r as *mut Ref, info, None);
}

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

pub unsafe fn wasm_ref_as_instance(r: *mut wasm_ref_t) -> *mut wasm_instance_t {
    // Module Instances

    hide_instance_Instance_ptr_97bd9(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Instance)
}

pub unsafe fn wasm_ref_as_instance_const(r: *const wasm_ref_t) -> *const wasm_instance_t {
    // Module Instances

    hide_instance_Instance_ptr_f62de(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Instance)
}

pub unsafe fn wasm_instance_new(
    store: *mut wasm_store_t,
    module: *const wasm_module_t,
    imports: *const wasm_extern_vec_t,
    trap: *mut *mut wasm_trap_t,
) -> *mut wasm_instance_t {
    let mut error = __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_157();
    let _error = rt::guard(&raw mut error);
    let mut size: usize = 0;
    if !(*imports).data.is_null() && (*imports).size > 0 {
        size = (*imports).size;
    }
    let mut v8_imports = rt::room!(vec<*mut Extern>);
    vec::<*mut Extern>::wasm_make_uninitialized_usize_5e58d(&raw mut v8_imports, size);
    let _v8_imports = rt::guard(&raw mut v8_imports);
    let mut i: usize = 0;
    while i < vec::<*mut Extern>::size(&raw const v8_imports) {
        *vec::<*mut Extern>::wasm_op_index_usize_4846b(&raw mut v8_imports, i) =
            reveal_extern_wasm_extern_t_ptr_c06d4(*(*imports).data.add(i));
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
        *trap = hide_trap_Trap_ptr_c7da4(__Cr_unique_ptr_3dab3::<Trap, destroyer>::release(&raw mut error));
    }
    instance
}

pub unsafe fn wasm_instance_exports(instance: *const wasm_instance_t, out: *mut wasm_extern_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_Extern_destroyer);
        Instance::exports(t_1.p(), instance as *const Instance);
        *out = release_extern_vec(t_1.live());
    }
}

pub unsafe fn wasm_frame_instance(frame: *const wasm_frame_t) -> *mut wasm_instance_t {
    hide_instance_Instance_ptr_97bd9(Frame::instance(reveal_frame(frame)))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreImpl {
    pub create_params_: Isolate_CreateParams,
    pub isolate_: *mut crate::include::v8_isolate::Isolate,
    pub context_: Eternal<Context>,
    pub host_info_map_: Handle<JSWeakMap>,
}

impl StoreImpl {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut crate::include::v8_isolate::Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ as *mut Isolate }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Local<Context> {
        Eternal::<Context>::Get(&raw const (*this).context_, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Isolate_CreateParams::ctor(&raw mut (*this).create_params_);
        (*this).isolate_ = std::ptr::null_mut::<crate::include::v8_isolate::Isolate>();
        (*this).context_ = Eternal::<Context>::new();
        (*this).host_info_map_ = Handle::<JSWeakMap>::new();
    }
}
