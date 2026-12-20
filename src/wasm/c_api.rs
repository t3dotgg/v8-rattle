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
use crate::include::libplatform::libplatform::{idle_task_support, in_process_stack_dumping, priority_mode};
use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_debug::StackTrace;
use crate::include::v8_initialization::V8;
use crate::include::v8_internal::{ManagedTypeId, kNullAddress, managed_type_id};
use crate::include::v8_isolate::{Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{Local_Context, MaybeLocal_ObjectTemplate, MaybeLocal_Value};
use crate::include::v8_maybe::{Maybe_bool, Nothing_ShouldThrow};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::__ostream::basic_ostream::op_shl_char_traits_i8_i8_ptr;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::memory::{
    ReadUnalignedValue_f32, ReadUnalignedValue_f64, ReadUnalignedValue_i32, ReadUnalignedValue_isize,
    ReadUnalignedValue_usize, WriteUnalignedValue_f32, WriteUnalignedValue_f64, WriteUnalignedValue_i32,
    WriteUnalignedValue_isize, WriteUnalignedValue_usize,
};
use crate::src::base::numerics::safe_conversions::checked_cast_i32_CheckOnFailure_usize;
use crate::src::base::strong_alias::{SafeHeapObjectSize, SharedFlag};
use crate::src::base::unique_array::{UniqueArray_const_u8, UniqueArray_u8, UniqueCopyOf_u8};
use crate::src::base::vector::{VectorOf_const_u8, Vector_const_u8, Vector_u8};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::signature::{FunctionSig, Signature_CanonicalValueType};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{allocation_type, kMaxUInt32, kMaxUInt32_, new_js_object_type, store_origin};
use crate::src::common::ptr_compr::PtrComprCageAccessScope;
use crate::src::compiler::wasm_compiler::CompileCWasmEntry;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_TracingController_f7ec3,
};
use crate::src::copies::lib::__vector::vector::{
    vector_ValueType, vector_WasmExport, vector_WasmFunction, vector_WasmGlobal, vector_WasmImport, vector_WasmMemory,
    vector_WasmTable,
};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::{MessageHandler, MessageLocation};
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandleVector_Object, DirectHandle_CallSiteInfo, DirectHandle_Code, DirectHandle_CppGCManagedBase,
    DirectHandle_FixedArray, DirectHandle_JSAny, DirectHandle_JSFunction, DirectHandle_JSMessageObject,
    DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_JSWeakCollection, DirectHandle_Name,
    DirectHandle_Object, DirectHandle_String_, DirectHandle_WasmDispatchTable, DirectHandle_WasmExportedFunctionData,
    DirectHandle_WasmGlobalObject, DirectHandle_WasmInstanceObject, DirectHandle_WasmMemoryObject,
    DirectHandle_WasmModuleObject, DirectHandle_WasmTableObject, DirectHandle_WasmTrustedInstanceData, HandleScope,
    Handle_JSReceiver, Handle_JSWeakMap, direct_handle_Object, direct_handle_WasmInstanceObject,
    direct_handle_WasmInternalFunction_Tagged_WasmInternalFunction,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSReceiver, MaybeDirectHandle_Map, MaybeDirectHandle_Union_ByteArray_FixedArray,
    MaybeHandle_Object,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::libplatform::default_platform::{NewDefaultPlatform, NewSingleThreadedDefaultPlatform};
use crate::src::objects::backing_store::{BackingStore, grow_mode};
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{
    Cast_CallSiteInfo_Object_Tagged, Cast_EphemeronHashTable_Object_Tagged, Cast_JSFunction_JSReceiver_Handle,
    Cast_JSObject_JSObject_Tagged, Cast_JSObject_Object_Handle, Cast_JSReceiver_Object_DirectHandle,
    Cast_WasmFuncRef_Object_Tagged, Cast_WasmGlobalObject_256b, Cast_WasmMemoryObject_a17e, Cast_WasmTableObject_f679,
    Cast_ac58, Is_WasmImportData_Object, TrustedCast_WasmImportData_Object_Tagged, TrustedCast_WasmImportData_c2ed,
};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::ObjectHashTableBase_9f5f;
use crate::src::objects::heap_object::{
    IsJSReceiver, IsWasmFuncRef, IsWasmGlobalObject_Tagged_HeapObject, IsWasmMemoryObject_Tagged_HeapObject,
    IsWasmTableObject_Tagged_HeapObject,
};
use crate::src::objects::js_collection::JSWeakCollection;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::managed::{CppGCManaged_BackingStore_Ptr, CppGCManaged_NativeModule_Ptr};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsNull, IsTerminationException, IsTheHole, IsWasmNull};
use crate::src::objects::property_details::NONE;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_Context, Tagged_JSReceiver, Tagged_Object, Tagged_Union_JSReceiver_Undefined, Tagged_WasmCapiFunctionData,
};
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
use crate::src::wasm::wasm_module::{
    AddressType, GetWasmFunctionOffset, WasmExport, WasmGlobal, WasmImport, WasmMemory, WasmModule, WasmTable,
    WireBytesRef, address_type,
};
use crate::src::wasm::wasm_objects::{
    WasmCapiFunction, WasmCapiFunctionData, WasmDispatchTableForImports, WasmExportedFunctionData,
    WasmExternalFunction, WasmFuncRef, WasmFunctionData, WasmGlobalObject, WasmImportData, WasmInstanceObject,
    WasmInternalFunction, WasmMemoryObject, WasmModuleObject, WasmTableObject, WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_serialization::{DeserializeNativeModule, WasmSerializer};
use crate::test_::common::copies::include::v8_persistent_handle::Eternal_Context;
use crate::test_::common::copies::lib::__memory::shared_ptr::{
    make_shared_FuncData_2bcc, make_shared_ManagedData_6e50, shared_ptr_FuncData,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    unique_ptr_Config_destroyer, unique_ptr_Engine_destroyer, unique_ptr_ExportType_destroyer,
    unique_ptr_ExternType_destroyer, unique_ptr_Extern_destroyer, unique_ptr_Foreign_destroyer,
    unique_ptr_Frame_destroyer, unique_ptr_FuncType_destroyer, unique_ptr_Func_destroyer,
    unique_ptr_GlobalType_destroyer, unique_ptr_Global_destroyer, unique_ptr_ImportType_destroyer,
    unique_ptr_Instance_destroyer, unique_ptr_MemoryType_destroyer, unique_ptr_Memory_destroyer,
    unique_ptr_Module_destroyer, unique_ptr_Ref_destroyer, unique_ptr_Shared_Module_destroyer,
    unique_ptr_StoreImpl_destroyer, unique_ptr_Store_destroyer, unique_ptr_TableType_destroyer,
    unique_ptr_Table_destroyer, unique_ptr_Trap_destroyer, unique_ptr_ValType_destroyer,
};
use crate::test_::common::copies::src::handles::handles::DirectHandle_CppGCManaged_FuncData;
use crate::test_::common::copies::src::objects::casting::{
    Cast_0b2e, Cast_0faa, Cast_6816, Cast_7fed, Cast_JSFunction_61d8, Cast_JSReceiver_JSObject_Handle,
    Cast_JSReceiver_JSReceiver_Handle, Cast_Object_Null_Tagged, Cast_Object_WasmNull_Tagged,
    Cast_WasmCapiFunction_85a2, Cast_WasmGlobalObject_da10, Cast_WasmMemoryObject_a62f, Cast_WasmModuleObject_c917,
    Cast_WasmTableObject_d73a, Cast_b14c, Cast_fc3d, SbxCast_0230, TryCast_a155,
};
use crate::test_::common::copies::src::objects::managed::{
    CppGCManaged_FuncData, CppGCManaged_FuncData_Ptr, CppGCManaged_ManagedData,
};
use crate::third_party::wasm_api::wasm::{
    Config, Engine, ExportType, Extern, ExternKind, ExternType, Foreign, Frame, Func, FuncType, Global, GlobalType,
    ImportType, Instance, Limits, Memory, MemoryType, Module, Mutability, Name, Ref, Shared_Module, Store, Table,
    TableType, Trap, Val, ValKind, ValType, extern_kind, is_ref, make_own_Engine, make_own_Extern, make_own_Foreign,
    make_own_Func, make_own_Global, make_own_Instance, make_own_Memory, make_own_Module, make_own_Ref,
    make_own_Shared_Module, make_own_Store, make_own_StoreImpl, make_own_Table, make_own_Trap, make_own_wasm_config_t,
    make_own_wasm_exporttype_t, make_own_wasm_extern_t, make_own_wasm_externtype_t, make_own_wasm_frame_t,
    make_own_wasm_functype_t, make_own_wasm_globaltype_t, make_own_wasm_importtype_t, make_own_wasm_memorytype_t,
    make_own_wasm_ref_t, make_own_wasm_tabletype_t, make_own_wasm_trap_t, make_own_wasm_valtype_t, mutability,
    val_kind, vec_Extern_ptr, vec_Val, vec_unique_ptr_ExportType_destroyer, vec_unique_ptr_ExternType_destroyer,
    vec_unique_ptr_Extern_destroyer, vec_unique_ptr_Frame_destroyer, vec_unique_ptr_FuncType_destroyer,
    vec_unique_ptr_GlobalType_destroyer, vec_unique_ptr_ImportType_destroyer, vec_unique_ptr_MemoryType_destroyer,
    vec_unique_ptr_TableType_destroyer, vec_unique_ptr_ValType_destroyer, wasm_byte_vec_t, wasm_exporttype_vec_t,
    wasm_extern_vec_t, wasm_externtype_vec_t, wasm_frame_vec_t, wasm_functype_vec_t, wasm_globaltype_vec_t,
    wasm_importtype_vec_t, wasm_limits_t, wasm_memorytype_vec_t, wasm_tabletype_vec_t, wasm_val_t, wasm_val_t_Union,
    wasm_val_vec_t, wasm_valtype_vec_t,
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
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn GetNameFromWireBytes(ret: *mut Name, ref_: WireBytesRef, wire_bytes: Vector_const_u8) {
    if ref_.length() == 0 {
        Name::make(ret);
        return;
    }
    Name::make_uninitialized(ret, ref_.length() as usize);
    let _name = rt::guard(ret);
    rt::memcpy(
        Name::get(ret) as *mut rt::c_void,
        wire_bytes.begin().offset(ref_.offset() as isize) as *const rt::c_void,
        ref_.length() as usize,
    );
    _name.forget();
}

pub unsafe fn FunctionSigToFuncType(sig: *const FunctionSig) -> unique_ptr_FuncType_destroyer {
    let param_count = FunctionSig::parameter_count(sig);
    let mut params = rt::room!(vec_unique_ptr_ValType_destroyer);
    vec_unique_ptr_ValType_destroyer::make_uninitialized(&raw mut params, param_count);
    let _params = rt::guard(&raw mut params);
    for i in 0..param_count {
        {
            rt::temp!(t_2, unique_ptr_ValType_destroyer);
            *t_2.p() = ValType::make(V8ValueTypeToWasm_ValueType(FunctionSig::GetParam(sig, i)));
            let a_1 = t_2.live();
            unique_ptr_ValType_destroyer::op_assign(vec_unique_ptr_ValType_destroyer::op_index(&raw mut params, i), a_1)
        };
    }
    let return_count = FunctionSig::return_count(sig);
    let mut results = rt::room!(vec_unique_ptr_ValType_destroyer);
    vec_unique_ptr_ValType_destroyer::make_uninitialized(&raw mut results, return_count);
    let _results = rt::guard(&raw mut results);
    for i in 0..return_count {
        {
            rt::temp!(t_4, unique_ptr_ValType_destroyer);
            *t_4.p() = ValType::make(V8ValueTypeToWasm_ValueType(FunctionSig::GetReturn(sig, i)));
            let a_3 = t_4.live();
            unique_ptr_ValType_destroyer::op_assign(
                vec_unique_ptr_ValType_destroyer::op_index(&raw mut results, i),
                a_3,
            )
        };
    }
    FuncType::make(&raw mut params, &raw mut results)
}

pub unsafe fn GetImportExportType(
    module: *const WasmModule,
    kind: ImportExportKindCode,
    index: u32,
) -> unique_ptr_ExternType_destroyer {
    match kind {
        kExternalFunction | kExternalExactFunction => {
            return unique_ptr_ExternType_destroyer::new_FuncType_destroyer_void_void(
                &mut rt::scoped(FunctionSigToFuncType(
                    (*vector_WasmFunction::op_index_const(&raw const (*module).functions, index as usize)).sig,
                ))
                .0,
            );
        }
        kExternalTable => {
            let table: *const WasmTable = vector_WasmTable::op_index_const(&raw const (*module).tables, index as usize);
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
            return unique_ptr_ExternType_destroyer::new_TableType_destroyer_void_void(
                &mut rt::scoped(TableType::make(&raw mut elem, limits)).0,
            );
        }
        kExternalMemory => {
            let memory: *const WasmMemory =
                vector_WasmMemory::op_index_const(&raw const (*module).memories, index as usize);
            let limits = Limits::new(
                (*memory).initial_pages,
                if (*memory).has_maximum_pages {
                    checked_cast_i32_CheckOnFailure_usize((*memory).maximum_pages)
                } else {
                    -1i32
                } as u32,
            );
            return unique_ptr_ExternType_destroyer::new_MemoryType_destroyer_void_void(
                &mut rt::scoped(MemoryType::make(limits)).0,
            );
        }
        kExternalGlobal => {
            let global: *const WasmGlobal =
                vector_WasmGlobal::op_index_const(&raw const (*module).globals, index as usize);
            let mut content = ValType::make(V8ValueTypeToWasm_ValueType((*global).type_));
            let _content = rt::guard(&raw mut content);
            let mutability: Mutability = if (*global).mutability { mutability::VAR } else { mutability::CONST };
            return unique_ptr_ExternType_destroyer::new_GlobalType_destroyer_void_void(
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

pub unsafe fn ignore_MaybeHandle_Object(p1: MaybeHandle_Object) {}

pub unsafe fn impl__Config(x: *mut Config) -> *mut ConfigImpl { x as *mut ConfigImpl }

pub unsafe fn impl__Engine(x: *mut Engine) -> *mut EngineImpl { x as *mut EngineImpl }

pub unsafe fn impl__ExportType(x: *mut ExportType) -> *mut ExportTypeImpl { x as *mut ExportTypeImpl }

pub unsafe fn impl__Extern(x: *mut Extern) -> *mut RefImpl_Extern_JSReceiver { x as *mut RefImpl_Extern_JSReceiver }

pub unsafe fn impl__ExternType(x: *mut ExternType) -> *mut ExternTypeImpl { x as *mut ExternTypeImpl }

pub unsafe fn impl__Foreign(x: *mut Foreign) -> *mut RefImpl_Foreign_JSReceiver { x as *mut RefImpl_Foreign_JSReceiver }

pub unsafe fn impl__Frame(x: *mut Frame) -> *mut FrameImpl { x as *mut FrameImpl }

pub unsafe fn impl__Func(x: *mut Func) -> *mut RefImpl_Func_JSFunction { x as *mut RefImpl_Func_JSFunction }

pub unsafe fn impl__FuncType(x: *mut FuncType) -> *mut FuncTypeImpl { x as *mut FuncTypeImpl }

pub unsafe fn impl__Global(x: *mut Global) -> *mut RefImpl_Global_WasmGlobalObject {
    x as *mut RefImpl_Global_WasmGlobalObject
}

pub unsafe fn impl__GlobalType(x: *mut GlobalType) -> *mut GlobalTypeImpl { x as *mut GlobalTypeImpl }

pub unsafe fn impl__ImportType(x: *mut ImportType) -> *mut ImportTypeImpl { x as *mut ImportTypeImpl }

pub unsafe fn impl__Instance(x: *mut Instance) -> *mut RefImpl_Instance_WasmInstanceObject {
    x as *mut RefImpl_Instance_WasmInstanceObject
}

pub unsafe fn impl__Memory(x: *mut Memory) -> *mut RefImpl_Memory_WasmMemoryObject {
    x as *mut RefImpl_Memory_WasmMemoryObject
}

pub unsafe fn impl__MemoryType(x: *mut MemoryType) -> *mut MemoryTypeImpl { x as *mut MemoryTypeImpl }

pub unsafe fn impl__Module(x: *mut Module) -> *mut RefImpl_Module_WasmModuleObject {
    x as *mut RefImpl_Module_WasmModuleObject
}

pub unsafe fn impl__Ref(x: *mut Ref) -> *mut RefImpl_Ref_JSReceiver { x as *mut RefImpl_Ref_JSReceiver }

pub unsafe fn impl__Shared_Module(x: *mut Shared_Module) -> *mut Name { x as *mut Name }

pub unsafe fn impl__Store(x: *mut Store) -> *mut StoreImpl { x as *mut StoreImpl }

pub unsafe fn impl__Table(x: *mut Table) -> *mut RefImpl_Table_WasmTableObject {
    x as *mut RefImpl_Table_WasmTableObject
}

pub unsafe fn impl__TableType(x: *mut TableType) -> *mut TableTypeImpl { x as *mut TableTypeImpl }

pub unsafe fn impl__Trap(x: *mut Trap) -> *mut RefImpl_Trap_JSReceiver { x as *mut RefImpl_Trap_JSReceiver }

pub unsafe fn impl__ExportType_256(x: *const ExportType) -> *const ExportTypeImpl { x as *const ExportTypeImpl }

pub unsafe fn impl__Extern_256(x: *const Extern) -> *const RefImpl_Extern_JSReceiver {
    x as *const RefImpl_Extern_JSReceiver
}

pub unsafe fn impl__ExternType_256(x: *const ExternType) -> *const ExternTypeImpl { x as *const ExternTypeImpl }

pub unsafe fn impl__Foreign_256(x: *const Foreign) -> *const RefImpl_Foreign_JSReceiver {
    x as *const RefImpl_Foreign_JSReceiver
}

pub unsafe fn impl__Frame_256(x: *const Frame) -> *const FrameImpl { x as *const FrameImpl }

pub unsafe fn impl__Func_256(x: *const Func) -> *const RefImpl_Func_JSFunction { x as *const RefImpl_Func_JSFunction }

pub unsafe fn impl__FuncType_256(x: *const FuncType) -> *const FuncTypeImpl { x as *const FuncTypeImpl }

pub unsafe fn impl__Global_256(x: *const Global) -> *const RefImpl_Global_WasmGlobalObject {
    x as *const RefImpl_Global_WasmGlobalObject
}

pub unsafe fn impl__GlobalType_256(x: *const GlobalType) -> *const GlobalTypeImpl { x as *const GlobalTypeImpl }

pub unsafe fn impl__ImportType_256(x: *const ImportType) -> *const ImportTypeImpl { x as *const ImportTypeImpl }

pub unsafe fn impl__Instance_256(x: *const Instance) -> *const RefImpl_Instance_WasmInstanceObject {
    x as *const RefImpl_Instance_WasmInstanceObject
}

pub unsafe fn impl__Memory_256(x: *const Memory) -> *const RefImpl_Memory_WasmMemoryObject {
    x as *const RefImpl_Memory_WasmMemoryObject
}

pub unsafe fn impl__MemoryType_256(x: *const MemoryType) -> *const MemoryTypeImpl { x as *const MemoryTypeImpl }

pub unsafe fn impl__Module_256(x: *const Module) -> *const RefImpl_Module_WasmModuleObject {
    x as *const RefImpl_Module_WasmModuleObject
}

pub unsafe fn impl__Ref_256(x: *const Ref) -> *const RefImpl_Ref_JSReceiver { x as *const RefImpl_Ref_JSReceiver }

pub unsafe fn impl__Shared_Module_256(x: *const Shared_Module) -> *const Name { x as *const Name }

pub unsafe fn impl__Table_256(x: *const Table) -> *const RefImpl_Table_WasmTableObject {
    x as *const RefImpl_Table_WasmTableObject
}

pub unsafe fn impl__TableType_256(x: *const TableType) -> *const TableTypeImpl { x as *const TableTypeImpl }

pub unsafe fn impl__Trap_256(x: *const Trap) -> *const RefImpl_Trap_JSReceiver { x as *const RefImpl_Trap_JSReceiver }

pub unsafe fn impl__ValType(x: *const ValType) -> *const ValTypeImpl { x as *const ValTypeImpl }

pub unsafe fn seal_Config(x: *mut ConfigImpl) -> *mut Config { x as *mut Config }

pub unsafe fn seal_Engine(x: *mut EngineImpl) -> *mut Engine { x as *mut Engine }

pub unsafe fn seal_ExportType(x: *mut ExportTypeImpl) -> *mut ExportType { x as *mut ExportType }

pub unsafe fn seal_Extern(x: *mut RefImpl_Extern_JSReceiver) -> *mut Extern { x as *mut Extern }

pub unsafe fn seal_Foreign(x: *mut RefImpl_Foreign_JSReceiver) -> *mut Foreign { x as *mut Foreign }

pub unsafe fn seal_Frame(x: *mut FrameImpl) -> *mut Frame { x as *mut Frame }

pub unsafe fn seal_Func(x: *mut RefImpl_Func_JSFunction) -> *mut Func { x as *mut Func }

pub unsafe fn seal_FuncType(x: *mut FuncTypeImpl) -> *mut FuncType { x as *mut FuncType }

pub unsafe fn seal_Global(x: *mut RefImpl_Global_WasmGlobalObject) -> *mut Global { x as *mut Global }

pub unsafe fn seal_GlobalType(x: *mut GlobalTypeImpl) -> *mut GlobalType { x as *mut GlobalType }

pub unsafe fn seal_ImportType(x: *mut ImportTypeImpl) -> *mut ImportType { x as *mut ImportType }

pub unsafe fn seal_Instance(x: *mut RefImpl_Instance_WasmInstanceObject) -> *mut Instance { x as *mut Instance }

pub unsafe fn seal_Memory(x: *mut RefImpl_Memory_WasmMemoryObject) -> *mut Memory { x as *mut Memory }

pub unsafe fn seal_MemoryType(x: *mut MemoryTypeImpl) -> *mut MemoryType { x as *mut MemoryType }

pub unsafe fn seal_Module(x: *mut RefImpl_Module_WasmModuleObject) -> *mut Module { x as *mut Module }

pub unsafe fn seal_Ref(x: *mut RefImpl_Ref_JSReceiver) -> *mut Ref { x as *mut Ref }

pub unsafe fn seal_Shared_Module(x: *mut Name) -> *mut Shared_Module { x as *mut Shared_Module }

pub unsafe fn seal_Store(x: *mut StoreImpl) -> *mut Store { x as *mut Store }

pub unsafe fn seal_Table(x: *mut RefImpl_Table_WasmTableObject) -> *mut Table { x as *mut Table }

pub unsafe fn seal_TableType(x: *mut TableTypeImpl) -> *mut TableType { x as *mut TableType }

pub unsafe fn seal_Trap(x: *mut RefImpl_Trap_JSReceiver) -> *mut Trap { x as *mut Trap }

pub unsafe fn seal_ValType(x: *mut ValTypeImpl) -> *mut ValType { x as *mut ValType }

pub unsafe fn seal_FuncType_266(x: *const FuncTypeImpl) -> *const FuncType { x as *const FuncType }

pub unsafe fn seal_GlobalType_266(x: *const GlobalTypeImpl) -> *const GlobalType { x as *const GlobalType }

pub unsafe fn seal_MemoryType_266(x: *const MemoryTypeImpl) -> *const MemoryType { x as *const MemoryType }

pub unsafe fn seal_TableType_266(x: *const TableTypeImpl) -> *const TableType { x as *const TableType }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConfigImpl {
    pub _empty: u8,
}

impl Config {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__Config(this);
        if !p_1.is_null() {
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn make() -> unique_ptr_Config_destroyer {
        unique_ptr_Config_destroyer::new_destroyer_0(seal_Config(
            rt::operator_new_nothrow(size_of::<ConfigImpl>()) as *mut ConfigImpl
        ))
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
        let this = Self { platform: __Cr_unique_ptr_Platform_41566::new_default_delete_Platform_0() };
        *EngineImpl_created.p() = true;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        V8::Dispose();
        V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::dtor(&raw mut (*this).platform);
    }
}

pub static EngineImpl_created: rt::Global<bool> = rt::Global::new(false);

impl Engine {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__Engine(this);
        if !p_1.is_null() {
            EngineImpl::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn make(config: *mut unique_ptr_Config_destroyer) -> unique_ptr_Engine_destroyer {
        let engine: *mut EngineImpl = rt::operator_new_nothrow(size_of::<EngineImpl>()) as *mut EngineImpl;
        if !engine.is_null() {
            *engine = EngineImpl::new();
        }
        if engine.is_null() {
            return unique_ptr_Engine_destroyer::new_destroyer_0();
        }
        __Cr_unique_ptr_Platform_41566::op_assign(
            &raw mut (*engine).platform,
            &mut rt::scoped(if (*v8_flags.p()).single_threaded.to_bool() {
                NewSingleThreadedDefaultPlatform(
                    idle_task_support::kDisabled,
                    in_process_stack_dumping::kDisabled,
                    __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
                )
            } else {
                NewDefaultPlatform(
                    (*v8_flags.p()).wasm_capi_thread_pool_size.to_i32(),
                    idle_task_support::kDisabled,
                    in_process_stack_dumping::kDisabled,
                    __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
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
        make_own_Engine(seal_Engine(engine))
    }
}

// This should be called somewhat regularly, especially on potentially hot
// sections of pure C++ execution. To achieve that, we call it on API entry
// points that heap-allocate but don't call into generated code.
// For example, finalization of incremental marking is relying on it.
pub unsafe fn CheckAndHandleInterrupts(isolate: *mut Isolate) {
    let mut check = StackLimitCheck::new(isolate);
    if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
        StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect);
    }
}

impl StoreImpl {
    pub unsafe fn destroy(this: *mut Self) {
        if !this.is_null() {
            Self::dtor(this);
            rt::operator_delete(this as *mut rt::c_void);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
            Context::Exit(Local_Context::op_arrow(&Self::context(this)));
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
        object: DirectHandle_Object,
        mut info: *mut rt::c_void,
        mut finalizer: Option<unsafe fn(*mut rt::c_void)>,
    ) {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(Self::isolate(this)));
        let _scope = rt::scoped(HandleScope::new(Self::i_isolate(this)));
        // Ideally we would specify the total size kept alive by {info} here,
        // but all we get from the embedder is a {void*}, so our best estimate
        // is the size of the metadata.
        let estimated_size: usize = size_of::<ManagedData>();
        let wrapper = DirectHandle_Object::new_CppGCManaged_ManagedData(CppGCManaged_ManagedData::Create(
            Self::i_isolate(this),
            estimated_size,
            make_shared_ManagedData_6e50(&raw mut info, &raw mut finalizer),
            allocation_type::kYoung,
        ));
        let hash: i32 = Object::GetOrCreateHash(object.op_deref(), Self::i_isolate(this)).value();
        JSWeakCollection::Set(
            DirectHandle_JSWeakCollection::new_JSWeakMap((*this).host_info_map_),
            object,
            wrapper,
            hash,
        );
    }

    pub unsafe fn GetHostInfo(
        this: *mut Self,
        key: DirectHandle_Object,
        no_gc: *const DisallowGarbageCollection,
    ) -> *mut rt::c_void {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(Self::isolate(this)));
        let raw = ObjectHashTableBase_9f5f::Lookup(
            Cast_EphemeronHashTable_Object_Tagged(
                JSWeakCollection::table((*this).host_info_map_.op_arrow().op_arrow() as *const JSWeakCollection),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut ObjectHashTableBase_9f5f,
            key,
        );
        if IsTheHole(raw) {
            return std::ptr::null_mut::<rt::c_void>();
        }
        (*CppGCManaged_ManagedData::raw(Cast_0b2e(raw, SourceLocation::CurrentIfDebug()).op_arrow(), *no_gc)).info
    }
}

impl Store {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__Store(this);
        if !p_1.is_null() {
            StoreImpl::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn make(p1: *mut Engine) -> unique_ptr_Store_destroyer {
        let p_1 = rt::operator_new_nothrow(size_of::<StoreImpl>()) as *mut StoreImpl;
        if !p_1.is_null() {
            *p_1 = rt::zeroed!(StoreImpl);
            StoreImpl::ctor(p_1);
        }
        let mut store = make_own_StoreImpl(p_1);
        let _store = rt::guard(&raw mut store);
        if !store.to_bool() {
            return unique_ptr_Store_destroyer::new_destroyer_0();
        }
        // Create isolate.
        (*store.op_arrow()).create_params_.array_buffer_allocator = ArrayBuffer_Allocator::NewDefaultAllocator();
        let isolate = crate::include::v8_isolate::Isolate::New(&raw const (*store.op_arrow()).create_params_);
        if isolate.is_null() {
            return unique_ptr_Store_destroyer::new_destroyer_0();
        }
        (*store.op_arrow()).isolate_ = isolate;
        crate::include::v8_isolate::Isolate::SetData(isolate, 0, store.get() as *mut rt::c_void);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
            let _handle_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
            // Create context.
            let context = Context::New(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new(),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            if context.base.base.IsEmpty() {
                return unique_ptr_Store_destroyer::new_destroyer_0();
            }
            Context::Enter(Local_Context::op_arrow(&raw const context));
            {
                let mut t_2 = rt::room!(Eternal_Context);
                Eternal_Context::ctor_Context(&raw mut t_2, isolate, context);
                (*store.op_arrow()).context_ = t_2;
            }
            // Create weak map for Refs with host info.
            let i_isolate = isolate as *mut Isolate;
            (*store.op_arrow()).host_info_map_ = GlobalHandles::Create_JSWeakMap(
                Isolate::global_handles(i_isolate),
                Factory::NewJSWeakMap(Isolate::factory(i_isolate)).op_deref(),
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
        make_own_Store(seal_Store(unique_ptr_StoreImpl_destroyer::release(&raw mut store)))
    }
}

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

    pub unsafe fn make(k: ValKind) -> unique_ptr_ValType_destroyer {
        let mut valtype = std::ptr::null_mut::<ValTypeImpl>();
        match k {
            val_kind::I32 => {
                valtype = *valtype_i32.p();
            }
            val_kind::I64 => {
                valtype = *valtype_i64.p();
            }
            val_kind::F32 => {
                valtype = *valtype_f32.p();
            }
            val_kind::F64 => {
                valtype = *valtype_f64.p();
            }
            val_kind::EXTERNREF => {
                valtype = *valtype_externref.p();
            }
            val_kind::FUNCREF => {
                valtype = *valtype_funcref.p();
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        unique_ptr_ValType_destroyer::new_destroyer_0_ValType_ptr(seal_ValType(valtype))
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_ValType_destroyer { Self::make(Self::kind(this)) }

    pub unsafe fn kind(this: *const Self) -> ValKind { (*impl__ValType(this)).kind }
}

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
        let p_1 = impl__ExternType(this);
        if !p_1.is_null() {
            ((**(p_1 as *const *const ExternTypeImpl_vtable)).delete)(p_1);
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_ExternType_destroyer {
        match Self::kind(this) {
            extern_kind::FUNC => {
                return unique_ptr_ExternType_destroyer::new_FuncType_destroyer_void_void(
                    &mut rt::scoped(FuncType::copy(Self::func_const(this))).0,
                );
            }
            extern_kind::GLOBAL => {
                return unique_ptr_ExternType_destroyer::new_GlobalType_destroyer_void_void(
                    &mut rt::scoped(GlobalType::copy(Self::global_const(this))).0,
                );
            }
            extern_kind::TABLE => {
                return unique_ptr_ExternType_destroyer::new_TableType_destroyer_void_void(
                    &mut rt::scoped(TableType::copy(Self::table_const(this))).0,
                );
            }
            extern_kind::MEMORY => {
                return unique_ptr_ExternType_destroyer::new_MemoryType_destroyer_void_void(
                    &mut rt::scoped(MemoryType::copy(Self::memory_const(this))).0,
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn kind(this: *const Self) -> ExternKind { (*impl__ExternType_256(this)).kind }
}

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
        vec_unique_ptr_ValType_destroyer::dtor(&raw mut (*this).results);
        vec_unique_ptr_ValType_destroyer::dtor(&raw mut (*this).params);
        ExternTypeImpl::dtor(this as *mut ExternTypeImpl);
    }

    #[inline]
    pub unsafe fn new(
        params: *mut vec_unique_ptr_ValType_destroyer,
        results: *mut vec_unique_ptr_ValType_destroyer,
    ) -> Self {
        let mut this = Self {
            base: ExternTypeImpl::new(extern_kind::FUNC),
            params: vec_unique_ptr_ValType_destroyer::new_vec_unique_ptr_ValType_destroyer_ref(params),
            results: vec_unique_ptr_ValType_destroyer::new_vec_unique_ptr_ValType_destroyer_ref(results),
        };
        this.base.vptr = &raw const FuncTypeImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl FuncType {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__FuncType(this);
        if !p_1.is_null() {
            ((**(p_1 as *const *const FuncTypeImpl_vtable)).delete)(p_1);
        }
    }

    pub unsafe fn make(
        params: *mut vec_unique_ptr_ValType_destroyer,
        results: *mut vec_unique_ptr_ValType_destroyer,
    ) -> unique_ptr_FuncType_destroyer {
        if vec_unique_ptr_ValType_destroyer::to_bool(params) && vec_unique_ptr_ValType_destroyer::to_bool(results) {
            let p_1 = rt::operator_new_nothrow(size_of::<FuncTypeImpl>()) as *mut FuncTypeImpl;
            if !p_1.is_null() {
                *p_1 = FuncTypeImpl::new(params, results);
            }
            unique_ptr_FuncType_destroyer::new_destroyer_0_FuncType_ptr(seal_FuncType(p_1))
        } else {
            unique_ptr_FuncType_destroyer::new_destroyer_0()
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_FuncType_destroyer {
        rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
        rt::temp!(t_2, vec_unique_ptr_ValType_destroyer);
        vec_unique_ptr_ValType_destroyer::deep_copy(t_1.p(), Self::params(this));
        Self::make(t_1.live(), {
            vec_unique_ptr_ValType_destroyer::deep_copy(t_2.p(), Self::results(this));
            t_2.live()
        })
    }

    pub unsafe fn params(this: *const Self) -> *const vec_unique_ptr_ValType_destroyer {
        &raw const (*impl__FuncType_256(this)).params
    }

    pub unsafe fn results(this: *const Self) -> *const vec_unique_ptr_ValType_destroyer {
        &raw const (*impl__FuncType_256(this)).results
    }
}

impl ExternType {
    pub unsafe fn func(this: *mut Self) -> *mut FuncType {
        if Self::kind(this) == extern_kind::FUNC {
            seal_FuncType(impl__ExternType(this) as *mut FuncTypeImpl)
        } else {
            std::ptr::null_mut::<FuncType>()
        }
    }

    pub unsafe fn func_const(this: *const Self) -> *const FuncType {
        if Self::kind(this) == extern_kind::FUNC {
            seal_FuncType_266(impl__ExternType_256(this) as *const FuncTypeImpl)
        } else {
            std::ptr::null::<FuncType>()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalTypeImpl {
    pub base: ExternTypeImpl,
    pub content: unique_ptr_ValType_destroyer,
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
    pub unsafe fn new(content: *mut unique_ptr_ValType_destroyer, mutability: Mutability) -> Self {
        let mut this = Self {
            base: ExternTypeImpl::new(extern_kind::GLOBAL),
            content: unique_ptr_ValType_destroyer::new(content),
            mutability,
        };
        this.base.vptr = &raw const GlobalTypeImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const GlobalTypeImpl_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_ValType_destroyer::dtor(&raw mut (*this).content);
        ExternTypeImpl::dtor(this as *mut ExternTypeImpl);
    }
}

impl GlobalType {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__GlobalType(this);
        if !p_1.is_null() {
            ((**(p_1 as *const *const GlobalTypeImpl_vtable)).delete)(p_1);
        }
    }

    pub unsafe fn make(
        content: *mut unique_ptr_ValType_destroyer,
        mutability: Mutability,
    ) -> unique_ptr_GlobalType_destroyer {
        if (*content).to_bool() {
            let p_1 = rt::operator_new_nothrow(size_of::<GlobalTypeImpl>()) as *mut GlobalTypeImpl;
            if !p_1.is_null() {
                *p_1 = GlobalTypeImpl::new(content, mutability);
            }
            unique_ptr_GlobalType_destroyer::new_destroyer_0_GlobalType_ptr(seal_GlobalType(p_1))
        } else {
            unique_ptr_GlobalType_destroyer::new_destroyer_0()
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_GlobalType_destroyer {
        Self::make(&mut rt::scoped(ValType::copy(Self::content(this))).0, Self::mutability(this))
    }

    pub unsafe fn content(this: *const Self) -> *const ValType { (*impl__GlobalType_256(this)).content.get() }

    pub unsafe fn mutability(this: *const Self) -> Mutability { (*impl__GlobalType_256(this)).mutability }
}

impl ExternType {
    pub unsafe fn global(this: *mut Self) -> *mut GlobalType {
        if Self::kind(this) == extern_kind::GLOBAL {
            seal_GlobalType(impl__ExternType(this) as *mut GlobalTypeImpl)
        } else {
            std::ptr::null_mut::<GlobalType>()
        }
    }

    pub unsafe fn global_const(this: *const Self) -> *const GlobalType {
        if Self::kind(this) == extern_kind::GLOBAL {
            seal_GlobalType_266(impl__ExternType_256(this) as *const GlobalTypeImpl)
        } else {
            std::ptr::null::<GlobalType>()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableTypeImpl {
    pub base: ExternTypeImpl,
    pub element: unique_ptr_ValType_destroyer,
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
    pub unsafe fn new(element: *mut unique_ptr_ValType_destroyer, limits: Limits) -> Self {
        let mut this = Self {
            base: ExternTypeImpl::new(extern_kind::TABLE),
            element: unique_ptr_ValType_destroyer::new(element),
            limits,
        };
        this.base.vptr = &raw const TableTypeImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TableTypeImpl_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_ValType_destroyer::dtor(&raw mut (*this).element);
        ExternTypeImpl::dtor(this as *mut ExternTypeImpl);
    }
}

impl TableType {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__TableType(this);
        if !p_1.is_null() {
            ((**(p_1 as *const *const TableTypeImpl_vtable)).delete)(p_1);
        }
    }

    pub unsafe fn make(element: *mut unique_ptr_ValType_destroyer, limits: Limits) -> unique_ptr_TableType_destroyer {
        if (*element).to_bool() {
            let p_1 = rt::operator_new_nothrow(size_of::<TableTypeImpl>()) as *mut TableTypeImpl;
            if !p_1.is_null() {
                *p_1 = TableTypeImpl::new(element, limits);
            }
            unique_ptr_TableType_destroyer::new_destroyer_0_TableType_ptr(seal_TableType(p_1))
        } else {
            unique_ptr_TableType_destroyer::new_destroyer_0()
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_TableType_destroyer {
        Self::make(&mut rt::scoped(ValType::copy(Self::element(this))).0, *Self::limits(this))
    }

    pub unsafe fn element(this: *const Self) -> *const ValType { (*impl__TableType_256(this)).element.get() }

    pub unsafe fn limits(this: *const Self) -> *const Limits { &raw const (*impl__TableType_256(this)).limits }
}

impl ExternType {
    pub unsafe fn table(this: *mut Self) -> *mut TableType {
        if Self::kind(this) == extern_kind::TABLE {
            seal_TableType(impl__ExternType(this) as *mut TableTypeImpl)
        } else {
            std::ptr::null_mut::<TableType>()
        }
    }

    pub unsafe fn table_const(this: *const Self) -> *const TableType {
        if Self::kind(this) == extern_kind::TABLE {
            seal_TableType_266(impl__ExternType_256(this) as *const TableTypeImpl)
        } else {
            std::ptr::null::<TableType>()
        }
    }
}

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
    pub unsafe fn make(limits: Limits) -> unique_ptr_MemoryType_destroyer {
        let p_1 = rt::operator_new_nothrow(size_of::<MemoryTypeImpl>()) as *mut MemoryTypeImpl;
        if !p_1.is_null() {
            *p_1 = MemoryTypeImpl::new(limits);
        }
        unique_ptr_MemoryType_destroyer::new_destroyer_0_MemoryType_ptr(seal_MemoryType(p_1))
    }

    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__MemoryType(this);
        if !p_1.is_null() {
            ((**(p_1 as *const *const MemoryTypeImpl_vtable)).delete)(p_1);
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_MemoryType_destroyer { Self::make(*Self::limits(this)) }

    pub unsafe fn limits(this: *const Self) -> *const Limits { &raw const (*impl__MemoryType_256(this)).limits }
}

impl ExternType {
    pub unsafe fn memory(this: *mut Self) -> *mut MemoryType {
        if Self::kind(this) == extern_kind::MEMORY {
            seal_MemoryType(impl__ExternType(this) as *mut MemoryTypeImpl)
        } else {
            std::ptr::null_mut::<MemoryType>()
        }
    }

    pub unsafe fn memory_const(this: *const Self) -> *const MemoryType {
        if Self::kind(this) == extern_kind::MEMORY {
            seal_MemoryType_266(impl__ExternType_256(this) as *const MemoryTypeImpl)
        } else {
            std::ptr::null::<MemoryType>()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportTypeImpl {
    pub module: Name,
    pub name: Name,
    pub type_: unique_ptr_ExternType_destroyer,
}

impl ImportTypeImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ExternType_destroyer::dtor(&raw mut (*this).type_);
        Name::dtor(&raw mut (*this).name);
        Name::dtor(&raw mut (*this).module);
    }

    #[inline]
    pub unsafe fn new(module: *mut Name, name: *mut Name, type_: *mut unique_ptr_ExternType_destroyer) -> Self {
        Self {
            module: Name::new_Name_ref(module),
            name: Name::new_Name_ref(name),
            type_: unique_ptr_ExternType_destroyer::new(type_),
        }
    }
}

impl ImportType {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__ImportType(this);
        if !p_1.is_null() {
            ImportTypeImpl::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn make(
        module: *mut Name,
        name: *mut Name,
        type_: *mut unique_ptr_ExternType_destroyer,
    ) -> unique_ptr_ImportType_destroyer {
        if Name::to_bool(module) && Name::to_bool(name) && (*type_).to_bool() {
            let p_1 = rt::operator_new_nothrow(size_of::<ImportTypeImpl>()) as *mut ImportTypeImpl;
            if !p_1.is_null() {
                *p_1 = ImportTypeImpl::new(module, name, type_);
            }
            unique_ptr_ImportType_destroyer::new_destroyer_0_ImportType_ptr(seal_ImportType(p_1))
        } else {
            unique_ptr_ImportType_destroyer::new_destroyer_0()
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_ImportType_destroyer {
        rt::temp!(t_1, Name);
        rt::temp!(t_2, Name);
        rt::temp!(t_3, unique_ptr_ExternType_destroyer);
        Name::copy(t_1.p(), Self::module(this));
        Self::make(
            t_1.live(),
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

    pub unsafe fn module(this: *const Self) -> *const Name { &raw const (*impl__ImportType_256(this)).module }

    pub unsafe fn name(this: *const Self) -> *const Name { &raw const (*impl__ImportType_256(this)).name }

    pub unsafe fn type_(this: *const Self) -> *const ExternType { (*impl__ImportType_256(this)).type_.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExportTypeImpl {
    pub name: Name,
    pub type_: unique_ptr_ExternType_destroyer,
}

impl ExportTypeImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ExternType_destroyer::dtor(&raw mut (*this).type_);
        Name::dtor(&raw mut (*this).name);
    }

    #[inline]
    pub unsafe fn new(name: *mut Name, type_: *mut unique_ptr_ExternType_destroyer) -> Self {
        Self { name: Name::new_Name_ref(name), type_: unique_ptr_ExternType_destroyer::new(type_) }
    }
}

impl ExportType {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__ExportType(this);
        if !p_1.is_null() {
            ExportTypeImpl::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn make(
        name: *mut Name,
        type_: *mut unique_ptr_ExternType_destroyer,
    ) -> unique_ptr_ExportType_destroyer {
        if Name::to_bool(name) && (*type_).to_bool() {
            let p_1 = rt::operator_new_nothrow(size_of::<ExportTypeImpl>()) as *mut ExportTypeImpl;
            if !p_1.is_null() {
                *p_1 = ExportTypeImpl::new(name, type_);
            }
            unique_ptr_ExportType_destroyer::new_destroyer_0_ExportType_ptr(seal_ExportType(p_1))
        } else {
            unique_ptr_ExportType_destroyer::new_destroyer_0()
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_ExportType_destroyer {
        rt::temp!(t_1, Name);
        rt::temp!(t_2, unique_ptr_ExternType_destroyer);
        Name::copy(t_1.p(), Self::name(this));
        Self::make(t_1.live(), {
            *t_2.p() = ExternType::copy(Self::type_(this));
            t_2.live()
        })
    }

    pub unsafe fn name(this: *const Self) -> *const Name { &raw const (*impl__ExportType_256(this)).name }

    pub unsafe fn type_(this: *const Self) -> *const ExternType { (*impl__ExportType_256(this)).type_.get() }
}

pub unsafe fn VecToString(isolate: *mut Isolate, chars: *const Name) -> DirectHandle_String_ {
    let mut length = Name::size(chars);
    // Some, but not all, {chars} vectors we get here are null-terminated,
    // so let's be robust to that.
    if length > 0 && *Name::op_index(chars, length.wrapping_sub(1)) == 0 {
        length = length.wrapping_sub(1);
    }
    DirectHandle_String_::new_String_(
        Factory::NewStringFromUtf8(
            Isolate::factory(isolate),
            string_view::new_i8_ptr_usize(Name::get_const(chars), length),
            allocation_type::kYoung,
        )
        .ToHandleChecked(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefImpl_Extern_JSReceiver {
    pub val_: Handle_JSReceiver,
    pub store_: *mut StoreImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefImpl_Foreign_JSReceiver {
    pub val_: Handle_JSReceiver,
    pub store_: *mut StoreImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefImpl_Func_JSFunction {
    pub val_: Handle_JSReceiver,
    pub store_: *mut StoreImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefImpl_Global_WasmGlobalObject {
    pub val_: Handle_JSReceiver,
    pub store_: *mut StoreImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefImpl_Instance_WasmInstanceObject {
    pub val_: Handle_JSReceiver,
    pub store_: *mut StoreImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefImpl_Memory_WasmMemoryObject {
    pub val_: Handle_JSReceiver,
    pub store_: *mut StoreImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefImpl_Module_WasmModuleObject {
    pub val_: Handle_JSReceiver,
    pub store_: *mut StoreImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefImpl_Ref_JSReceiver {
    pub val_: Handle_JSReceiver,
    pub store_: *mut StoreImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefImpl_Table_WasmTableObject {
    pub val_: Handle_JSReceiver,
    pub store_: *mut StoreImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefImpl_Trap_JSReceiver {
    pub val_: Handle_JSReceiver,
    pub store_: *mut StoreImpl,
}

impl RefImpl_Extern_JSReceiver {
    #[inline]
    pub unsafe fn make(store: *mut StoreImpl, obj: DirectHandle_JSReceiver) -> unique_ptr_Extern_destroyer {
        let self_: *mut Self = rt::operator_new_nothrow(size_of::<Self>()) as *mut Self;
        if !self_.is_null() {
            *self_ = Self::new();
        }
        if self_.is_null() {
            return unique_ptr_Extern_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        (*self_).store_ = store;
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        (*self_).val_ =
            GlobalHandles::Create_JSReceiver(Isolate::global_handles(StoreImpl::i_isolate(store)), obj.op_deref());
        make_own_Extern(seal_Extern(self_))
    }
}

impl RefImpl_Foreign_JSReceiver {
    #[inline]
    pub unsafe fn make(store: *mut StoreImpl, obj: DirectHandle_JSReceiver) -> unique_ptr_Foreign_destroyer {
        let self_: *mut Self = rt::operator_new_nothrow(size_of::<Self>()) as *mut Self;
        if !self_.is_null() {
            *self_ = Self::new();
        }
        if self_.is_null() {
            return unique_ptr_Foreign_destroyer::new_destroyer_0(std::ptr::null_mut::<rt::c_void>());
        }
        (*self_).store_ = store;
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        (*self_).val_ =
            GlobalHandles::Create_JSReceiver(Isolate::global_handles(StoreImpl::i_isolate(store)), obj.op_deref());
        make_own_Foreign(seal_Foreign(self_))
    }
}

impl RefImpl_Func_JSFunction {
    #[inline]
    pub unsafe fn make(store: *mut StoreImpl, obj: DirectHandle_JSFunction) -> unique_ptr_Func_destroyer {
        let self_: *mut Self = rt::operator_new_nothrow(size_of::<Self>()) as *mut Self;
        if !self_.is_null() {
            *self_ = Self::new();
        }
        if self_.is_null() {
            return unique_ptr_Func_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        (*self_).store_ = store;
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        (*self_).val_ = Handle_JSReceiver::new_JSFunction(GlobalHandles::Create_JSFunction(
            Isolate::global_handles(StoreImpl::i_isolate(store)),
            obj.op_deref(),
        ));
        make_own_Func(seal_Func(self_))
    }
}

impl RefImpl_Global_WasmGlobalObject {
    #[inline]
    pub unsafe fn make(store: *mut StoreImpl, obj: DirectHandle_WasmGlobalObject) -> unique_ptr_Global_destroyer {
        let self_: *mut Self = rt::operator_new_nothrow(size_of::<Self>()) as *mut Self;
        if !self_.is_null() {
            *self_ = Self::new();
        }
        if self_.is_null() {
            return unique_ptr_Global_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        (*self_).store_ = store;
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        (*self_).val_ = Handle_JSReceiver::new_WasmGlobalObject(GlobalHandles::Create_WasmGlobalObject(
            Isolate::global_handles(StoreImpl::i_isolate(store)),
            obj.op_deref(),
        ));
        make_own_Global(seal_Global(self_))
    }
}

impl RefImpl_Instance_WasmInstanceObject {
    #[inline]
    pub unsafe fn make(store: *mut StoreImpl, obj: DirectHandle_WasmInstanceObject) -> unique_ptr_Instance_destroyer {
        let self_: *mut Self = rt::operator_new_nothrow(size_of::<Self>()) as *mut Self;
        if !self_.is_null() {
            *self_ = Self::new();
        }
        if self_.is_null() {
            return unique_ptr_Instance_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        (*self_).store_ = store;
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        (*self_).val_ = Handle_JSReceiver::new_WasmInstanceObject(GlobalHandles::Create_WasmInstanceObject(
            Isolate::global_handles(StoreImpl::i_isolate(store)),
            obj.op_deref(),
        ));
        make_own_Instance(seal_Instance(self_))
    }
}

impl RefImpl_Memory_WasmMemoryObject {
    #[inline]
    pub unsafe fn make(store: *mut StoreImpl, obj: DirectHandle_WasmMemoryObject) -> unique_ptr_Memory_destroyer {
        let self_: *mut Self = rt::operator_new_nothrow(size_of::<Self>()) as *mut Self;
        if !self_.is_null() {
            *self_ = Self::new();
        }
        if self_.is_null() {
            return unique_ptr_Memory_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        (*self_).store_ = store;
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        (*self_).val_ = Handle_JSReceiver::new_WasmMemoryObject(GlobalHandles::Create_WasmMemoryObject(
            Isolate::global_handles(StoreImpl::i_isolate(store)),
            obj.op_deref(),
        ));
        make_own_Memory(seal_Memory(self_))
    }
}

impl RefImpl_Module_WasmModuleObject {
    #[inline]
    pub unsafe fn make(store: *mut StoreImpl, obj: DirectHandle_WasmModuleObject) -> unique_ptr_Module_destroyer {
        let self_: *mut Self = rt::operator_new_nothrow(size_of::<Self>()) as *mut Self;
        if !self_.is_null() {
            *self_ = Self::new();
        }
        if self_.is_null() {
            return unique_ptr_Module_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        (*self_).store_ = store;
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        (*self_).val_ = Handle_JSReceiver::new_WasmModuleObject(GlobalHandles::Create_WasmModuleObject(
            Isolate::global_handles(StoreImpl::i_isolate(store)),
            obj.op_deref(),
        ));
        make_own_Module(seal_Module(self_))
    }
}

impl RefImpl_Ref_JSReceiver {
    #[inline]
    pub unsafe fn make(store: *mut StoreImpl, obj: DirectHandle_JSReceiver) -> unique_ptr_Ref_destroyer {
        let self_: *mut Self = rt::operator_new_nothrow(size_of::<Self>()) as *mut Self;
        if !self_.is_null() {
            *self_ = Self::new();
        }
        if self_.is_null() {
            return unique_ptr_Ref_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        (*self_).store_ = store;
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        (*self_).val_ =
            GlobalHandles::Create_JSReceiver(Isolate::global_handles(StoreImpl::i_isolate(store)), obj.op_deref());
        make_own_Ref(seal_Ref(self_))
    }
}

impl RefImpl_Table_WasmTableObject {
    #[inline]
    pub unsafe fn make(store: *mut StoreImpl, obj: DirectHandle_WasmTableObject) -> unique_ptr_Table_destroyer {
        let self_: *mut Self = rt::operator_new_nothrow(size_of::<Self>()) as *mut Self;
        if !self_.is_null() {
            *self_ = Self::new();
        }
        if self_.is_null() {
            return unique_ptr_Table_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        (*self_).store_ = store;
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        (*self_).val_ = Handle_JSReceiver::new_WasmTableObject(GlobalHandles::Create_WasmTableObject(
            Isolate::global_handles(StoreImpl::i_isolate(store)),
            obj.op_deref(),
        ));
        make_own_Table(seal_Table(self_))
    }
}

impl RefImpl_Trap_JSReceiver {
    #[inline]
    pub unsafe fn make(store: *mut StoreImpl, obj: DirectHandle_JSReceiver) -> unique_ptr_Trap_destroyer {
        let self_: *mut Self = rt::operator_new_nothrow(size_of::<Self>()) as *mut Self;
        if !self_.is_null() {
            *self_ = Self::new();
        }
        if self_.is_null() {
            return unique_ptr_Trap_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        (*self_).store_ = store;
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        (*self_).val_ =
            GlobalHandles::Create_JSReceiver(Isolate::global_handles(StoreImpl::i_isolate(store)), obj.op_deref());
        make_own_Trap(seal_Trap(self_))
    }
}

impl RefImpl_Extern_JSReceiver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandles::Destroy(Self::location(this)); }
}

impl RefImpl_Foreign_JSReceiver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandles::Destroy(Self::location(this)); }
}

impl RefImpl_Func_JSFunction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandles::Destroy(Self::location(this)); }
}

impl RefImpl_Global_WasmGlobalObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandles::Destroy(Self::location(this)); }
}

impl RefImpl_Instance_WasmInstanceObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandles::Destroy(Self::location(this)); }
}

impl RefImpl_Memory_WasmMemoryObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandles::Destroy(Self::location(this)); }
}

impl RefImpl_Module_WasmModuleObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandles::Destroy(Self::location(this)); }
}

impl RefImpl_Ref_JSReceiver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandles::Destroy(Self::location(this)); }
}

impl RefImpl_Table_WasmTableObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandles::Destroy(Self::location(this)); }
}

impl RefImpl_Trap_JSReceiver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandles::Destroy(Self::location(this)); }
}

impl RefImpl_Extern_JSReceiver {
    #[inline]
    pub unsafe fn copy(this: *const Self) -> unique_ptr_Extern_destroyer {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        Self::make(Self::store(this), Self::v8_object(this))
    }
}

impl RefImpl_Foreign_JSReceiver {
    #[inline]
    pub unsafe fn copy(this: *const Self) -> unique_ptr_Foreign_destroyer {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        Self::make(Self::store(this), Self::v8_object(this))
    }
}

impl RefImpl_Func_JSFunction {
    #[inline]
    pub unsafe fn copy(this: *const Self) -> unique_ptr_Func_destroyer {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        Self::make(Self::store(this), Self::v8_object(this))
    }
}

impl RefImpl_Global_WasmGlobalObject {
    #[inline]
    pub unsafe fn copy(this: *const Self) -> unique_ptr_Global_destroyer {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        Self::make(Self::store(this), Self::v8_object(this))
    }
}

impl RefImpl_Instance_WasmInstanceObject {
    #[inline]
    pub unsafe fn copy(this: *const Self) -> unique_ptr_Instance_destroyer {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        Self::make(Self::store(this), Self::v8_object(this))
    }
}

impl RefImpl_Memory_WasmMemoryObject {
    #[inline]
    pub unsafe fn copy(this: *const Self) -> unique_ptr_Memory_destroyer {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        Self::make(Self::store(this), Self::v8_object(this))
    }
}

impl RefImpl_Module_WasmModuleObject {
    #[inline]
    pub unsafe fn copy(this: *const Self) -> unique_ptr_Module_destroyer {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        Self::make(Self::store(this), Self::v8_object(this))
    }
}

impl RefImpl_Ref_JSReceiver {
    #[inline]
    pub unsafe fn copy(this: *const Self) -> unique_ptr_Ref_destroyer {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        Self::make(Self::store(this), Self::v8_object(this))
    }
}

impl RefImpl_Table_WasmTableObject {
    #[inline]
    pub unsafe fn copy(this: *const Self) -> unique_ptr_Table_destroyer {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        Self::make(Self::store(this), Self::v8_object(this))
    }
}

impl RefImpl_Trap_JSReceiver {
    #[inline]
    pub unsafe fn copy(this: *const Self) -> unique_ptr_Trap_destroyer {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        Self::make(Self::store(this), Self::v8_object(this))
    }
}

impl RefImpl_Extern_JSReceiver {
    #[inline]
    pub unsafe fn store(this: *const Self) -> *mut StoreImpl { (*this).store_ }
}

impl RefImpl_Foreign_JSReceiver {
    #[inline]
    pub unsafe fn store(this: *const Self) -> *mut StoreImpl { (*this).store_ }
}

impl RefImpl_Func_JSFunction {
    #[inline]
    pub unsafe fn store(this: *const Self) -> *mut StoreImpl { (*this).store_ }
}

impl RefImpl_Global_WasmGlobalObject {
    #[inline]
    pub unsafe fn store(this: *const Self) -> *mut StoreImpl { (*this).store_ }
}

impl RefImpl_Instance_WasmInstanceObject {
    #[inline]
    pub unsafe fn store(this: *const Self) -> *mut StoreImpl { (*this).store_ }
}

impl RefImpl_Memory_WasmMemoryObject {
    #[inline]
    pub unsafe fn store(this: *const Self) -> *mut StoreImpl { (*this).store_ }
}

impl RefImpl_Module_WasmModuleObject {
    #[inline]
    pub unsafe fn store(this: *const Self) -> *mut StoreImpl { (*this).store_ }
}

impl RefImpl_Ref_JSReceiver {
    #[inline]
    pub unsafe fn store(this: *const Self) -> *mut StoreImpl { (*this).store_ }
}

impl RefImpl_Table_WasmTableObject {
    #[inline]
    pub unsafe fn store(this: *const Self) -> *mut StoreImpl { (*this).store_ }
}

impl RefImpl_Trap_JSReceiver {
    #[inline]
    pub unsafe fn store(this: *const Self) -> *mut StoreImpl { (*this).store_ }
}

impl RefImpl_Extern_JSReceiver {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { StoreImpl::i_isolate(Self::store(this)) }
}

impl RefImpl_Func_JSFunction {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { StoreImpl::i_isolate(Self::store(this)) }
}

impl RefImpl_Global_WasmGlobalObject {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { StoreImpl::i_isolate(Self::store(this)) }
}

impl RefImpl_Memory_WasmMemoryObject {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { StoreImpl::i_isolate(Self::store(this)) }
}

impl RefImpl_Module_WasmModuleObject {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { StoreImpl::i_isolate(Self::store(this)) }
}

impl RefImpl_Ref_JSReceiver {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { StoreImpl::i_isolate(Self::store(this)) }
}

impl RefImpl_Table_WasmTableObject {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { StoreImpl::i_isolate(Self::store(this)) }
}

impl RefImpl_Trap_JSReceiver {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { StoreImpl::i_isolate(Self::store(this)) }
}

impl RefImpl_Extern_JSReceiver {
    #[inline]
    pub unsafe fn v8_object(this: *const Self) -> DirectHandle_JSReceiver {
        DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_JSReceiver_Handle(
            (*this).val_,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl RefImpl_Foreign_JSReceiver {
    #[inline]
    pub unsafe fn v8_object(this: *const Self) -> DirectHandle_JSReceiver {
        DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_JSReceiver_Handle(
            (*this).val_,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl RefImpl_Func_JSFunction {
    #[inline]
    pub unsafe fn v8_object(this: *const Self) -> DirectHandle_JSFunction {
        DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_JSReceiver_Handle(
            (*this).val_,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl RefImpl_Global_WasmGlobalObject {
    #[inline]
    pub unsafe fn v8_object(this: *const Self) -> DirectHandle_WasmGlobalObject {
        DirectHandle_WasmGlobalObject::new_WasmGlobalObject(Cast_WasmGlobalObject_da10(
            (*this).val_,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl RefImpl_Instance_WasmInstanceObject {
    #[inline]
    pub unsafe fn v8_object(this: *const Self) -> DirectHandle_WasmInstanceObject {
        DirectHandle_WasmInstanceObject::new_WasmInstanceObject(Cast_6816(
            (*this).val_,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl RefImpl_Memory_WasmMemoryObject {
    #[inline]
    pub unsafe fn v8_object(this: *const Self) -> DirectHandle_WasmMemoryObject {
        DirectHandle_WasmMemoryObject::new_WasmMemoryObject(Cast_WasmMemoryObject_a62f(
            (*this).val_,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl RefImpl_Module_WasmModuleObject {
    #[inline]
    pub unsafe fn v8_object(this: *const Self) -> DirectHandle_WasmModuleObject {
        DirectHandle_WasmModuleObject::new_WasmModuleObject(Cast_WasmModuleObject_c917(
            (*this).val_,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl RefImpl_Ref_JSReceiver {
    #[inline]
    pub unsafe fn v8_object(this: *const Self) -> DirectHandle_JSReceiver {
        DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_JSReceiver_Handle(
            (*this).val_,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl RefImpl_Table_WasmTableObject {
    #[inline]
    pub unsafe fn v8_object(this: *const Self) -> DirectHandle_WasmTableObject {
        DirectHandle_WasmTableObject::new_WasmTableObject(Cast_WasmTableObject_d73a(
            (*this).val_,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl RefImpl_Trap_JSReceiver {
    #[inline]
    pub unsafe fn v8_object(this: *const Self) -> DirectHandle_JSReceiver {
        DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_JSReceiver_Handle(
            (*this).val_,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl RefImpl_Ref_JSReceiver {
    #[inline]
    pub unsafe fn get_host_info(this: *const Self) -> *mut rt::c_void {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        let no_gc = DisallowGarbageCollection::new();
        StoreImpl::GetHostInfo(
            Self::store(this),
            DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(Self::v8_object(this)),
            &raw const no_gc,
        )
    }

    #[inline]
    pub unsafe fn set_host_info(this: *mut Self, info: *mut rt::c_void, finalizer: Option<unsafe fn(*mut rt::c_void)>) {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(Self::store(this))));
        StoreImpl::SetHostInfo(
            Self::store(this),
            DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(Self::v8_object(this)),
            info,
            finalizer,
        );
    }
}

impl RefImpl_Extern_JSReceiver {
    #[inline]
    pub unsafe fn new() -> Self { Self { val_: Handle_JSReceiver::new(), store_: std::ptr::null_mut::<StoreImpl>() } }
}

impl RefImpl_Foreign_JSReceiver {
    #[inline]
    pub unsafe fn new() -> Self { Self { val_: Handle_JSReceiver::new(), store_: std::ptr::null_mut::<StoreImpl>() } }
}

impl RefImpl_Func_JSFunction {
    #[inline]
    pub unsafe fn new() -> Self { Self { val_: Handle_JSReceiver::new(), store_: std::ptr::null_mut::<StoreImpl>() } }
}

impl RefImpl_Global_WasmGlobalObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { val_: Handle_JSReceiver::new(), store_: std::ptr::null_mut::<StoreImpl>() } }
}

impl RefImpl_Instance_WasmInstanceObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { val_: Handle_JSReceiver::new(), store_: std::ptr::null_mut::<StoreImpl>() } }
}

impl RefImpl_Memory_WasmMemoryObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { val_: Handle_JSReceiver::new(), store_: std::ptr::null_mut::<StoreImpl>() } }
}

impl RefImpl_Module_WasmModuleObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { val_: Handle_JSReceiver::new(), store_: std::ptr::null_mut::<StoreImpl>() } }
}

impl RefImpl_Ref_JSReceiver {
    #[inline]
    pub unsafe fn new() -> Self { Self { val_: Handle_JSReceiver::new(), store_: std::ptr::null_mut::<StoreImpl>() } }
}

impl RefImpl_Table_WasmTableObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { val_: Handle_JSReceiver::new(), store_: std::ptr::null_mut::<StoreImpl>() } }
}

impl RefImpl_Trap_JSReceiver {
    #[inline]
    pub unsafe fn new() -> Self { Self { val_: Handle_JSReceiver::new(), store_: std::ptr::null_mut::<StoreImpl>() } }
}

impl RefImpl_Extern_JSReceiver {
    #[inline]
    pub unsafe fn location(this: *const Self) -> *mut usize { (*this).val_.base.address() as *mut usize }
}

impl RefImpl_Foreign_JSReceiver {
    #[inline]
    pub unsafe fn location(this: *const Self) -> *mut usize { (*this).val_.base.address() as *mut usize }
}

impl RefImpl_Func_JSFunction {
    #[inline]
    pub unsafe fn location(this: *const Self) -> *mut usize { (*this).val_.base.address() as *mut usize }
}

impl RefImpl_Global_WasmGlobalObject {
    #[inline]
    pub unsafe fn location(this: *const Self) -> *mut usize { (*this).val_.base.address() as *mut usize }
}

impl RefImpl_Instance_WasmInstanceObject {
    #[inline]
    pub unsafe fn location(this: *const Self) -> *mut usize { (*this).val_.base.address() as *mut usize }
}

impl RefImpl_Memory_WasmMemoryObject {
    #[inline]
    pub unsafe fn location(this: *const Self) -> *mut usize { (*this).val_.base.address() as *mut usize }
}

impl RefImpl_Module_WasmModuleObject {
    #[inline]
    pub unsafe fn location(this: *const Self) -> *mut usize { (*this).val_.base.address() as *mut usize }
}

impl RefImpl_Ref_JSReceiver {
    #[inline]
    pub unsafe fn location(this: *const Self) -> *mut usize { (*this).val_.base.address() as *mut usize }
}

impl RefImpl_Table_WasmTableObject {
    #[inline]
    pub unsafe fn location(this: *const Self) -> *mut usize { (*this).val_.base.address() as *mut usize }
}

impl RefImpl_Trap_JSReceiver {
    #[inline]
    pub unsafe fn location(this: *const Self) -> *mut usize { (*this).val_.base.address() as *mut usize }
}

impl Ref {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__Ref(this);
        if !p_1.is_null() {
            RefImpl_Ref_JSReceiver::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_Ref_destroyer {
        RefImpl_Ref_JSReceiver::copy(impl__Ref_256(this))
    }

    pub unsafe fn same(this: *const Self, that: *const Self) -> bool {
        let isolate = RefImpl_Ref_JSReceiver::isolate(impl__Ref_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        Object::SameValue(
            Tagged_Object::new_TaggedImpl_1_usize(
                RefImpl_Ref_JSReceiver::v8_object(impl__Ref_256(this)).op_deref().base.base,
            ),
            Tagged_Object::new_TaggedImpl_1_usize(
                RefImpl_Ref_JSReceiver::v8_object(impl__Ref_256(that)).op_deref().base.base,
            ),
        )
    }

    pub unsafe fn get_host_info(this: *const Self) -> *mut rt::c_void {
        RefImpl_Ref_JSReceiver::get_host_info(impl__Ref_256(this))
    }

    pub unsafe fn set_host_info(this: *mut Self, info: *mut rt::c_void, finalizer: Option<unsafe fn(*mut rt::c_void)>) {
        RefImpl_Ref_JSReceiver::set_host_info(impl__Ref(this), info, finalizer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameImpl {
    pub instance: unique_ptr_Instance_destroyer,
    pub func_index: u32,
    pub func_offset: usize,
    pub module_offset: usize,
}

impl FrameImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Instance_destroyer::dtor(&raw mut (*this).instance); }

    #[inline]
    pub unsafe fn new(
        instance: *mut unique_ptr_Instance_destroyer,
        func_index: u32,
        func_offset: usize,
        module_offset: usize,
    ) -> Self {
        Self { instance: unique_ptr_Instance_destroyer::new(instance), func_index, func_offset, module_offset }
    }
}

impl Frame {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__Frame(this);
        if !p_1.is_null() {
            FrameImpl::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_Frame_destroyer {
        let self_ = impl__Frame_256(this);
        {
            rt::temp!(t_2, unique_ptr_Instance_destroyer);
            let p_1 = rt::operator_new_nothrow(size_of::<FrameImpl>()) as *mut FrameImpl;
            if !p_1.is_null() {
                *t_2.p() = Instance::copy((*self_).instance.op_arrow());
                *p_1 = FrameImpl::new(t_2.live(), (*self_).func_index, (*self_).func_offset, (*self_).module_offset);
            }
            unique_ptr_Frame_destroyer::new_destroyer_0_Frame_ptr(seal_Frame(p_1))
        }
    }

    pub unsafe fn instance(this: *const Self) -> *mut Instance { (*impl__Frame_256(this)).instance.get() }

    pub unsafe fn func_index(this: *const Self) -> u32 { (*impl__Frame_256(this)).func_index }

    pub unsafe fn func_offset(this: *const Self) -> usize { (*impl__Frame_256(this)).func_offset }

    pub unsafe fn module_offset(this: *const Self) -> usize { (*impl__Frame_256(this)).module_offset }
}

impl Trap {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__Trap(this);
        if !p_1.is_null() {
            RefImpl_Trap_JSReceiver::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_Trap_destroyer {
        RefImpl_Trap_JSReceiver::copy(impl__Trap_256(this))
    }

    pub unsafe fn make(store_abs: *mut Store, message: *const Name) -> unique_ptr_Trap_destroyer {
        let store = impl__Store(store_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let string = VecToString(isolate, message);
        let exception =
            DirectHandle_JSObject::new_JSObject(Factory::NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
                Isolate::factory(isolate),
                DirectHandle_JSFunction::new_JSFunction(Isolate::error_function(isolate)),
                string,
                DirectHandle_Object::new(),
            ));
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            exception,
            DirectHandle_Name::new_Symbol(FactoryBase_Factory::wasm_uncatchable_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            DirectHandle_Object::new_True(FactoryBase_Factory::true_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            NONE,
        );
        RefImpl_Trap_JSReceiver::make(store, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(exception))
    }

    pub unsafe fn message(ret: *mut Name, this: *const Self) {
        let isolate = RefImpl_Trap_JSReceiver::isolate(impl__Trap_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let message = DirectHandle_JSMessageObject::new_JSMessageObject(Isolate::CreateMessage(
            isolate,
            DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(RefImpl_Trap_JSReceiver::v8_object(
                impl__Trap_256(this),
            )),
            std::ptr::null_mut::<MessageLocation>(),
        ));
        let mut result = MessageHandler::GetMessage(isolate, DirectHandle_Object::new_JSMessageObject(message));
        result = String_::Flatten_String__DirectHandle(isolate, result, allocation_type::kYoung);
        let mut length: usize = 0;
        let mut utf8 = String_::ToCString(result.op_arrow().op_arrow().op_arrow(), &raw mut length);
        let _utf8 = rt::guard(&raw mut utf8);
        Name::adopt(ret, length, unique_ptr_i8_array::release(&raw mut utf8));
    }
}

pub unsafe fn CreateFrameFromInternal(
    frames: DirectHandle_FixedArray,
    index: u32,
    isolate: *mut Isolate,
    store: *mut StoreImpl,
) -> unique_ptr_Frame_destroyer {
    let frame = DirectHandle_CallSiteInfo::new(
        Cast_CallSiteInfo_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                frames.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                index,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let instance = DirectHandle_WasmInstanceObject::new_Tagged_WasmInstanceObject(
        CallSiteInfo::GetWasmInstance(frame.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    let func_index = CallSiteInfo::GetWasmFunctionIndex(frame.op_arrow().op_arrow().op_arrow());
    let module_offset = CallSiteInfo::GetSourcePosition(frame) as usize;
    let module = WasmTrustedInstanceData::module(
        WasmInstanceObject::trusted_data(
            instance.op_arrow().op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        )
        .op_arrow(),
    );
    let func_offset: usize = module_offset.wrapping_sub(GetWasmFunctionOffset(module, func_index) as usize);
    {
        rt::temp!(t_2, unique_ptr_Instance_destroyer);
        let p_1 = rt::operator_new_nothrow(size_of::<FrameImpl>()) as *mut FrameImpl;
        if !p_1.is_null() {
            *t_2.p() = GetInstance(store, instance);
            *p_1 = FrameImpl::new(t_2.live(), func_index, func_offset, module_offset);
        }
        unique_ptr_Frame_destroyer::new_destroyer_0_Frame_ptr(seal_Frame(p_1))
    }
}

impl Trap {
    pub unsafe fn origin(this: *const Self) -> unique_ptr_Frame_destroyer {
        let isolate = RefImpl_Trap_JSReceiver::isolate(impl__Trap_256(this));
        let ptr_compr_cage_access_scope =
            PtrComprCageAccessScope::new(RefImpl_Trap_JSReceiver::isolate(impl__Trap_256(this)));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let frames = DirectHandle_FixedArray::new_FixedArray(Isolate::GetSimpleStackTrace(
            isolate,
            RefImpl_Trap_JSReceiver::v8_object(impl__Trap_256(this)),
        ));
        if *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*frames.op_arrow().op_arrow().op_arrow()).base.base,
        )) == 0
        {
            return unique_ptr_Frame_destroyer::new_destroyer_0();
        }
        CreateFrameFromInternal(frames, 0, isolate, RefImpl_Trap_JSReceiver::store(impl__Trap_256(this)))
    }

    pub unsafe fn trace(ret: *mut vec_unique_ptr_Frame_destroyer, this: *const Self) {
        let isolate = RefImpl_Trap_JSReceiver::isolate(impl__Trap_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let frames = DirectHandle_FixedArray::new_FixedArray(Isolate::GetSimpleStackTrace(
            isolate,
            RefImpl_Trap_JSReceiver::v8_object(impl__Trap_256(this)),
        ));
        let num_frames = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*frames.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        // {num_frames} can be 0; the code below can handle that case.
        vec_unique_ptr_Frame_destroyer::make_uninitialized(ret, num_frames as usize);
        let _result = rt::guard(ret);
        for i in 0..num_frames {
            {
                rt::temp!(t_2, unique_ptr_Frame_destroyer);
                *t_2.p() =
                    CreateFrameFromInternal(frames, i, isolate, RefImpl_Trap_JSReceiver::store(impl__Trap_256(this)));
                let a_1 = t_2.live();
                unique_ptr_Frame_destroyer::op_assign(vec_unique_ptr_Frame_destroyer::op_index(ret, i as usize), a_1)
            };
        }
        _result.forget();
    }
}

impl Foreign {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__Foreign(this);
        if !p_1.is_null() {
            RefImpl_Foreign_JSReceiver::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_Foreign_destroyer {
        RefImpl_Foreign_JSReceiver::copy(impl__Foreign_256(this))
    }

    pub unsafe fn make(store_abs: *mut Store) -> unique_ptr_Foreign_destroyer {
        let store = impl__Store(store_abs);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let isolate = StoreImpl::i_isolate(store);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let obj = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        RefImpl_Foreign_JSReceiver::make(store, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(obj))
    }
}

impl Module {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__Module(this);
        if !p_1.is_null() {
            RefImpl_Module_WasmModuleObject::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_Module_destroyer {
        RefImpl_Module_WasmModuleObject::copy(impl__Module_256(this))
    }

    pub unsafe fn validate(store_abs: *mut Store, binary: *const Name) -> bool {
        let isolate = StoreImpl::i_isolate(impl__Store(store_abs));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let bytes = VectorOf_const_u8(Name::get_const(binary) as *const u8, Name::size(binary));
        let features = WasmEnabledFeatures::FromIsolate(isolate);
        let mut imports = rt::room!(CompileTimeImports);
        CompileTimeImports::ctor(&raw mut imports);
        let _imports = rt::guard(&raw mut imports);
        {
            rt::temp!(t_1, CompileTimeImports);
            WasmEngine::SyncValidate(
                GetWasmEngine(),
                isolate,
                features,
                {
                    CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_1.p(), &raw mut imports);
                    t_1.live()
                },
                bytes,
            )
        }
    }

    pub unsafe fn make(store_abs: *mut Store, binary: *const Name) -> unique_ptr_Module_destroyer {
        let store = impl__Store(store_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _scope = rt::scoped(HandleScope::new(isolate));
        CheckAndHandleInterrupts(isolate);
        let mut bytes = rt::room!(UniqueArray_const_u8);
        {
            rt::temp!(t_1, UniqueArray_u8);
            UniqueCopyOf_u8(t_1.p(), Name::get_const(binary) as *const u8, Name::size(binary));
            UniqueArray_const_u8::ctor_u8(&raw mut bytes, t_1.live());
        }
        let _bytes = rt::guard(&raw mut bytes);
        let features = WasmEnabledFeatures::FromIsolate(isolate);
        let mut imports = rt::room!(CompileTimeImports);
        CompileTimeImports::ctor(&raw mut imports);
        let _imports = rt::guard(&raw mut imports);
        let mut thrower = rt::room!(ErrorThrower);
        ErrorThrower::ctor(&raw mut thrower, isolate, c"ignored".as_ptr());
        let _thrower = rt::guard(&raw mut thrower);
        let mut module = DirectHandle_WasmModuleObject::new();
        if {
            rt::temp!(t_2, CompileTimeImports);
            rt::temp!(t_3, UniqueArray_const_u8);
            !WasmEngine::SyncCompile(
                GetWasmEngine(),
                isolate,
                features,
                {
                    CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_2.p(), &raw mut imports);
                    t_2.live()
                },
                &raw mut thrower,
                {
                    UniqueArray_const_u8::ctor_const_u8(t_3.p(), &raw mut bytes);
                    t_3.live()
                },
                string_view::__Cr_new_41bb1(),
                MaybeDirectHandle_Map::new(),
            )
            .ToHandle_WasmModuleObject(&raw mut module)
        } {
            ErrorThrower::Reset(&raw mut thrower);
            return unique_ptr_Module_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        RefImpl_Module_WasmModuleObject::make(store, module)
    }

    pub unsafe fn imports(ret: *mut vec_unique_ptr_ImportType_destroyer, this: *const Self) {
        let isolate = RefImpl_Module_WasmModuleObject::isolate(impl__Module_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let mut native_module = WasmModuleObject::native_module(
            RefImpl_Module_WasmModuleObject::v8_object(impl__Module_256(this)).op_arrow().op_arrow().op_arrow(),
        );
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        let wire_bytes = NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        let import_table: *const vector_WasmImport = &raw const (*module).import_table;
        let size = vector_WasmImport::size(import_table);
        vec_unique_ptr_ImportType_destroyer::make_uninitialized(ret, size);
        let _imports = rt::guard(ret);
        let mut i: u32 = 0;
        while (i as usize) < size {
            {
                let imp: *const WasmImport = vector_WasmImport::op_index(import_table, i as usize);
                let mut module_name = rt::room!(Name);
                GetNameFromWireBytes(&raw mut module_name, (*imp).module_name, wire_bytes);
                let _module_name = rt::guard(&raw mut module_name);
                let mut name = rt::room!(Name);
                GetNameFromWireBytes(&raw mut name, (*imp).field_name, wire_bytes);
                let _name = rt::guard(&raw mut name);
                let mut type_ = GetImportExportType(module, (*imp).kind, (*imp).index);
                let _type = rt::guard(&raw mut type_);
                {
                    rt::temp!(t_2, unique_ptr_ImportType_destroyer);
                    *t_2.p() = ImportType::make(&raw mut module_name, &raw mut name, &raw mut type_);
                    let a_1 = t_2.live();
                    unique_ptr_ImportType_destroyer::op_assign(
                        vec_unique_ptr_ImportType_destroyer::op_index(ret, i as usize),
                        a_1,
                    )
                };
            }
            i = i.wrapping_add(1);
        }
        _imports.forget();
    }
}

pub unsafe fn ExportsImpl(ret: *mut vec_unique_ptr_ExportType_destroyer, module_obj: DirectHandle_WasmModuleObject) {
    let mut native_module = WasmModuleObject::native_module(module_obj.op_arrow().op_arrow().op_arrow());
    let _native_module = rt::guard(&raw mut native_module);
    let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
    let wire_bytes = NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
    let export_table: *const vector_WasmExport = &raw const (*module).export_table;
    let size = vector_WasmExport::size(export_table);
    vec_unique_ptr_ExportType_destroyer::make_uninitialized(ret, size);
    let _exports = rt::guard(ret);
    let mut i: u32 = 0;
    while (i as usize) < size {
        {
            let exp: *const WasmExport = vector_WasmExport::op_index(export_table, i as usize);
            let mut name = rt::room!(Name);
            GetNameFromWireBytes(&raw mut name, (*exp).name, wire_bytes);
            let _name = rt::guard(&raw mut name);
            let mut type_ = GetImportExportType(module, (*exp).kind, (*exp).index);
            let _type = rt::guard(&raw mut type_);
            {
                rt::temp!(t_2, unique_ptr_ExportType_destroyer);
                *t_2.p() = ExportType::make(&raw mut name, &raw mut type_);
                let a_1 = t_2.live();
                unique_ptr_ExportType_destroyer::op_assign(
                    vec_unique_ptr_ExportType_destroyer::op_index(ret, i as usize),
                    a_1,
                )
            };
        }
        i = i.wrapping_add(1);
    }
    _exports.forget();
}

impl Module {
    pub unsafe fn exports(ret: *mut vec_unique_ptr_ExportType_destroyer, this: *const Self) {
        let isolate = RefImpl_Module_WasmModuleObject::isolate(impl__Module_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        ExportsImpl(ret, RefImpl_Module_WasmModuleObject::v8_object(impl__Module_256(this)));
    }

    pub unsafe fn serialize(ret: *mut Name, this: *const Self) {
        let isolate = RefImpl_Module_WasmModuleObject::isolate(impl__Module_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let mut native_module = WasmModuleObject::native_module(
            RefImpl_Module_WasmModuleObject::v8_object(impl__Module_256(this)).op_arrow().op_arrow().op_arrow(),
        );
        let _native_module = rt::guard(&raw mut native_module);
        CompilationState::TierUpAllFunctions(NativeModule::compilation_state(CppGCManaged_NativeModule_Ptr::op_arrow(
            &raw mut native_module,
        )));
        let wire_bytes = NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        let binary_size: usize = wire_bytes.size();
        let mut serializer = rt::room!(WasmSerializer);
        WasmSerializer::ctor(&raw mut serializer, CppGCManaged_NativeModule_Ptr::raw(&raw mut native_module));
        let _serializer = rt::guard(&raw mut serializer);
        let serial_size = WasmSerializer::GetSerializedNativeModuleSize(&raw const serializer);
        let size_size = LEBHelper::sizeof_u64v(binary_size);
        Name::make_uninitialized(ret, size_size.wrapping_add(binary_size).wrapping_add(serial_size));
        let _buffer = rt::guard(ret);
        let mut ptr = Name::get(ret);
        LEBHelper::write_u64v(&raw mut ptr as *mut *mut u8, binary_size);
        rt::memcpy(ptr as *mut rt::c_void, wire_bytes.begin() as *const rt::c_void, binary_size);
        ptr = ptr.add(binary_size);
        if !WasmSerializer::SerializeNativeModule(
            &raw const serializer,
            Vector_u8::new_u8_ptr(ptr as *mut u8, serial_size),
        ) {
            // Serialization fails if no TurboFan code is present. This may happen
            // because the module does not have any functions, or because another thread
            // modifies the {NativeModule} concurrently. In this case, the serialized
            // module just contains the wire bytes.
            {
                rt::temp!(t_1, Name);
                Name::make_uninitialized(t_1.p(), size_size.wrapping_add(binary_size));
                Name::op_assign(ret, t_1.live())
            };
            let mut pointer = Name::get(ret);
            LEBHelper::write_u64v(&raw mut pointer as *mut *mut u8, binary_size);
            rt::memcpy(pointer as *mut rt::c_void, wire_bytes.begin() as *const rt::c_void, binary_size);
        }
        _buffer.forget();
    }

    pub unsafe fn deserialize(store_abs: *mut Store, serialized: *const Name) -> unique_ptr_Module_destroyer {
        let store = impl__Store(store_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut ptr = Name::get_const(serialized);
        let binary_size = ReadLebU64(&raw mut ptr);
        let size_size: isize = rt::ptr_diff(ptr, Name::get_const(serialized));
        let serial_size: usize = Name::size(serialized).wrapping_sub(size_size as usize).wrapping_sub(binary_size);
        let mut wire_bytes = rt::room!(UniqueArray_const_u8);
        {
            rt::temp!(t_1, UniqueArray_u8);
            UniqueCopyOf_u8(t_1.p(), ptr as *const u8, binary_size);
            UniqueArray_const_u8::ctor_u8(&raw mut wire_bytes, t_1.live());
        }
        let _wire_bytes = rt::guard(&raw mut wire_bytes);
        let mut module_obj = DirectHandle_WasmModuleObject::new();
        if serial_size > 0 {
            // The C-API does not allow passing compile imports.
            // We thus use an empty `CompileTimeImports` object, analogous to module
            // creation.
            let mut compile_imports = rt::room!(CompileTimeImports);
            CompileTimeImports::ctor(&raw mut compile_imports);
            let _compile_imports = rt::guard(&raw mut compile_imports);
            let features = WasmEnabledFeatures::FromIsolate(isolate);
            if !DeserializeNativeModule(
                isolate,
                features,
                Vector_const_u8::new_u8_ptr(ptr.add(binary_size) as *const u8, serial_size),
                &raw mut wire_bytes,
                &raw const compile_imports,
                string_view::__Cr_new_41bb1(),
            )
            .ToHandle_WasmModuleObject(&raw mut module_obj)
            {
                // We were given a serialized module, but failed to deserialize. Report
                // this as an error.
                return unique_ptr_Module_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
        } else {
            // No serialized module was given. This is fine, just create a module from
            // scratch.
            let mut binary = rt::room!(Name);
            Name::make_uninitialized(&raw mut binary, binary_size);
            let _binary = rt::guard(&raw mut binary);
            rt::memcpy(Name::get(&raw mut binary) as *mut rt::c_void, ptr as *const rt::c_void, binary_size);
            return Self::make(store_abs, &raw const binary);
        }
        RefImpl_Module_WasmModuleObject::make(store, module_obj)
    }
}

impl Shared_Module {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__Shared_Module(this);
        if !p_1.is_null() {
            Name::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }
}

impl Module {
    pub unsafe fn share(this: *const Self) -> unique_ptr_Shared_Module_destroyer {
        let p_1 = rt::operator_new(size_of::<Name>()) as *mut Name;
        Self::serialize(p_1, this);
        let shared = seal_Shared_Module(p_1);
        make_own_Shared_Module(shared)
    }

    pub unsafe fn obtain(store: *mut Store, shared: *const Shared_Module) -> unique_ptr_Module_destroyer {
        Self::deserialize(store, impl__Shared_Module_256(shared))
    }
}

impl Extern {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__Extern(this);
        if !p_1.is_null() {
            RefImpl_Extern_JSReceiver::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_Extern_destroyer {
        RefImpl_Extern_JSReceiver::copy(impl__Extern_256(this))
    }

    pub unsafe fn kind(this: *const Self) -> ExternKind {
        let isolate = RefImpl_Extern_JSReceiver::isolate(impl__Extern_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let obj = RefImpl_Extern_JSReceiver::v8_object(impl__Extern_256(this));
        if WasmExternalFunction::IsWasmExternalFunction(Tagged_Object::new_TaggedImpl_1_usize(obj.op_deref().base.base))
        {
            return extern_kind::FUNC;
        }
        if IsWasmGlobalObject_Tagged_HeapObject(obj.op_deref().base) {
            return extern_kind::GLOBAL;
        }
        if IsWasmTableObject_Tagged_HeapObject(obj.op_deref().base) {
            return extern_kind::TABLE;
        }
        if IsWasmMemoryObject_Tagged_HeapObject(obj.op_deref().base) {
            return extern_kind::MEMORY;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn type_(this: *const Self) -> unique_ptr_ExternType_destroyer {
        match Self::kind(this) {
            extern_kind::FUNC => {
                return unique_ptr_ExternType_destroyer::new_FuncType_destroyer_void_void(
                    &mut rt::scoped(Func::type_(Self::func_const(this))).0,
                );
            }
            extern_kind::GLOBAL => {
                return unique_ptr_ExternType_destroyer::new_GlobalType_destroyer_void_void(
                    &mut rt::scoped(Global::type_(Self::global_const(this))).0,
                );
            }
            extern_kind::TABLE => {
                return unique_ptr_ExternType_destroyer::new_TableType_destroyer_void_void(
                    &mut rt::scoped(Table::type_(Self::table_const(this))).0,
                );
            }
            extern_kind::MEMORY => {
                return unique_ptr_ExternType_destroyer::new_MemoryType_destroyer_void_void(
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

pub unsafe fn extern_to_v8(ex: *const Extern) -> DirectHandle_JSReceiver {
    RefImpl_Extern_JSReceiver::v8_object(impl__Extern_256(ex))
}

impl Func {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__Func(this);
        if !p_1.is_null() {
            RefImpl_Func_JSFunction::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_Func_destroyer {
        RefImpl_Func_JSFunction::copy(impl__Func_256(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncData {
    pub store: *mut Store,
    pub type_: unique_ptr_FuncType_destroyer,
    pub kind: FuncData_Kind,
    pub callback: Option<unsafe fn(*const vec_Val, *mut vec_Val) -> unique_ptr_Trap_destroyer>,
    pub finalizer: Option<unsafe fn(*mut rt::c_void)>,
    pub env: *mut rt::c_void,
}

impl FuncData {
    #[inline(always)]
    pub unsafe fn callback_with_env(
        &self,
    ) -> *mut Option<unsafe fn(*mut rt::c_void, *const vec_Val, *mut vec_Val) -> unique_ptr_Trap_destroyer> {
        (&raw const *self as *mut u8).add(24)
            as *mut Option<unsafe fn(*mut rt::c_void, *const vec_Val, *mut vec_Val) -> unique_ptr_Trap_destroyer>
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
        unique_ptr_FuncType_destroyer::dtor(&raw mut (*this).type_);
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
        vector_ValueType::reserve(
            &raw mut types,
            vec_unique_ptr_ValType_destroyer::size(FuncType::results(type_))
                .wrapping_add(vec_unique_ptr_ValType_destroyer::size(FuncType::params(type_))),
        );
        // TODO(jkummerow): Consider making vec<> range-based for-iterable.
        let mut i: usize = 0;
        while i < vec_unique_ptr_ValType_destroyer::size(FuncType::results(type_)) {
            vector_ValueType::__Cr_push_back_ValueType_ref_ed90f(
                &raw mut types,
                &mut WasmValKindToV8(ValType::kind(
                    (*vec_unique_ptr_ValType_destroyer::op_index_const(FuncType::results(type_), i)).op_arrow(),
                )),
            );
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < vec_unique_ptr_ValType_destroyer::size(FuncType::params(type_)) {
            vector_ValueType::__Cr_push_back_ValueType_ref_ed90f(
                &raw mut types,
                &mut WasmValKindToV8(ValType::kind(
                    (*vec_unique_ptr_ValType_destroyer::op_index_const(FuncType::params(type_), i)).op_arrow(),
                )),
            );
            i = i.wrapping_add(1);
        }
        let non_canonical_sig = FunctionSig::new(
            vec_unique_ptr_ValType_destroyer::size(FuncType::results(type_)),
            vec_unique_ptr_ValType_destroyer::size(FuncType::params(type_)),
            vector_ValueType::data(&raw mut types),
        );
        TypeCanonicalizer::AddRecursiveGroup(GetTypeCanonicalizer(), &raw const non_canonical_sig)
    }

    #[inline]
    pub unsafe fn FromV8Sig(sig: *const CanonicalSig) -> unique_ptr_FuncType_destroyer {
        let result_arity =
            Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) as i32;
        let param_arity =
            Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) as i32;
        let mut results = rt::room!(vec_unique_ptr_ValType_destroyer);
        vec_unique_ptr_ValType_destroyer::make_uninitialized(&raw mut results, result_arity as usize);
        let _results = rt::guard(&raw mut results);
        let mut params = rt::room!(vec_unique_ptr_ValType_destroyer);
        vec_unique_ptr_ValType_destroyer::make_uninitialized(&raw mut params, param_arity as usize);
        let _params = rt::guard(&raw mut params);
        for i in 0..result_arity {
            {
                rt::temp!(t_2, unique_ptr_ValType_destroyer);
                *t_2.p() = ValType::make(V8ValueTypeToWasm_CanonicalValueType(
                    Signature_CanonicalValueType::GetReturn(sig as *const Signature_CanonicalValueType, i as usize),
                ));
                let a_1 = t_2.live();
                unique_ptr_ValType_destroyer::op_assign(
                    vec_unique_ptr_ValType_destroyer::op_index(&raw mut results, i as usize),
                    a_1,
                )
            };
        }
        for i in 0..param_arity {
            {
                rt::temp!(t_4, unique_ptr_ValType_destroyer);
                *t_4.p() = ValType::make(V8ValueTypeToWasm_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    i as usize,
                )));
                let a_3 = t_4.live();
                unique_ptr_ValType_destroyer::op_assign(
                    vec_unique_ptr_ValType_destroyer::op_index(&raw mut params, i as usize),
                    a_3,
                )
            };
        }
        FuncType::make(&raw mut params, &raw mut results)
    }

    #[inline]
    pub unsafe fn GetSig(function: DirectHandle_JSFunction) -> *const CanonicalSig {
        WasmCapiFunction::sig(
            Cast_WasmCapiFunction_85a2(function.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
        )
    }
}

pub unsafe fn make_func(store_abs: *mut Store, mut data: shared_ptr_FuncData) -> unique_ptr_Func_destroyer {
    let _data = rt::guard(&raw mut data);
    let store = impl__Store(store_abs);
    let isolate = StoreImpl::i_isolate(store);
    let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    CheckAndHandleInterrupts(isolate);
    let embedder_data = DirectHandle_CppGCManaged_FuncData::new_CppGCManaged_FuncData(CppGCManaged_FuncData::Create(
        isolate,
        size_of::<FuncData>(),
        shared_ptr_FuncData::__Cr_new_shared_ptr_FuncData_ref_b79a0(data),
        allocation_type::kYoung,
    ));
    let sig_index = SignatureHelper::Canonicalize((*data.op_arrow()).type_.get());
    let sig = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), sig_index);
    let function = WasmCapiFunction::New(
        isolate,
        rt::fn_address(FuncData::v8_callback as unsafe fn(usize, usize) -> usize),
        DirectHandle_CppGCManagedBase::new_CppGCManaged_FuncData(embedder_data),
        sig,
    );
    WasmImportData::set_callable(
        TrustedCast_WasmImportData_c2ed(
            WasmInternalFunction::implicit_arg(
                WasmFunctionData::internal(
                    SharedFunctionInfo::wasm_capi_function_data(
                        JSFunction::shared(function.op_arrow().op_arrow().op_arrow() as *const JSFunction).op_arrow(),
                    )
                    .op_arrow() as *const WasmFunctionData,
                )
                .op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
        Tagged_Union_JSReceiver_Undefined::new_WasmCapiFunction(function.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    let mut func = RefImpl_Func_JSFunction::make(store, DirectHandle_JSFunction::new_WasmCapiFunction(function));
    let _func = rt::guard(&raw mut func);
    _func.forget();
    func
}

impl Func {
    pub unsafe fn make(
        mut store: *mut Store,
        mut type_: *const FuncType,
        callback: Option<unsafe fn(*const vec_Val, *mut vec_Val) -> unique_ptr_Trap_destroyer>,
    ) -> unique_ptr_Func_destroyer {
        let mut data = make_shared_FuncData_2bcc(&raw mut store, &raw mut type_, &mut FuncData::kCallback);
        let _data = rt::guard(&raw mut data);
        (*data.op_arrow()).callback = callback;
        make_func(store, shared_ptr_FuncData::__Cr_new_shared_ptr_FuncData_ref_b79a0(data))
    }

    pub unsafe fn make_void_ptr(
        mut store: *mut Store,
        mut type_: *const FuncType,
        callback: Option<unsafe fn(*mut rt::c_void, *const vec_Val, *mut vec_Val) -> unique_ptr_Trap_destroyer>,
        env: *mut rt::c_void,
        finalizer: Option<unsafe fn(*mut rt::c_void)>,
    ) -> unique_ptr_Func_destroyer {
        let mut data = make_shared_FuncData_2bcc(&raw mut store, &raw mut type_, &mut FuncData::kCallbackWithEnv);
        let _data = rt::guard(&raw mut data);
        *(*data.op_arrow()).callback_with_env() = callback;
        (*data.op_arrow()).env = env;
        (*data.op_arrow()).finalizer = finalizer;
        make_func(store, shared_ptr_FuncData::__Cr_new_shared_ptr_FuncData_ref_b79a0(data))
    }

    pub unsafe fn type_(this: *const Self) -> unique_ptr_FuncType_destroyer {
        let isolate = RefImpl_Func_JSFunction::isolate(impl__Func_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let func = RefImpl_Func_JSFunction::v8_object(impl__Func_256(this));
        if WasmCapiFunction::IsWasmCapiFunction(Tagged_Object::new_TaggedImpl_1_usize(func.op_deref().base.base)) {
            return SignatureHelper::FromV8Sig(SignatureHelper::GetSig(func));
        }
        let function = Cast_ac58(func, SourceLocation::CurrentIfDebug());
        let data = SharedFunctionInfo::wasm_exported_function_data(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow() as *const JSFunction).op_arrow(),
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
        let isolate = RefImpl_Func_JSFunction::isolate(impl__Func_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let func = RefImpl_Func_JSFunction::v8_object(impl__Func_256(this));
        if WasmCapiFunction::IsWasmCapiFunction(Tagged_Object::new_TaggedImpl_1_usize(func.op_deref().base.base)) {
            return Signature_CanonicalValueType::parameter_count(
                SignatureHelper::GetSig(func) as *const Signature_CanonicalValueType
            );
        }
        let function = Cast_ac58(func, SourceLocation::CurrentIfDebug());
        let data = SharedFunctionInfo::wasm_exported_function_data(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow() as *const JSFunction).op_arrow(),
        );
        let sig = (*vector_WasmFunction::op_index_const(
            &raw const (*WasmTrustedInstanceData::module(
                WasmExportedFunctionData::instance_data(data.op_arrow()).op_arrow(),
            ))
            .functions,
            WasmExportedFunctionData::function_index(data.op_arrow()) as usize,
        ))
        .sig;
        FunctionSig::parameter_count(sig)
    }

    pub unsafe fn result_arity(this: *const Self) -> usize {
        let isolate = RefImpl_Func_JSFunction::isolate(impl__Func_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let func = RefImpl_Func_JSFunction::v8_object(impl__Func_256(this));
        if WasmCapiFunction::IsWasmCapiFunction(Tagged_Object::new_TaggedImpl_1_usize(func.op_deref().base.base)) {
            return Signature_CanonicalValueType::return_count(
                SignatureHelper::GetSig(func) as *const Signature_CanonicalValueType
            );
        }
        let function = Cast_ac58(func, SourceLocation::CurrentIfDebug());
        let data = SharedFunctionInfo::wasm_exported_function_data(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow() as *const JSFunction).op_arrow(),
        );
        let sig = (*vector_WasmFunction::op_index_const(
            &raw const (*WasmTrustedInstanceData::module(
                WasmExportedFunctionData::instance_data(data.op_arrow()).op_arrow(),
            ))
            .functions,
            WasmExportedFunctionData::function_index(data.op_arrow()) as usize,
        ))
        .sig;
        FunctionSig::return_count(sig)
    }
}

pub unsafe fn V8RefValueToWasm(store: *mut StoreImpl, mut value: DirectHandle_Object) -> unique_ptr_Ref_destroyer {
    if IsNull(value.op_deref()) || IsWasmNull(value.op_deref()) {
        return unique_ptr_Ref_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    if IsWasmFuncRef(value.op_deref()) {
        let isolate = StoreImpl::i_isolate(store);
        value = DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(WasmInternalFunction::GetOrCreateExternal(
            direct_handle_WasmInternalFunction_Tagged_WasmInternalFunction(
                WasmFuncRef::internal(
                    Cast_WasmFuncRef_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                ),
                isolate,
            ),
        ));
    }
    RefImpl_Ref_JSReceiver::make(store, Cast_JSReceiver_Object_DirectHandle(value, SourceLocation::CurrentIfDebug()))
}

pub unsafe fn WasmRefToWasmValue(isolate: *mut Isolate, ref_: *const Ref, use_wasm_null: bool) -> Tagged_Object {
    if ref_.is_null() {
        return if use_wasm_null {
            Cast_Object_WasmNull_Tagged(
                FactoryBase_Factory::wasm_null(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
                SourceLocation::CurrentIfDebug(),
            )
        } else {
            Cast_Object_Null_Tagged(
                FactoryBase_Factory::null_value(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
                SourceLocation::CurrentIfDebug(),
            )
        };
    }
    let obj: Tagged_JSReceiver = RefImpl_Ref_JSReceiver::v8_object(impl__Ref_256(ref_)).op_deref();
    if use_wasm_null {
        rt::check!(
            WasmExternalFunction::IsWasmExternalFunction(Tagged_Object::new_TaggedImpl_1_usize(obj.base.base)),
            V8_Fatal,
            c"i::WasmExternalFunction::IsWasmExternalFunction(obj)"
        );
        return Tagged_Object::new_TaggedImpl_1_usize(
            WasmExternalFunction::func_ref(Cast_0faa(obj, SourceLocation::CurrentIfDebug()).op_arrow()).base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(obj.base.base)
}

pub unsafe fn PrepareFunctionData(
    isolate: *mut Isolate,
    function_data: DirectHandle_WasmExportedFunctionData,
    sig: *const CanonicalSig,
) {
    // If the data is already populated, return immediately.
    // TODO(saelo): We need to use full pointer comparison here while not all Code
    // objects have migrated into trusted space.
    if !WasmExportedFunctionData::c_wrapper_code(
        function_data.op_arrow().op_arrow().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    )
    .base
    .base
    .SafeEquals_1(Builtins::code_handle(Isolate::builtins(isolate), builtin::Illegal).op_deref().base.base)
    {
        return;
    }
    // Compile wrapper code.
    let wrapper_code = DirectHandle_Code::new_Code(CompileCWasmEntry(isolate, sig));
    WasmExportedFunctionData::set_c_wrapper_code(
        function_data.op_arrow().op_arrow().op_arrow(),
        wrapper_code.op_deref(),
        UPDATE_WRITE_BARRIER,
    );
    // Compute packed args size.
    WasmExportedFunctionData::set_packed_args_size(
        function_data.op_arrow().op_arrow().op_arrow(),
        CWasmArgumentsPacker::TotalSize(sig),
    );
}

pub unsafe fn PushArgs(
    sig: *const CanonicalSig,
    args: *const vec_Val,
    packer: *mut CWasmArgumentsPacker,
    store: *mut StoreImpl,
) {
    let mut i: usize = 0;
    while i < Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) {
        let type_ = Signature_CanonicalValueType::GetParam(sig as *const Signature_CanonicalValueType, i);
        match type_.base.kind() {
            kI32 => {
                CWasmArgumentsPacker::Push_i32(packer, Val::i32__const(vec_Val::op_index_const(args, i)));
            }
            kI64 => {
                CWasmArgumentsPacker::Push_isize(packer, Val::i64_(vec_Val::op_index_const(args, i)));
            }
            kF32 => {
                CWasmArgumentsPacker::Push_f32(packer, Val::f32__const(vec_Val::op_index_const(args, i)));
            }
            kF64 => {
                CWasmArgumentsPacker::Push_f64(packer, Val::f64__const(vec_Val::op_index_const(args, i)));
            }
            kRef | kRefNull => {
                // TODO(14034): Make sure this works for all heap types.
                CWasmArgumentsPacker::Push_usize(
                    packer,
                    WasmRefToWasmValue(
                        StoreImpl::i_isolate(store),
                        Val::ref_(vec_Val::op_index_const(args, i)),
                        type_.base.use_wasm_null(),
                    )
                    .base
                    .ptr(),
                );
            }
            kS128 => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            kI8 | kI16 | kF16 | kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn PopArgs(
    sig: *const CanonicalSig,
    results: *mut vec_Val,
    packer: *mut CWasmArgumentsPacker,
    store: *mut StoreImpl,
) {
    CWasmArgumentsPacker::Reset(packer);
    let isolate = StoreImpl::i_isolate(store);
    let mut ref_values = DirectHandleVector_Object::new_Isolate(isolate);
    let _ref_values = rt::guard(&raw mut ref_values);
    let mut i: usize = 0;
    while i < Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) {
        let type_ = Signature_CanonicalValueType::GetReturn(sig as *const Signature_CanonicalValueType, i);
        match type_.base.kind() {
            kI32 => {
                {
                    rt::temp!(t_2, Val);
                    *t_2.p() = Val::new_i32(CWasmArgumentsPacker::Pop_i32(packer));
                    let a_1 = t_2.live();
                    Val::op_assign(vec_Val::op_index(results, i), a_1)
                };
            }
            kI64 => {
                {
                    rt::temp!(t_4, Val);
                    *t_4.p() = Val::new_isize(CWasmArgumentsPacker::Pop_isize(packer));
                    let a_3 = t_4.live();
                    Val::op_assign(vec_Val::op_index(results, i), a_3)
                };
            }
            kF32 => {
                {
                    rt::temp!(t_6, Val);
                    *t_6.p() = Val::new_f32(CWasmArgumentsPacker::Pop_f32(packer));
                    let a_5 = t_6.live();
                    Val::op_assign(vec_Val::op_index(results, i), a_5)
                };
            }
            kF64 => {
                {
                    rt::temp!(t_8, Val);
                    *t_8.p() = Val::new_f64(CWasmArgumentsPacker::Pop_f64(packer));
                    let a_7 = t_8.live();
                    Val::op_assign(vec_Val::op_index(results, i), a_7)
                };
            }
            kRef | kRefNull => {
                let raw = CWasmArgumentsPacker::Pop_usize(packer);
                DirectHandleVector_Object::emplace_back_Tagged_Object_Isolate_ptr_ref(
                    &raw mut ref_values,
                    Tagged_Object::new_usize(raw),
                    isolate,
                );
            }
            kS128 => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            kI8 | kI16 | kF16 | kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    if DirectHandleVector_Object::empty(&raw const ref_values) {
        return;
    }
    let mut ref_index: usize = 0;
    let mut i: usize = 0;
    while i < Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) {
        if Signature_CanonicalValueType::GetReturn(sig as *const Signature_CanonicalValueType, i).base.is_ref() {
            // TODO(14034): Make sure this works for all heap types.
            {
                rt::temp!(t_10, unique_ptr_Ref_destroyer);
                rt::temp!(t_11, Val);
                *t_10.p() =
                    V8RefValueToWasm(store, *DirectHandleVector_Object::op_index(&raw mut ref_values, ref_index));
                *t_11.p() = Val::new_unique_ptr_Ref_destroyer_ref(t_10.live());
                let a_9 = t_11.live();
                Val::op_assign(vec_Val::op_index(results, i), a_9)
            };
            ref_index = ref_index.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn CallWasmCapiFunction(
    data: Tagged_WasmCapiFunctionData,
    args: *const vec_Val,
    results: *mut vec_Val,
) -> unique_ptr_Trap_destroyer {
    let mut func_data = CppGCManaged_FuncData::ptr(
        Cast_7fed(WasmCapiFunctionData::embedder_data(data.op_arrow()), SourceLocation::CurrentIfDebug()).op_arrow(),
    );
    let _func_data = rt::guard(&raw mut func_data);
    if (*CppGCManaged_FuncData_Ptr::op_arrow(&raw mut func_data)).kind as i32 == FuncData::kCallback as i32 {
        return rt::known((*CppGCManaged_FuncData_Ptr::op_arrow(&raw mut func_data)).callback)(args, results);
    }
    rt::known(*(*CppGCManaged_FuncData_Ptr::op_arrow(&raw mut func_data)).callback_with_env())(
        (*CppGCManaged_FuncData_Ptr::op_arrow(&raw mut func_data)).env,
        args,
        results,
    )
}

pub unsafe fn GetProperException(
    isolate: *mut Isolate,
    maybe_exception: DirectHandle_Object,
) -> DirectHandle_JSReceiver {
    if IsJSReceiver(maybe_exception.op_deref()) {
        return Cast_JSReceiver_Object_DirectHandle(maybe_exception, SourceLocation::CurrentIfDebug());
    }
    if IsTerminationException(maybe_exception.op_deref()) {
        let mut string = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            c"TerminationException".as_ptr(),
            allocation_type::kYoung,
        ));
        return DirectHandle_JSReceiver::new_JSObject(
            Factory::NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
                Isolate::factory(isolate),
                DirectHandle_JSFunction::new_JSFunction(Isolate::error_function(isolate)),
                string,
                DirectHandle_Object::new(),
            ),
        );
    }
    let maybe_string = Object::ToString_Object_DirectHandle(isolate, maybe_exception);
    let mut string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(Isolate::factory(
        isolate,
    )
        as *mut FactoryBase_Factory));
    if !maybe_string.ToHandle_String_(&raw mut string) {
        // If converting the {maybe_exception} to string threw another exception,
        // just give up and leave {string} as the empty string.
        Isolate::clear_exception(isolate);
    }
    // {NewError} cannot fail when its input is a plain String, so we always
    // get an Error object here.
    DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_JSObject_Handle(
        Factory::NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::error_function(isolate)),
            string,
            DirectHandle_Object::new(),
        ),
        SourceLocation::CurrentIfDebug(),
    ))
}

impl Func {
    pub unsafe fn call(this: *const Self, args: *const vec_Val, results: *mut vec_Val) -> unique_ptr_Trap_destroyer {
        let func = impl__Func_256(this);
        let store = RefImpl_Func_JSFunction::store(func);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let raw_function_data = SharedFunctionInfo::GetTrustedData(
            JSFunction::shared(RefImpl_Func_JSFunction::v8_object(func).op_arrow().op_arrow().op_arrow()).op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        );
        // WasmCapiFunctions can be called directly.
        let mut data = Tagged_WasmCapiFunctionData::new();
        if TryCast_a155(raw_function_data, &raw mut data) {
            return CallWasmCapiFunction(data, args, results);
        }
        let function_data = DirectHandle_WasmExportedFunctionData::new(
            SbxCast_0230(raw_function_data, SourceLocation::CurrentIfDebug()),
            isolate,
        );
        let instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
            WasmExportedFunctionData::instance_data(function_data.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let function_index = WasmExportedFunctionData::function_index(function_data.op_arrow().op_arrow().op_arrow());
        let module = WasmTrustedInstanceData::module(instance_data.op_arrow().op_arrow().op_arrow());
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
        let wrapper_code = DirectHandle_Code::new_Tagged_Code_Isolate_ptr(
            WasmExportedFunctionData::c_wrapper_code(
                function_data.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        let call_target = WasmInternalFunction::call_target(
            WasmFunctionData::internal(function_data.op_arrow().op_arrow().op_arrow() as *const WasmFunctionData)
                .op_arrow(),
        );
        rt::large!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(
            packer,
            WasmExportedFunctionData::packed_args_size(function_data.op_arrow().op_arrow().op_arrow()) as usize,
        );
        let _packer = rt::guard(packer);
        PushArgs(sig, args, packer, store);
        let mut object_ref = DirectHandle_Object::new();
        if function_index < (*module).num_imported_functions as i32 {
            object_ref = direct_handle_Object(
                WasmDispatchTableForImports::implicit_arg(
                    WasmTrustedInstanceData::dispatch_table_for_imports(instance_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow(),
                    function_index,
                ),
                isolate,
            );
            if Is_WasmImportData_Object(object_ref.op_deref()) {
                let import_data =
                    TrustedCast_WasmImportData_Object_Tagged(object_ref.op_deref(), SourceLocation::CurrentIfDebug());
                let jsfunc = Cast_JSFunction_61d8(
                    WasmImportData::callable(import_data.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
                let mut data = SharedFunctionInfo::GetTrustedData(
                    JSFunction::shared(jsfunc.op_arrow()).op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                );
                let mut trusted_data = Tagged_WasmCapiFunctionData::new();
                if TryCast_a155(data, &raw mut trusted_data) {
                    return CallWasmCapiFunction(trusted_data, args, results);
                }
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
        } else {
            rt::check!(
                WasmTrustedInstanceData::has_instance_object(instance_data.op_arrow().op_arrow().op_arrow()),
                V8_Fatal,
                c"instance_data->has_instance_object()"
            );
            object_ref = DirectHandle_Object::new_WasmInstanceObject(direct_handle_WasmInstanceObject(
                WasmTrustedInstanceData::instance_object(instance_data.op_arrow().op_arrow().op_arrow()),
                isolate,
            ));
        }
        Execution::CallWasm(isolate, wrapper_code, call_target, object_ref, CWasmArgumentsPacker::argv(packer));
        if Isolate::has_exception(isolate) {
            let exception = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
            Isolate::clear_exception(isolate);
            return RefImpl_Trap_JSReceiver::make(store, GetProperException(isolate, exception));
        }
        PopArgs(sig, results, packer, store);
        unique_ptr_Trap_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl FuncData {
    pub unsafe fn v8_callback(host_data_foreign: usize, argv: usize) -> usize {
        let mut self_ = CppGCManaged_FuncData::ptr(
            Cast_b14c(Tagged_Object::new_usize(host_data_foreign), SourceLocation::CurrentIfDebug()).op_arrow(),
        );
        let _self = rt::guard(&raw mut self_);
        let store = impl__Store((*CppGCManaged_FuncData_Ptr::op_arrow(&raw mut self_)).store);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _scope = rt::scoped(HandleScope::new(isolate));
        Isolate::set_context(
            isolate,
            Tagged_Context::new_NativeContext(
                Utils::OpenDirectHandle_Context_ptr(Local_Context::op_deref(&StoreImpl::context(store)), false)
                    .op_deref(),
            ),
        );
        let param_types: *const vec_unique_ptr_ValType_destroyer =
            FuncType::params((*CppGCManaged_FuncData_Ptr::op_arrow(&raw mut self_)).type_.op_arrow());
        let result_types: *const vec_unique_ptr_ValType_destroyer =
            FuncType::results((*CppGCManaged_FuncData_Ptr::op_arrow(&raw mut self_)).type_.op_arrow());
        let num_param_types = vec_unique_ptr_ValType_destroyer::size(param_types) as i32;
        let num_result_types = vec_unique_ptr_ValType_destroyer::size(result_types) as i32;
        let mut params = rt::room!(vec_Val);
        vec_Val::make_uninitialized(&raw mut params, num_param_types as usize);
        let _params = rt::guard(&raw mut params);
        let mut results = rt::room!(vec_Val);
        vec_Val::make_uninitialized(&raw mut results, num_result_types as usize);
        let _results = rt::guard(&raw mut results);
        let mut ref_params = DirectHandleVector_Object::new_Isolate(isolate);
        let _ref_params = rt::guard(&raw mut ref_params);
        let mut p = argv;
        for i in 0..num_param_types {
            match ValType::kind((*vec_unique_ptr_ValType_destroyer::op_index_const(param_types, i as usize)).op_arrow())
            {
                val_kind::I32 => {
                    {
                        rt::temp!(t_2, Val);
                        *t_2.p() = Val::new_i32(ReadUnalignedValue_i32(p));
                        let a_1 = t_2.live();
                        Val::op_assign(vec_Val::op_index(&raw mut params, i as usize), a_1)
                    };
                    p = p.wrapping_add(4);
                }
                val_kind::I64 => {
                    {
                        rt::temp!(t_4, Val);
                        *t_4.p() = Val::new_isize(ReadUnalignedValue_isize(p));
                        let a_3 = t_4.live();
                        Val::op_assign(vec_Val::op_index(&raw mut params, i as usize), a_3)
                    };
                    p = p.wrapping_add(8);
                }
                val_kind::F32 => {
                    {
                        rt::temp!(t_6, Val);
                        *t_6.p() = Val::new_f32(ReadUnalignedValue_f32(p));
                        let a_5 = t_6.live();
                        Val::op_assign(vec_Val::op_index(&raw mut params, i as usize), a_5)
                    };
                    p = p.wrapping_add(4);
                }
                val_kind::F64 => {
                    {
                        rt::temp!(t_8, Val);
                        *t_8.p() = Val::new_f64(ReadUnalignedValue_f64(p));
                        let a_7 = t_8.live();
                        Val::op_assign(vec_Val::op_index(&raw mut params, i as usize), a_7)
                    };
                    p = p.wrapping_add(8);
                }
                val_kind::EXTERNREF | val_kind::FUNCREF => {
                    let raw = ReadUnalignedValue_usize(p);
                    p = p.wrapping_add(size_of::<usize>());
                    DirectHandleVector_Object::emplace_back_Tagged_Object_Isolate_ptr_ref(
                        &raw mut ref_params,
                        Tagged_Object::new_usize(raw),
                        isolate,
                    );
                }
                _ => {}
            }
        }
        if !DirectHandleVector_Object::empty(&raw const ref_params) {
            let mut ref_index: usize = 0;
            for i in 0..num_param_types {
                if ValType::is_ref(
                    (*vec_unique_ptr_ValType_destroyer::op_index_const(param_types, i as usize)).op_arrow(),
                ) {
                    {
                        rt::temp!(t_10, unique_ptr_Ref_destroyer);
                        rt::temp!(t_11, Val);
                        *t_10.p() = V8RefValueToWasm(
                            store,
                            *DirectHandleVector_Object::op_index(&raw mut ref_params, ref_index),
                        );
                        *t_11.p() = Val::new_unique_ptr_Ref_destroyer_ref(t_10.live());
                        let a_9 = t_11.live();
                        Val::op_assign(vec_Val::op_index(&raw mut params, i as usize), a_9)
                    };
                    ref_index = ref_index.wrapping_add(1);
                }
            }
        }
        let mut trap = unique_ptr_Trap_destroyer::new_destroyer_0();
        let _trap = rt::guard(&raw mut trap);
        if (*CppGCManaged_FuncData_Ptr::op_arrow(&raw mut self_)).kind as i32 == Self::kCallbackWithEnv as i32 {
            unique_ptr_Trap_destroyer::op_assign_unique_ptr_Trap_destroyer_ref(
                &raw mut trap,
                &mut rt::scoped(
                    rt::known(*(*CppGCManaged_FuncData_Ptr::op_arrow(&raw mut self_)).callback_with_env())(
                        (*CppGCManaged_FuncData_Ptr::op_arrow(&raw mut self_)).env,
                        &raw const params,
                        &raw mut results,
                    ),
                )
                .0,
            );
        } else {
            unique_ptr_Trap_destroyer::op_assign_unique_ptr_Trap_destroyer_ref(
                &raw mut trap,
                &mut rt::scoped(rt::known((*CppGCManaged_FuncData_Ptr::op_arrow(&raw mut self_)).callback)(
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
                    RefImpl_Trap_JSReceiver::v8_object(impl__Trap(trap.get())).op_deref().base.base,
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
                (*vec_unique_ptr_ValType_destroyer::op_index_const(result_types, i as usize)).op_arrow(),
            ) {
                val_kind::I32 => {
                    WriteUnalignedValue_i32(p, Val::i32__const(vec_Val::op_index(&raw mut results, i as usize)));
                    p = p.wrapping_add(4);
                }
                val_kind::I64 => {
                    WriteUnalignedValue_isize(p, Val::i64_(vec_Val::op_index(&raw mut results, i as usize)));
                    p = p.wrapping_add(8);
                }
                val_kind::F32 => {
                    WriteUnalignedValue_f32(p, Val::f32__const(vec_Val::op_index(&raw mut results, i as usize)));
                    p = p.wrapping_add(4);
                }
                val_kind::F64 => {
                    WriteUnalignedValue_f64(p, Val::f64__const(vec_Val::op_index(&raw mut results, i as usize)));
                    p = p.wrapping_add(8);
                }
                val_kind::EXTERNREF | val_kind::FUNCREF => {
                    let use_wasm_null: bool = ValType::kind(
                        (*vec_unique_ptr_ValType_destroyer::op_index_const(result_types, i as usize)).op_arrow(),
                    ) == val_kind::FUNCREF;
                    WriteUnalignedValue_usize(
                        p,
                        WasmRefToWasmValue(
                            isolate,
                            Val::ref_(vec_Val::op_index(&raw mut results, i as usize)),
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
        let p_1 = impl__Global(this);
        if !p_1.is_null() {
            RefImpl_Global_WasmGlobalObject::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_Global_destroyer {
        RefImpl_Global_WasmGlobalObject::copy(impl__Global_256(this))
    }

    pub unsafe fn make(
        store_abs: *mut Store,
        type_: *const GlobalType,
        val: *const Val,
    ) -> unique_ptr_Global_destroyer {
        let store = impl__Store(store_abs);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let isolate = StoreImpl::i_isolate(store);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        CheckAndHandleInterrupts(isolate);
        let i_type = WasmValKindToV8(ValType::kind(GlobalType::content(type_)));
        let is_mutable: bool = GlobalType::mutability(type_) == mutability::VAR;
        let offset: i32 = 0;
        let obj: DirectHandle_WasmGlobalObject = WasmGlobalObject::New(
            isolate,
            DirectHandle_WasmTrustedInstanceData::new(),
            MaybeDirectHandle_Union_ByteArray_FixedArray::new(),
            i_type,
            offset,
            is_mutable,
            MaybeDirectHandle_Map::new(),
        )
        .ToHandleChecked();
        let mut global = RefImpl_Global_WasmGlobalObject::make(store, obj);
        let _global = rt::guard(&raw mut global);
        Self::set(global.op_arrow(), val);
        _global.forget();
        global
    }

    pub unsafe fn type_(this: *const Self) -> unique_ptr_GlobalType_destroyer {
        let v8_global = RefImpl_Global_WasmGlobalObject::v8_object(impl__Global_256(this));
        let kind =
            V8ValueTypeToWasm_ValueType(WasmGlobalObject::unsafe_type(v8_global.op_arrow().op_arrow().op_arrow()));
        let mutability: Mutability = if WasmGlobalObject::is_mutable(v8_global.op_arrow().op_arrow().op_arrow()) != 0 {
            mutability::VAR
        } else {
            mutability::CONST
        };
        GlobalType::make(&mut rt::scoped(ValType::make(kind)).0, mutability)
    }

    pub unsafe fn get(ret: *mut Val, this: *const Self) {
        let isolate = RefImpl_Global_WasmGlobalObject::isolate(impl__Global_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let v8_global = RefImpl_Global_WasmGlobalObject::v8_object(impl__Global_256(this));
        match WasmGlobalObject::unsafe_type(v8_global.op_arrow().op_arrow().op_arrow()).base.kind() as i32 {
            1 /* kI32 */ => {
                *ret = Val::new_i32(WasmGlobalObject::GetI32(v8_global.op_arrow().op_arrow().op_arrow()));
                return;
            }
            2 /* kI64 */ => {
                *ret = Val::new_isize(WasmGlobalObject::GetI64(v8_global.op_arrow().op_arrow().op_arrow()));
                return;
            }
            3 /* kF32 */ => {
                *ret = Val::new_f32(WasmGlobalObject::GetF32(v8_global.op_arrow().op_arrow().op_arrow()));
                return;
            }
            4 /* kF64 */ => {
                *ret = Val::new_f64(WasmGlobalObject::GetF64(v8_global.op_arrow().op_arrow().op_arrow()));
                return;
            }
            9 /* kRef */ | 10 /* kRefNull */ => {
                // TODO(14034): Handle types other than funcref and externref if needed.
                let store = RefImpl_Global_WasmGlobalObject::store(impl__Global_256(this));
                let _scope = rt::scoped(HandleScope::new(StoreImpl::i_isolate(store)));
                *ret = { Val::new_unique_ptr_Ref_destroyer_ref(&mut rt::scoped(V8RefValueToWasm(store, WasmGlobalObject::GetRef(v8_global.op_arrow().op_arrow().op_arrow()))).0) };
                return;
            }
            5 /* kS128 */ => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            6 /* kI8 */ | 7 /* kI16 */ | 8 /* kF16 */ | 0 /* kVoid */ | 11 /* kTop */ | 12 /* kBottom */ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn set(this: *mut Self, val: *const Val) {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(
            RefImpl_Global_WasmGlobalObject::store(impl__Global(this)),
        )));
        let v8_global = RefImpl_Global_WasmGlobalObject::v8_object(impl__Global(this));
        match Val::kind(val) {
            val_kind::I32 => {
                WasmGlobalObject::SetI32(v8_global.op_arrow().op_arrow().op_arrow(), Val::i32__const(val));
            }
            val_kind::I64 => {
                WasmGlobalObject::SetI64(v8_global.op_arrow().op_arrow().op_arrow(), Val::i64_(val));
            }
            val_kind::F32 => {
                WasmGlobalObject::SetF32(v8_global.op_arrow().op_arrow().op_arrow(), Val::f32__const(val));
            }
            val_kind::F64 => {
                WasmGlobalObject::SetF64(v8_global.op_arrow().op_arrow().op_arrow(), Val::f64__const(val));
            }
            val_kind::EXTERNREF | val_kind::FUNCREF => {
                let isolate = StoreImpl::i_isolate(RefImpl_Global_WasmGlobalObject::store(impl__Global(this)));
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                let internal = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    WasmRefToWasmValue(
                        isolate,
                        Val::ref_(val),
                        WasmGlobalObject::unsafe_type(v8_global.op_arrow().op_arrow().op_arrow()).base.use_wasm_null(),
                    ),
                    isolate,
                );
                WasmGlobalObject::SetRef(v8_global.op_arrow().op_arrow().op_arrow(), internal);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

impl Table {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__Table(this);
        if !p_1.is_null() {
            RefImpl_Table_WasmTableObject::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_Table_destroyer {
        RefImpl_Table_WasmTableObject::copy(impl__Table_256(this))
    }

    pub unsafe fn make(store_abs: *mut Store, type_: *const TableType, ref_: *const Ref) -> unique_ptr_Table_destroyer {
        let store = impl__Store(store_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _scope = rt::scoped(HandleScope::new(isolate));
        CheckAndHandleInterrupts(isolate);
        // Get "element".
        let mut i_type = ValueType::new();
        let mut canonical_type = CanonicalValueType::new();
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
        let limits: *const Limits = TableType::limits(type_);
        let minimum = (*limits).min;
        if minimum > max_table_init_entries() {
            return unique_ptr_Table_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let maximum = (*limits).max;
        let mut has_maximum: bool = false;
        if maximum != Limits::new(0, u32::MAX).max {
            has_maximum = true;
            if maximum < minimum {
                return unique_ptr_Table_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            if maximum > max_table_init_entries() {
                return unique_ptr_Table_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
        }
        let initial_value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            WasmRefToWasmValue(isolate, ref_, i_type.base.use_wasm_null()),
            isolate,
        );
        let table_obj = WasmTableObject::New(
            isolate,
            DirectHandle_WasmTrustedInstanceData::new(),
            i_type,
            canonical_type,
            minimum,
            has_maximum,
            maximum as usize,
            initial_value,
            address_type::kI32,
            std::ptr::null_mut::<DirectHandle_WasmDispatchTable>(),
            MaybeDirectHandle_Map::new(),
        );
        RefImpl_Table_WasmTableObject::make(store, table_obj)
    }

    pub unsafe fn type_(this: *const Self) -> unique_ptr_TableType_destroyer {
        let table = RefImpl_Table_WasmTableObject::v8_object(impl__Table_256(this));
        let min = WasmTableObject::current_length(table.op_arrow().op_arrow().op_arrow()) as u32;
        // Note: The C-API is not updated for memory64 yet; limits use uint32_t. Thus
        // truncate the actual declared maximum to kMaxUint32.
        let max = (kMaxUInt32 as usize).min(optional_usize::value_or_u32_ref(
            &mut WasmTableObject::maximum_length_u64(table.op_arrow().op_arrow().op_arrow()),
            kMaxUInt32_.p(),
        )) as u32;
        let mut kind: ValKind = 0;
        match WasmTableObject::unsafe_type(table.op_arrow().op_arrow().op_arrow()).base.raw_bit_field() {
            5189 => {
                kind = val_kind::FUNCREF;
            }
            6149 => {
                kind = val_kind::EXTERNREF;
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        TableType::make(&mut rt::scoped(ValType::make(kind)).0, Limits::new(min, max))
    }

    pub unsafe fn get(this: *const Self, index: u32) -> unique_ptr_Ref_destroyer {
        let isolate = RefImpl_Table_WasmTableObject::isolate(impl__Table_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let table = RefImpl_Table_WasmTableObject::v8_object(impl__Table_256(this));
        if index >= WasmTableObject::current_length(table.op_arrow().op_arrow().op_arrow()) as u32 {
            return unique_ptr_Ref_destroyer::new_destroyer_0();
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let result = WasmTableObject::Get(isolate, table, index);
        V8RefValueToWasm(RefImpl_Table_WasmTableObject::store(impl__Table_256(this)), result)
    }

    pub unsafe fn set(this: *mut Self, index: u32, ref_: *const Ref) -> bool {
        let isolate = RefImpl_Table_WasmTableObject::isolate(impl__Table(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let table = RefImpl_Table_WasmTableObject::v8_object(impl__Table(this));
        if index >= WasmTableObject::current_length(table.op_arrow().op_arrow().op_arrow()) as u32 {
            return false;
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let obj_as_wasm = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            WasmRefToWasmValue(
                isolate,
                ref_,
                WasmTableObject::unsafe_type(table.op_arrow().op_arrow().op_arrow()).base.use_wasm_null(),
            ),
            isolate,
        );
        let dispatch_table = DirectHandle_WasmDispatchTable::new_Tagged_WasmDispatchTable(
            WasmTableObject::trusted_dispatch_table(
                table.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        WasmTableObject::Set(isolate, table, dispatch_table, index, obj_as_wasm);
        true
    }

    pub unsafe fn size(this: *const Self) -> u32 {
        let isolate = RefImpl_Table_WasmTableObject::isolate(impl__Table_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        WasmTableObject::current_length(
            RefImpl_Table_WasmTableObject::v8_object(impl__Table_256(this)).op_arrow().op_arrow().op_arrow(),
        ) as u32
    }

    pub unsafe fn grow(this: *mut Self, delta: u32, ref_: *const Ref) -> bool {
        let isolate = RefImpl_Table_WasmTableObject::isolate(impl__Table(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let table = RefImpl_Table_WasmTableObject::v8_object(impl__Table(this));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let obj_as_wasm = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            WasmRefToWasmValue(
                isolate,
                ref_,
                WasmTableObject::unsafe_type(table.op_arrow().op_arrow().op_arrow()).base.use_wasm_null(),
            ),
            isolate,
        );
        let dispatch_table = DirectHandle_WasmDispatchTable::new_Tagged_WasmDispatchTable(
            WasmTableObject::trusted_dispatch_table(
                table.op_arrow().op_arrow().op_arrow(),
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
        let p_1 = impl__Memory(this);
        if !p_1.is_null() {
            RefImpl_Memory_WasmMemoryObject::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_Memory_destroyer {
        RefImpl_Memory_WasmMemoryObject::copy(impl__Memory_256(this))
    }

    pub unsafe fn make(store_abs: *mut Store, type_: *const MemoryType) -> unique_ptr_Memory_destroyer {
        let store = impl__Store(store_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _scope = rt::scoped(HandleScope::new(isolate));
        CheckAndHandleInterrupts(isolate);
        let limits: *const Limits = MemoryType::limits(type_);
        let minimum = (*limits).min;
        // The max_mem_pages limit is only spec'ed for JS embeddings, so we'll
        // directly use the maximum pages limit here.
        if minimum as usize > kSpecMaxMemory32Pages {
            return unique_ptr_Memory_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let maximum = (*limits).max;
        if maximum != Limits::new(0, u32::MAX).max {
            if maximum < minimum {
                return unique_ptr_Memory_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            if maximum as usize > kSpecMaxMemory32Pages {
                return unique_ptr_Memory_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
        }
        // TODO(wasm+): Support shared memory and memory64.
        let shared = SharedFlag::base_new_bool_ref_758fd(false);
        let address_type: AddressType = address_type::kI32;
        let mut memory_obj = DirectHandle_WasmMemoryObject::new();
        if !WasmMemoryObject::New(
            isolate,
            minimum as i32,
            maximum as i32,
            shared,
            address_type,
            MaybeDirectHandle_Map::new(),
        )
        .ToHandle_WasmMemoryObject(&raw mut memory_obj)
        {
            return unique_ptr_Memory_destroyer::new_destroyer_0();
        }
        RefImpl_Memory_WasmMemoryObject::make(store, memory_obj)
    }

    pub unsafe fn type_(this: *const Self) -> unique_ptr_MemoryType_destroyer {
        let isolate = RefImpl_Memory_WasmMemoryObject::isolate(impl__Memory_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let memory = RefImpl_Memory_WasmMemoryObject::v8_object(impl__Memory_256(this));
        let min = (BackingStore::byte_length(
            CppGCManaged_BackingStore_Ptr::op_arrow(
                &mut rt::scoped(WasmMemoryObject::backing_store(memory.op_arrow().op_arrow().op_arrow())).0,
            ),
            memory_order_relaxed,
        ) / kWasmPageSize) as u32;
        let max: u32 = if WasmMemoryObject::has_maximum_pages(memory.op_arrow().op_arrow().op_arrow()) {
            WasmMemoryObject::maximum_pages(memory.op_arrow().op_arrow().op_arrow()) as u32
        } else {
            0xFFFFFFFF
        };
        MemoryType::make(Limits::new(min, max))
    }

    pub unsafe fn data(this: *const Self) -> *mut i8 {
        let isolate = RefImpl_Memory_WasmMemoryObject::isolate(impl__Memory_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        BackingStore::buffer_start(CppGCManaged_BackingStore_Ptr::op_arrow(
            &mut rt::scoped(WasmMemoryObject::backing_store(
                RefImpl_Memory_WasmMemoryObject::v8_object(impl__Memory_256(this)).op_arrow().op_arrow().op_arrow(),
            ))
            .0,
        )) as *mut i8
    }

    pub unsafe fn data_size(this: *const Self) -> usize {
        let isolate = RefImpl_Memory_WasmMemoryObject::isolate(impl__Memory_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        BackingStore::byte_length(
            CppGCManaged_BackingStore_Ptr::op_arrow(
                &mut rt::scoped(WasmMemoryObject::backing_store(
                    RefImpl_Memory_WasmMemoryObject::v8_object(impl__Memory_256(this)).op_arrow().op_arrow().op_arrow(),
                ))
                .0,
            ),
            memory_order_relaxed,
        )
    }

    pub unsafe fn size(this: *const Self) -> u32 {
        let isolate = RefImpl_Memory_WasmMemoryObject::isolate(impl__Memory_256(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        (BackingStore::byte_length(
            CppGCManaged_BackingStore_Ptr::op_arrow(
                &mut rt::scoped(WasmMemoryObject::backing_store(
                    RefImpl_Memory_WasmMemoryObject::v8_object(impl__Memory_256(this)).op_arrow().op_arrow().op_arrow(),
                ))
                .0,
            ),
            memory_order_relaxed,
        ) / kWasmPageSize) as u32
    }

    pub unsafe fn grow(this: *mut Self, delta: u32) -> bool {
        let isolate = RefImpl_Memory_WasmMemoryObject::isolate(impl__Memory(this));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut crate::include::v8_isolate::Isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let memory = RefImpl_Memory_WasmMemoryObject::v8_object(impl__Memory(this));
        let old = WasmMemoryObject::Grow(isolate, memory, delta, grow_mode::kGrowBy);
        old != -1
    }
}

impl Instance {
    pub unsafe fn destroy(this: *mut Self) {
        let p_1 = impl__Instance(this);
        if !p_1.is_null() {
            RefImpl_Instance_WasmInstanceObject::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    pub unsafe fn copy(this: *const Self) -> unique_ptr_Instance_destroyer {
        RefImpl_Instance_WasmInstanceObject::copy(impl__Instance_256(this))
    }

    pub unsafe fn make(
        store_abs: *mut Store,
        module_abs: *const Module,
        imports: *const vec_Extern_ptr,
        trap: *mut unique_ptr_Trap_destroyer,
    ) -> unique_ptr_Instance_destroyer {
        let store = impl__Store(store_abs);
        let module = impl__Module_256(module_abs);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        CheckAndHandleInterrupts(isolate);
        if !trap.is_null() {
            unique_ptr_Trap_destroyer::op_assign(trap, std::ptr::null_mut::<rt::c_void>());
        }
        let mut import_types = rt::room!(vec_unique_ptr_ImportType_destroyer);
        Module::imports(&raw mut import_types, module_abs);
        let _import_types = rt::guard(&raw mut import_types);
        let imports_obj = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut i: usize = 0;
        while i < vec_unique_ptr_ImportType_destroyer::size(&raw const import_types) {
            {
                let type_: *mut ImportType =
                    (*vec_unique_ptr_ImportType_destroyer::op_index(&raw mut import_types, i)).get();
                let module_str = VecToString(isolate, ImportType::module(type_));
                let name_str = VecToString(isolate, ImportType::name(type_));
                let mut module_obj = DirectHandle_JSObject::new();
                let mut module_it = rt::room!(LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                    &raw mut module_it,
                    isolate,
                    DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(imports_obj),
                    DirectHandle_Name::new_String__DirectHandle_String_(module_str),
                    LookupIterator::OWN_SKIP_INTERCEPTOR,
                );
                if Maybe_bool::ToChecked(&JSReceiver::HasProperty(&raw mut module_it)) {
                    module_obj = DirectHandle_JSObject::new_JSObject(Cast_JSObject_Object_Handle(
                        Object::GetProperty(&raw mut module_it, false).ToHandleChecked(),
                        SourceLocation::CurrentIfDebug(),
                    ));
                } else {
                    module_obj = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
                        Isolate::factory(isolate),
                        DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
                        allocation_type::kYoung,
                        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                    ));
                    ignore_MaybeHandle_Object(Object::SetProperty_Isolate_ptr(
                        isolate,
                        DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(imports_obj),
                        DirectHandle_Name::new_String__DirectHandle_String_(module_str),
                        DirectHandle_Object::new_JSObject_DirectHandle_JSObject(module_obj),
                        store_origin::kMaybeKeyed,
                        Nothing_ShouldThrow(),
                    ));
                }
                ignore_MaybeHandle_Object(Object::SetProperty_Isolate_ptr(
                    isolate,
                    DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(module_obj),
                    DirectHandle_Name::new_String__DirectHandle_String_(name_str),
                    DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(RefImpl_Extern_JSReceiver::v8_object(
                        impl__Extern(*vec_Extern_ptr::op_index_const(imports, i)),
                    )),
                    store_origin::kMaybeKeyed,
                    Nothing_ShouldThrow(),
                ));
            }
            i = i.wrapping_add(1);
        }
        let mut thrower = rt::room!(ErrorThrower);
        ErrorThrower::ctor(&raw mut thrower, isolate, c"instantiation".as_ptr());
        let _thrower = rt::guard(&raw mut thrower);
        let instance_obj = WasmEngine::SyncInstantiate(
            GetWasmEngine(),
            isolate,
            &raw mut thrower,
            RefImpl_Module_WasmModuleObject::v8_object(module),
            MaybeDirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(imports_obj),
            MaybeDirectHandle_Map::new(),
        );
        if !trap.is_null() {
            if ErrorThrower::error(&raw const thrower) {
                unique_ptr_Trap_destroyer::op_assign_unique_ptr_Trap_destroyer_ref(
                    trap,
                    &mut rt::scoped(RefImpl_Trap_JSReceiver::make(
                        store,
                        GetProperException(
                            isolate,
                            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(ErrorThrower::Reify(
                                &raw mut thrower,
                            )),
                        ),
                    ))
                    .0,
                );
                return unique_ptr_Instance_destroyer::new_destroyer_0();
            } else if Isolate::has_exception(isolate) {
                let maybe_exception =
                    DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
                unique_ptr_Trap_destroyer::op_assign_unique_ptr_Trap_destroyer_ref(
                    trap,
                    &mut rt::scoped(RefImpl_Trap_JSReceiver::make(store, GetProperException(isolate, maybe_exception)))
                        .0,
                );
                Isolate::clear_exception(isolate);
                return unique_ptr_Instance_destroyer::new_destroyer_0();
            }
        } else if instance_obj.is_null() {
            // If no {trap} output is specified, silently swallow all errors.
            ErrorThrower::Reset(&raw mut thrower);
            Isolate::clear_exception(isolate);
            return unique_ptr_Instance_destroyer::new_destroyer_0();
        }
        RefImpl_Instance_WasmInstanceObject::make(store, instance_obj.ToHandleChecked())
    }
}

pub unsafe fn GetInstance(
    store: *mut StoreImpl,
    instance: DirectHandle_WasmInstanceObject,
) -> unique_ptr_Instance_destroyer {
    RefImpl_Instance_WasmInstanceObject::make(store, instance)
}

impl Instance {
    pub unsafe fn exports(ret: *mut vec_unique_ptr_Extern_destroyer, this: *const Self) {
        let instance = impl__Instance_256(this);
        let store = RefImpl_Instance_WasmInstanceObject::store(instance);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(StoreImpl::isolate(store)));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        CheckAndHandleInterrupts(isolate);
        let instance_obj = RefImpl_Instance_WasmInstanceObject::v8_object(instance);
        let module_obj = DirectHandle_WasmModuleObject::new_Tagged_WasmModuleObject(
            WasmInstanceObject::module_object(instance_obj.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let exports_obj = DirectHandle_JSObject::new_Tagged_JSObject(
            Cast_JSObject_JSObject_Tagged(
                WasmInstanceObject::exports_object(instance_obj.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut export_types = rt::room!(vec_unique_ptr_ExportType_destroyer);
        ExportsImpl(&raw mut export_types, module_obj);
        let _export_types = rt::guard(&raw mut export_types);
        let mut exports = rt::room!(vec_unique_ptr_Extern_destroyer);
        vec_unique_ptr_Extern_destroyer::make_uninitialized(
            &raw mut exports,
            vec_unique_ptr_ExportType_destroyer::size(&raw const export_types),
        );
        let _exports = rt::guard(&raw mut exports);
        if !vec_unique_ptr_Extern_destroyer::to_bool(&raw const exports) {
            vec_unique_ptr_Extern_destroyer::invalid(ret);
            return;
        }
        let mut i: usize = 0;
        while i < vec_unique_ptr_ExportType_destroyer::size(&raw const export_types) {
            let name: *const Name =
                ExportType::name((*vec_unique_ptr_ExportType_destroyer::op_index(&raw mut export_types, i)).op_arrow());
            let name_str = VecToString(isolate, name);
            let obj = DirectHandle_Object::new_Object(
                Object::GetProperty_Isolate_ptr(
                    isolate,
                    DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(exports_obj),
                    DirectHandle_Name::new_String__DirectHandle_String_(name_str),
                )
                .ToHandleChecked(),
            );
            let type_ = ExportType::type_(
                (*vec_unique_ptr_ExportType_destroyer::op_index(&raw mut export_types, i)).op_arrow(),
            );
            match ExternType::kind(type_) {
                extern_kind::FUNC => {
                    {
                        rt::temp!(t_2, unique_ptr_Func_destroyer);
                        *t_2.p() = RefImpl_Func_JSFunction::make(
                            store,
                            DirectHandle_JSFunction::new_WasmExternalFunction(Cast_fc3d(
                                obj,
                                SourceLocation::CurrentIfDebug(),
                            )),
                        );
                        let a_1 = t_2.live();
                        unique_ptr_Extern_destroyer::op_assign_Func_destroyer_void_void(
                            vec_unique_ptr_Extern_destroyer::op_index(&raw mut exports, i),
                            a_1,
                        )
                    };
                }
                extern_kind::GLOBAL => {
                    {
                        rt::temp!(t_4, unique_ptr_Global_destroyer);
                        *t_4.p() = RefImpl_Global_WasmGlobalObject::make(
                            store,
                            Cast_WasmGlobalObject_256b(obj, SourceLocation::CurrentIfDebug()),
                        );
                        let a_3 = t_4.live();
                        unique_ptr_Extern_destroyer::op_assign_Global_destroyer_void_void(
                            vec_unique_ptr_Extern_destroyer::op_index(&raw mut exports, i),
                            a_3,
                        )
                    };
                }
                extern_kind::TABLE => {
                    {
                        rt::temp!(t_6, unique_ptr_Table_destroyer);
                        *t_6.p() = RefImpl_Table_WasmTableObject::make(
                            store,
                            Cast_WasmTableObject_f679(obj, SourceLocation::CurrentIfDebug()),
                        );
                        let a_5 = t_6.live();
                        unique_ptr_Extern_destroyer::op_assign_Table_destroyer_void_void(
                            vec_unique_ptr_Extern_destroyer::op_index(&raw mut exports, i),
                            a_5,
                        )
                    };
                }
                extern_kind::MEMORY => {
                    {
                        rt::temp!(t_8, unique_ptr_Memory_destroyer);
                        *t_8.p() = RefImpl_Memory_WasmMemoryObject::make(
                            store,
                            Cast_WasmMemoryObject_a17e(obj, SourceLocation::CurrentIfDebug()),
                        );
                        let a_7 = t_8.live();
                        unique_ptr_Extern_destroyer::op_assign_Memory_destroyer_void_void(
                            vec_unique_ptr_Extern_destroyer::op_index(&raw mut exports, i),
                            a_7,
                        )
                    };
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
        *ret = vec_unique_ptr_Extern_destroyer::new_vec_unique_ptr_Extern_destroyer_ref(&raw mut exports);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct borrowed_vec_i8 {
    pub it: Name,
}

impl rt::Destroy for borrowed_vec_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut borrowed_vec_i8) { borrowed_vec_i8::dtor(this) }
}

impl borrowed_vec_i8 {
    #[inline]
    pub unsafe fn new(v: *mut Name) -> Self { Self { it: Name::new_Name_ref(v) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Name::release(&raw mut (*this).it);
        Name::dtor(&raw mut (*this).it);
    }
}

#[inline]
pub unsafe fn adopt_byte_vec(ret: *mut Name, v: *mut wasm_byte_vec_t) {
    Name::adopt(ret, (*v).size, reveal_byte_vec((*v).data));
}

#[inline]
pub unsafe fn borrow_byte_vec(ret: *mut borrowed_vec_i8, v: *const wasm_byte_vec_t) {
    *ret = {
        rt::temp!(t_1, Name);
        Name::adopt(t_1.p(), (*v).size, reveal_byte_vec((*v).data));
        borrowed_vec_i8::new(t_1.live())
    };
}

#[inline]
pub unsafe fn hide_byte_vec_Name_ref(v: *const Name) -> *const wasm_byte_vec_t { v as *const wasm_byte_vec_t }

#[inline]
pub unsafe fn hide_byte_vec(v: *mut i8) -> *mut i8 { v }

#[inline]
pub unsafe fn release_byte_vec(v: *mut Name) -> wasm_byte_vec_t {
    let v2 = wasm_byte_vec_t { size: Name::size(v), data: hide_byte_vec(Name::release(v)) };
    v2
}

#[inline]
pub unsafe fn reveal_byte_vec(v: *mut i8) -> *mut i8 { v }

pub unsafe fn wasm_byte_vec_copy(out: *mut wasm_byte_vec_t, v: *const wasm_byte_vec_t) {
    wasm_byte_vec_new(out, (*v).size, (*v).data);
}

pub unsafe fn wasm_byte_vec_delete(v: *mut wasm_byte_vec_t) {
    {
        rt::temp!(t_1, Name);
        adopt_byte_vec(t_1.p(), v);
        t_1.live()
    };
}

pub unsafe fn wasm_byte_vec_new(out: *mut wasm_byte_vec_t, size: usize, data: *const i8) {
    let mut v2 = rt::room!(Name);
    Name::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    if Name::size(&raw const v2) != 0 {
        rt::memcpy(
            Name::get(&raw mut v2) as *mut rt::c_void,
            data as *const rt::c_void,
            size.wrapping_mul(size_of::<i8>()),
        );
    }
    *out = release_byte_vec(&raw mut v2);
}

pub unsafe fn wasm_byte_vec_new_empty(out: *mut wasm_byte_vec_t) { wasm_byte_vec_new_uninitialized(out, 0); }

pub unsafe fn wasm_byte_vec_new_uninitialized(out: *mut wasm_byte_vec_t, size: usize) {
    {
        rt::temp!(t_1, Name);
        Name::make_uninitialized(t_1.p(), size);
        *out = release_byte_vec(t_1.live());
    }
}

#[inline]
pub unsafe fn adopt_config(x: *mut wasm_config_t) -> unique_ptr_Config_destroyer {
    unique_ptr_Config_destroyer::new_wasm_config_t_0467(&mut rt::scoped(make_own_wasm_config_t(x)).0)
}

#[inline]
pub unsafe fn hide_config(x: *mut Config) -> *mut wasm_config_t { x as *mut wasm_config_t }

#[inline]
pub unsafe fn release_config(x: *mut unique_ptr_Config_destroyer) -> *mut wasm_config_t {
    hide_config(unique_ptr_Config_destroyer::release(x))
}

pub unsafe fn wasm_config_delete(x: *mut wasm_config_t) {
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

#[inline]
pub unsafe fn hide_engine(x: *mut Engine) -> *mut wasm_engine_t { x as *mut wasm_engine_t }

#[inline]
pub unsafe fn release_engine(x: *mut unique_ptr_Engine_destroyer) -> *mut wasm_engine_t {
    hide_engine(unique_ptr_Engine_destroyer::release(x))
}

pub unsafe fn wasm_engine_delete(x: *mut wasm_engine_t) {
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

#[inline]
pub unsafe fn hide_store(x: *mut Store) -> *mut wasm_store_t { x as *mut wasm_store_t }

#[inline]
pub unsafe fn release_store(x: *mut unique_ptr_Store_destroyer) -> *mut wasm_store_t {
    hide_store(unique_ptr_Store_destroyer::release(x))
}

pub unsafe fn wasm_store_delete(x: *mut wasm_store_t) {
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

#[inline]
pub unsafe fn adopt_valtype(x: *mut wasm_valtype_t) -> unique_ptr_ValType_destroyer {
    unique_ptr_ValType_destroyer::new_wasm_valtype_t_2d03(&mut rt::scoped(make_own_wasm_valtype_t(x)).0)
}

#[inline]
pub unsafe fn adopt_valtype_vec(ret: *mut vec_unique_ptr_ValType_destroyer, v: *mut wasm_valtype_vec_t) {
    vec_unique_ptr_ValType_destroyer::adopt(ret, (*v).size, reveal_valtype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_valtype_ValType_ptr_86e9f(x: *const ValType) -> *const wasm_valtype_t { x as *const wasm_valtype_t }

#[inline]
pub unsafe fn hide_valtype_ValType_ptr_a7b71(x: *mut ValType) -> *mut wasm_valtype_t { x as *mut wasm_valtype_t }

#[inline]
pub unsafe fn hide_valtype_vec_vec_unique_ptr_ValType_destroyer_ref(
    v: *const vec_unique_ptr_ValType_destroyer,
) -> *const wasm_valtype_vec_t {
    v as *const wasm_valtype_vec_t
}

#[inline]
pub unsafe fn hide_valtype_vec(v: *mut unique_ptr_ValType_destroyer) -> *mut *mut wasm_valtype_t {
    v as *mut *mut wasm_valtype_t
}

#[inline]
pub unsafe fn release_valtype(x: *mut unique_ptr_ValType_destroyer) -> *mut wasm_valtype_t {
    hide_valtype_ValType_ptr_a7b71(unique_ptr_ValType_destroyer::release(x))
}

#[inline]
pub unsafe fn release_valtype_vec(v: *mut vec_unique_ptr_ValType_destroyer) -> wasm_valtype_vec_t {
    let v2 = wasm_valtype_vec_t {
        size: vec_unique_ptr_ValType_destroyer::size(v),
        data: hide_valtype_vec(vec_unique_ptr_ValType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_valtype_vec(v: *mut *mut wasm_valtype_t) -> *mut unique_ptr_ValType_destroyer {
    v as *mut unique_ptr_ValType_destroyer
}

pub unsafe fn wasm_valtype_copy(t: *const wasm_valtype_t) -> *mut wasm_valtype_t {
    release_valtype(&mut rt::scoped(ValType::copy(t as *const ValType)).0)
}

pub unsafe fn wasm_valtype_delete(x: *mut wasm_valtype_t) {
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
    let mut v2 = rt::room!(vec_unique_ptr_ValType_destroyer);
    vec_unique_ptr_ValType_destroyer::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ValType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_ValType_destroyer);
            *t_2.p() = adopt_valtype(wasm_valtype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            unique_ptr_ValType_destroyer::op_assign(vec_unique_ptr_ValType_destroyer::op_index(&raw mut v2, i), a_1)
        };
        i = i.wrapping_add(1);
    }
    *out = release_valtype_vec(&raw mut v2);
}

pub unsafe fn wasm_valtype_vec_delete(v: *mut wasm_valtype_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
        adopt_valtype_vec(t_1.p(), v);
        t_1.live()
    };
}

pub unsafe fn wasm_valtype_vec_new(out: *mut wasm_valtype_vec_t, size: usize, data: *const *mut wasm_valtype_t) {
    let mut v2 = rt::room!(vec_unique_ptr_ValType_destroyer);
    vec_unique_ptr_ValType_destroyer::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ValType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_ValType_destroyer);
            *t_2.p() = adopt_valtype(*data.add(i));
            let a_1 = t_2.live();
            unique_ptr_ValType_destroyer::op_assign(vec_unique_ptr_ValType_destroyer::op_index(&raw mut v2, i), a_1)
        };
        i = i.wrapping_add(1);
    }
    *out = release_valtype_vec(&raw mut v2);
}

pub unsafe fn wasm_valtype_vec_new_empty(out: *mut wasm_valtype_vec_t) { wasm_valtype_vec_new_uninitialized(out, 0); }

pub unsafe fn wasm_valtype_vec_new_uninitialized(out: *mut wasm_valtype_vec_t, size: usize) {
    {
        rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
        vec_unique_ptr_ValType_destroyer::make_uninitialized(t_1.p(), size);
        *out = release_valtype_vec(t_1.live());
    }
}

pub unsafe fn wasm_valtype_new(k: u8) -> *mut wasm_valtype_t {
    release_valtype(&mut rt::scoped(ValType::make(reveal_valkind(k))).0)
}

pub unsafe fn wasm_valtype_kind(t: *const wasm_valtype_t) -> u8 { hide_valkind(ValType::kind(t as *const ValType)) }

#[inline]
pub unsafe fn adopt_functype(x: *mut wasm_functype_t) -> unique_ptr_FuncType_destroyer {
    unique_ptr_FuncType_destroyer::new_wasm_functype_t_5901(&mut rt::scoped(make_own_wasm_functype_t(x)).0)
}

#[inline]
pub unsafe fn adopt_functype_vec(ret: *mut vec_unique_ptr_FuncType_destroyer, v: *mut wasm_functype_vec_t) {
    vec_unique_ptr_FuncType_destroyer::adopt(ret, (*v).size, reveal_functype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_functype_FuncType_ptr_e9b6d(x: *const FuncType) -> *const wasm_functype_t {
    x as *const wasm_functype_t
}

#[inline]
pub unsafe fn hide_functype_FuncType_ptr_288fd(x: *mut FuncType) -> *mut wasm_functype_t { x as *mut wasm_functype_t }

#[inline]
pub unsafe fn hide_functype_vec(v: *mut unique_ptr_FuncType_destroyer) -> *mut *mut wasm_functype_t {
    v as *mut *mut wasm_functype_t
}

#[inline]
pub unsafe fn release_functype(x: *mut unique_ptr_FuncType_destroyer) -> *mut wasm_functype_t {
    hide_functype_FuncType_ptr_288fd(unique_ptr_FuncType_destroyer::release(x))
}

#[inline]
pub unsafe fn release_functype_vec(v: *mut vec_unique_ptr_FuncType_destroyer) -> wasm_functype_vec_t {
    let v2 = wasm_functype_vec_t {
        size: vec_unique_ptr_FuncType_destroyer::size(v),
        data: hide_functype_vec(vec_unique_ptr_FuncType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_functype_vec(v: *mut *mut wasm_functype_t) -> *mut unique_ptr_FuncType_destroyer {
    v as *mut unique_ptr_FuncType_destroyer
}

pub unsafe fn wasm_functype_copy(t: *const wasm_functype_t) -> *mut wasm_functype_t {
    release_functype(&mut rt::scoped(FuncType::copy(t as *const FuncType)).0)
}

pub unsafe fn wasm_functype_delete(x: *mut wasm_functype_t) {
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
    let mut v2 = rt::room!(vec_unique_ptr_FuncType_destroyer);
    vec_unique_ptr_FuncType_destroyer::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_FuncType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_FuncType_destroyer);
            *t_2.p() = adopt_functype(wasm_functype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            unique_ptr_FuncType_destroyer::op_assign(vec_unique_ptr_FuncType_destroyer::op_index(&raw mut v2, i), a_1)
        };
        i = i.wrapping_add(1);
    }
    *out = release_functype_vec(&raw mut v2);
}

pub unsafe fn wasm_functype_vec_delete(v: *mut wasm_functype_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_FuncType_destroyer);
        adopt_functype_vec(t_1.p(), v);
        t_1.live()
    };
}

pub unsafe fn wasm_functype_vec_new(out: *mut wasm_functype_vec_t, size: usize, data: *const *mut wasm_functype_t) {
    let mut v2 = rt::room!(vec_unique_ptr_FuncType_destroyer);
    vec_unique_ptr_FuncType_destroyer::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_FuncType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_FuncType_destroyer);
            *t_2.p() = adopt_functype(*data.add(i));
            let a_1 = t_2.live();
            unique_ptr_FuncType_destroyer::op_assign(vec_unique_ptr_FuncType_destroyer::op_index(&raw mut v2, i), a_1)
        };
        i = i.wrapping_add(1);
    }
    *out = release_functype_vec(&raw mut v2);
}

pub unsafe fn wasm_functype_vec_new_empty(out: *mut wasm_functype_vec_t) {
    wasm_functype_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_functype_vec_new_uninitialized(out: *mut wasm_functype_vec_t, size: usize) {
    {
        rt::temp!(t_1, vec_unique_ptr_FuncType_destroyer);
        vec_unique_ptr_FuncType_destroyer::make_uninitialized(t_1.p(), size);
        *out = release_functype_vec(t_1.live());
    }
}

pub unsafe fn wasm_functype_new(
    params: *mut wasm_valtype_vec_t,
    results: *mut wasm_valtype_vec_t,
) -> *mut wasm_functype_t {
    rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
    rt::temp!(t_2, vec_unique_ptr_ValType_destroyer);
    rt::temp!(t_3, unique_ptr_FuncType_destroyer);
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

#[inline]
pub unsafe fn adopt_globaltype(x: *mut wasm_globaltype_t) -> unique_ptr_GlobalType_destroyer {
    unique_ptr_GlobalType_destroyer::new_e0d0(&mut rt::scoped(make_own_wasm_globaltype_t(x)).0)
}

#[inline]
pub unsafe fn adopt_globaltype_vec(ret: *mut vec_unique_ptr_GlobalType_destroyer, v: *mut wasm_globaltype_vec_t) {
    vec_unique_ptr_GlobalType_destroyer::adopt(ret, (*v).size, reveal_globaltype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_globaltype_GlobalType_ptr_612a8(x: *const GlobalType) -> *const wasm_globaltype_t {
    x as *const wasm_globaltype_t
}

#[inline]
pub unsafe fn hide_globaltype_GlobalType_ptr_4d796(x: *mut GlobalType) -> *mut wasm_globaltype_t {
    x as *mut wasm_globaltype_t
}

#[inline]
pub unsafe fn hide_globaltype_vec(v: *mut unique_ptr_GlobalType_destroyer) -> *mut *mut wasm_globaltype_t {
    v as *mut *mut wasm_globaltype_t
}

#[inline]
pub unsafe fn release_globaltype(x: *mut unique_ptr_GlobalType_destroyer) -> *mut wasm_globaltype_t {
    hide_globaltype_GlobalType_ptr_4d796(unique_ptr_GlobalType_destroyer::release(x))
}

#[inline]
pub unsafe fn release_globaltype_vec(v: *mut vec_unique_ptr_GlobalType_destroyer) -> wasm_globaltype_vec_t {
    let v2 = wasm_globaltype_vec_t {
        size: vec_unique_ptr_GlobalType_destroyer::size(v),
        data: hide_globaltype_vec(vec_unique_ptr_GlobalType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_globaltype_vec(v: *mut *mut wasm_globaltype_t) -> *mut unique_ptr_GlobalType_destroyer {
    v as *mut unique_ptr_GlobalType_destroyer
}

pub unsafe fn wasm_globaltype_copy(t: *const wasm_globaltype_t) -> *mut wasm_globaltype_t {
    release_globaltype(&mut rt::scoped(GlobalType::copy(t as *const GlobalType)).0)
}

pub unsafe fn wasm_globaltype_delete(x: *mut wasm_globaltype_t) {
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
    let mut v2 = rt::room!(vec_unique_ptr_GlobalType_destroyer);
    vec_unique_ptr_GlobalType_destroyer::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_GlobalType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_GlobalType_destroyer);
            *t_2.p() = adopt_globaltype(wasm_globaltype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            unique_ptr_GlobalType_destroyer::op_assign(
                vec_unique_ptr_GlobalType_destroyer::op_index(&raw mut v2, i),
                a_1,
            )
        };
        i = i.wrapping_add(1);
    }
    *out = release_globaltype_vec(&raw mut v2);
}

pub unsafe fn wasm_globaltype_vec_delete(v: *mut wasm_globaltype_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_GlobalType_destroyer);
        adopt_globaltype_vec(t_1.p(), v);
        t_1.live()
    };
}

pub unsafe fn wasm_globaltype_vec_new(
    out: *mut wasm_globaltype_vec_t,
    size: usize,
    data: *const *mut wasm_globaltype_t,
) {
    let mut v2 = rt::room!(vec_unique_ptr_GlobalType_destroyer);
    vec_unique_ptr_GlobalType_destroyer::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_GlobalType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_GlobalType_destroyer);
            *t_2.p() = adopt_globaltype(*data.add(i));
            let a_1 = t_2.live();
            unique_ptr_GlobalType_destroyer::op_assign(
                vec_unique_ptr_GlobalType_destroyer::op_index(&raw mut v2, i),
                a_1,
            )
        };
        i = i.wrapping_add(1);
    }
    *out = release_globaltype_vec(&raw mut v2);
}

pub unsafe fn wasm_globaltype_vec_new_empty(out: *mut wasm_globaltype_vec_t) {
    wasm_globaltype_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_globaltype_vec_new_uninitialized(out: *mut wasm_globaltype_vec_t, size: usize) {
    {
        rt::temp!(t_1, vec_unique_ptr_GlobalType_destroyer);
        vec_unique_ptr_GlobalType_destroyer::make_uninitialized(t_1.p(), size);
        *out = release_globaltype_vec(t_1.live());
    }
}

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

#[inline]
pub unsafe fn adopt_tabletype(x: *mut wasm_tabletype_t) -> unique_ptr_TableType_destroyer {
    unique_ptr_TableType_destroyer::new_wasm_tabletype_t_6754(&mut rt::scoped(make_own_wasm_tabletype_t(x)).0)
}

#[inline]
pub unsafe fn adopt_tabletype_vec(ret: *mut vec_unique_ptr_TableType_destroyer, v: *mut wasm_tabletype_vec_t) {
    vec_unique_ptr_TableType_destroyer::adopt(ret, (*v).size, reveal_tabletype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_tabletype_TableType_ptr_c74f2(x: *const TableType) -> *const wasm_tabletype_t {
    x as *const wasm_tabletype_t
}

#[inline]
pub unsafe fn hide_tabletype_TableType_ptr_fed23(x: *mut TableType) -> *mut wasm_tabletype_t {
    x as *mut wasm_tabletype_t
}

#[inline]
pub unsafe fn hide_tabletype_vec(v: *mut unique_ptr_TableType_destroyer) -> *mut *mut wasm_tabletype_t {
    v as *mut *mut wasm_tabletype_t
}

#[inline]
pub unsafe fn release_tabletype(x: *mut unique_ptr_TableType_destroyer) -> *mut wasm_tabletype_t {
    hide_tabletype_TableType_ptr_fed23(unique_ptr_TableType_destroyer::release(x))
}

#[inline]
pub unsafe fn release_tabletype_vec(v: *mut vec_unique_ptr_TableType_destroyer) -> wasm_tabletype_vec_t {
    let v2 = wasm_tabletype_vec_t {
        size: vec_unique_ptr_TableType_destroyer::size(v),
        data: hide_tabletype_vec(vec_unique_ptr_TableType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_tabletype_vec(v: *mut *mut wasm_tabletype_t) -> *mut unique_ptr_TableType_destroyer {
    v as *mut unique_ptr_TableType_destroyer
}

pub unsafe fn wasm_tabletype_copy(t: *const wasm_tabletype_t) -> *mut wasm_tabletype_t {
    release_tabletype(&mut rt::scoped(TableType::copy(t as *const TableType)).0)
}

pub unsafe fn wasm_tabletype_delete(x: *mut wasm_tabletype_t) {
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
    let mut v2 = rt::room!(vec_unique_ptr_TableType_destroyer);
    vec_unique_ptr_TableType_destroyer::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_TableType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_TableType_destroyer);
            *t_2.p() = adopt_tabletype(wasm_tabletype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            unique_ptr_TableType_destroyer::op_assign(vec_unique_ptr_TableType_destroyer::op_index(&raw mut v2, i), a_1)
        };
        i = i.wrapping_add(1);
    }
    *out = release_tabletype_vec(&raw mut v2);
}

pub unsafe fn wasm_tabletype_vec_delete(v: *mut wasm_tabletype_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_TableType_destroyer);
        adopt_tabletype_vec(t_1.p(), v);
        t_1.live()
    };
}

pub unsafe fn wasm_tabletype_vec_new(out: *mut wasm_tabletype_vec_t, size: usize, data: *const *mut wasm_tabletype_t) {
    let mut v2 = rt::room!(vec_unique_ptr_TableType_destroyer);
    vec_unique_ptr_TableType_destroyer::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_TableType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_TableType_destroyer);
            *t_2.p() = adopt_tabletype(*data.add(i));
            let a_1 = t_2.live();
            unique_ptr_TableType_destroyer::op_assign(vec_unique_ptr_TableType_destroyer::op_index(&raw mut v2, i), a_1)
        };
        i = i.wrapping_add(1);
    }
    *out = release_tabletype_vec(&raw mut v2);
}

pub unsafe fn wasm_tabletype_vec_new_empty(out: *mut wasm_tabletype_vec_t) {
    wasm_tabletype_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_tabletype_vec_new_uninitialized(out: *mut wasm_tabletype_vec_t, size: usize) {
    {
        rt::temp!(t_1, vec_unique_ptr_TableType_destroyer);
        vec_unique_ptr_TableType_destroyer::make_uninitialized(t_1.p(), size);
        *out = release_tabletype_vec(t_1.live());
    }
}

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

#[inline]
pub unsafe fn adopt_memorytype(x: *mut wasm_memorytype_t) -> unique_ptr_MemoryType_destroyer {
    unique_ptr_MemoryType_destroyer::new_543a(&mut rt::scoped(make_own_wasm_memorytype_t(x)).0)
}

#[inline]
pub unsafe fn adopt_memorytype_vec(ret: *mut vec_unique_ptr_MemoryType_destroyer, v: *mut wasm_memorytype_vec_t) {
    vec_unique_ptr_MemoryType_destroyer::adopt(ret, (*v).size, reveal_memorytype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_memorytype_MemoryType_ptr_f6b4f(x: *const MemoryType) -> *const wasm_memorytype_t {
    x as *const wasm_memorytype_t
}

#[inline]
pub unsafe fn hide_memorytype_MemoryType_ptr_3c8e9(x: *mut MemoryType) -> *mut wasm_memorytype_t {
    x as *mut wasm_memorytype_t
}

#[inline]
pub unsafe fn hide_memorytype_vec(v: *mut unique_ptr_MemoryType_destroyer) -> *mut *mut wasm_memorytype_t {
    v as *mut *mut wasm_memorytype_t
}

#[inline]
pub unsafe fn release_memorytype(x: *mut unique_ptr_MemoryType_destroyer) -> *mut wasm_memorytype_t {
    hide_memorytype_MemoryType_ptr_3c8e9(unique_ptr_MemoryType_destroyer::release(x))
}

#[inline]
pub unsafe fn release_memorytype_vec(v: *mut vec_unique_ptr_MemoryType_destroyer) -> wasm_memorytype_vec_t {
    let v2 = wasm_memorytype_vec_t {
        size: vec_unique_ptr_MemoryType_destroyer::size(v),
        data: hide_memorytype_vec(vec_unique_ptr_MemoryType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_memorytype_vec(v: *mut *mut wasm_memorytype_t) -> *mut unique_ptr_MemoryType_destroyer {
    v as *mut unique_ptr_MemoryType_destroyer
}

pub unsafe fn wasm_memorytype_copy(t: *const wasm_memorytype_t) -> *mut wasm_memorytype_t {
    release_memorytype(&mut rt::scoped(MemoryType::copy(t as *const MemoryType)).0)
}

pub unsafe fn wasm_memorytype_delete(x: *mut wasm_memorytype_t) {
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
    let mut v2 = rt::room!(vec_unique_ptr_MemoryType_destroyer);
    vec_unique_ptr_MemoryType_destroyer::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_MemoryType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_MemoryType_destroyer);
            *t_2.p() = adopt_memorytype(wasm_memorytype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            unique_ptr_MemoryType_destroyer::op_assign(
                vec_unique_ptr_MemoryType_destroyer::op_index(&raw mut v2, i),
                a_1,
            )
        };
        i = i.wrapping_add(1);
    }
    *out = release_memorytype_vec(&raw mut v2);
}

pub unsafe fn wasm_memorytype_vec_delete(v: *mut wasm_memorytype_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_MemoryType_destroyer);
        adopt_memorytype_vec(t_1.p(), v);
        t_1.live()
    };
}

pub unsafe fn wasm_memorytype_vec_new(
    out: *mut wasm_memorytype_vec_t,
    size: usize,
    data: *const *mut wasm_memorytype_t,
) {
    let mut v2 = rt::room!(vec_unique_ptr_MemoryType_destroyer);
    vec_unique_ptr_MemoryType_destroyer::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_MemoryType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_MemoryType_destroyer);
            *t_2.p() = adopt_memorytype(*data.add(i));
            let a_1 = t_2.live();
            unique_ptr_MemoryType_destroyer::op_assign(
                vec_unique_ptr_MemoryType_destroyer::op_index(&raw mut v2, i),
                a_1,
            )
        };
        i = i.wrapping_add(1);
    }
    *out = release_memorytype_vec(&raw mut v2);
}

pub unsafe fn wasm_memorytype_vec_new_empty(out: *mut wasm_memorytype_vec_t) {
    wasm_memorytype_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_memorytype_vec_new_uninitialized(out: *mut wasm_memorytype_vec_t, size: usize) {
    {
        rt::temp!(t_1, vec_unique_ptr_MemoryType_destroyer);
        vec_unique_ptr_MemoryType_destroyer::make_uninitialized(t_1.p(), size);
        *out = release_memorytype_vec(t_1.live());
    }
}

pub unsafe fn wasm_memorytype_new(limits: *const wasm_limits_t) -> *mut wasm_memorytype_t {
    release_memorytype(&mut rt::scoped(MemoryType::make(reveal_limits(*limits))).0)
}

pub unsafe fn wasm_memorytype_limits(mt: *const wasm_memorytype_t) -> *const wasm_limits_t {
    hide_limits(MemoryType::limits(mt as *const MemoryType))
}

#[inline]
pub unsafe fn adopt_externtype(x: *mut wasm_externtype_t) -> unique_ptr_ExternType_destroyer {
    unique_ptr_ExternType_destroyer::new_2393(&mut rt::scoped(make_own_wasm_externtype_t(x)).0)
}

#[inline]
pub unsafe fn adopt_externtype_vec(ret: *mut vec_unique_ptr_ExternType_destroyer, v: *mut wasm_externtype_vec_t) {
    vec_unique_ptr_ExternType_destroyer::adopt(ret, (*v).size, reveal_externtype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_externtype_ExternType_ptr_3055e(x: *const ExternType) -> *const wasm_externtype_t {
    x as *const wasm_externtype_t
}

#[inline]
pub unsafe fn hide_externtype_ExternType_ptr_9675e(x: *mut ExternType) -> *mut wasm_externtype_t {
    x as *mut wasm_externtype_t
}

#[inline]
pub unsafe fn hide_externtype_vec(v: *mut unique_ptr_ExternType_destroyer) -> *mut *mut wasm_externtype_t {
    v as *mut *mut wasm_externtype_t
}

#[inline]
pub unsafe fn release_externtype(x: *mut unique_ptr_ExternType_destroyer) -> *mut wasm_externtype_t {
    hide_externtype_ExternType_ptr_9675e(unique_ptr_ExternType_destroyer::release(x))
}

#[inline]
pub unsafe fn release_externtype_vec(v: *mut vec_unique_ptr_ExternType_destroyer) -> wasm_externtype_vec_t {
    let v2 = wasm_externtype_vec_t {
        size: vec_unique_ptr_ExternType_destroyer::size(v),
        data: hide_externtype_vec(vec_unique_ptr_ExternType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_externtype_wasm_externtype_t_ptr_cb3d9(x: *const wasm_externtype_t) -> *const ExternType {
    x as *const ExternType
}

#[inline]
pub unsafe fn reveal_externtype_wasm_externtype_t_ptr_ce185(x: *mut wasm_externtype_t) -> *mut ExternType {
    x as *mut ExternType
}

#[inline]
pub unsafe fn reveal_externtype_vec(v: *mut *mut wasm_externtype_t) -> *mut unique_ptr_ExternType_destroyer {
    v as *mut unique_ptr_ExternType_destroyer
}

pub unsafe fn wasm_externtype_copy(t: *const wasm_externtype_t) -> *mut wasm_externtype_t {
    release_externtype(&mut rt::scoped(ExternType::copy(t as *const ExternType)).0)
}

pub unsafe fn wasm_externtype_delete(x: *mut wasm_externtype_t) {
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
    let mut v2 = rt::room!(vec_unique_ptr_ExternType_destroyer);
    vec_unique_ptr_ExternType_destroyer::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ExternType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_ExternType_destroyer);
            *t_2.p() = adopt_externtype(wasm_externtype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            unique_ptr_ExternType_destroyer::op_assign(
                vec_unique_ptr_ExternType_destroyer::op_index(&raw mut v2, i),
                a_1,
            )
        };
        i = i.wrapping_add(1);
    }
    *out = release_externtype_vec(&raw mut v2);
}

pub unsafe fn wasm_externtype_vec_delete(v: *mut wasm_externtype_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_ExternType_destroyer);
        adopt_externtype_vec(t_1.p(), v);
        t_1.live()
    };
}

pub unsafe fn wasm_externtype_vec_new(
    out: *mut wasm_externtype_vec_t,
    size: usize,
    data: *const *mut wasm_externtype_t,
) {
    let mut v2 = rt::room!(vec_unique_ptr_ExternType_destroyer);
    vec_unique_ptr_ExternType_destroyer::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ExternType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_ExternType_destroyer);
            *t_2.p() = adopt_externtype(*data.add(i));
            let a_1 = t_2.live();
            unique_ptr_ExternType_destroyer::op_assign(
                vec_unique_ptr_ExternType_destroyer::op_index(&raw mut v2, i),
                a_1,
            )
        };
        i = i.wrapping_add(1);
    }
    *out = release_externtype_vec(&raw mut v2);
}

pub unsafe fn wasm_externtype_vec_new_empty(out: *mut wasm_externtype_vec_t) {
    wasm_externtype_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_externtype_vec_new_uninitialized(out: *mut wasm_externtype_vec_t, size: usize) {
    {
        rt::temp!(t_1, vec_unique_ptr_ExternType_destroyer);
        vec_unique_ptr_ExternType_destroyer::make_uninitialized(t_1.p(), size);
        *out = release_externtype_vec(t_1.live());
    }
}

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

#[inline]
pub unsafe fn adopt_importtype(x: *mut wasm_importtype_t) -> unique_ptr_ImportType_destroyer {
    unique_ptr_ImportType_destroyer::new_61d5(&mut rt::scoped(make_own_wasm_importtype_t(x)).0)
}

#[inline]
pub unsafe fn adopt_importtype_vec(ret: *mut vec_unique_ptr_ImportType_destroyer, v: *mut wasm_importtype_vec_t) {
    vec_unique_ptr_ImportType_destroyer::adopt(ret, (*v).size, reveal_importtype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_importtype(x: *mut ImportType) -> *mut wasm_importtype_t { x as *mut wasm_importtype_t }

#[inline]
pub unsafe fn hide_importtype_vec(v: *mut unique_ptr_ImportType_destroyer) -> *mut *mut wasm_importtype_t {
    v as *mut *mut wasm_importtype_t
}

#[inline]
pub unsafe fn release_importtype(x: *mut unique_ptr_ImportType_destroyer) -> *mut wasm_importtype_t {
    hide_importtype(unique_ptr_ImportType_destroyer::release(x))
}

#[inline]
pub unsafe fn release_importtype_vec(v: *mut vec_unique_ptr_ImportType_destroyer) -> wasm_importtype_vec_t {
    let v2 = wasm_importtype_vec_t {
        size: vec_unique_ptr_ImportType_destroyer::size(v),
        data: hide_importtype_vec(vec_unique_ptr_ImportType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_importtype_vec(v: *mut *mut wasm_importtype_t) -> *mut unique_ptr_ImportType_destroyer {
    v as *mut unique_ptr_ImportType_destroyer
}

pub unsafe fn wasm_importtype_copy(t: *const wasm_importtype_t) -> *mut wasm_importtype_t {
    release_importtype(&mut rt::scoped(ImportType::copy(t as *const ImportType)).0)
}

pub unsafe fn wasm_importtype_delete(x: *mut wasm_importtype_t) {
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
    let mut v2 = rt::room!(vec_unique_ptr_ImportType_destroyer);
    vec_unique_ptr_ImportType_destroyer::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ImportType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_ImportType_destroyer);
            *t_2.p() = adopt_importtype(wasm_importtype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            unique_ptr_ImportType_destroyer::op_assign(
                vec_unique_ptr_ImportType_destroyer::op_index(&raw mut v2, i),
                a_1,
            )
        };
        i = i.wrapping_add(1);
    }
    *out = release_importtype_vec(&raw mut v2);
}

pub unsafe fn wasm_importtype_vec_delete(v: *mut wasm_importtype_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_ImportType_destroyer);
        adopt_importtype_vec(t_1.p(), v);
        t_1.live()
    };
}

pub unsafe fn wasm_importtype_vec_new(
    out: *mut wasm_importtype_vec_t,
    size: usize,
    data: *const *mut wasm_importtype_t,
) {
    let mut v2 = rt::room!(vec_unique_ptr_ImportType_destroyer);
    vec_unique_ptr_ImportType_destroyer::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ImportType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_ImportType_destroyer);
            *t_2.p() = adopt_importtype(*data.add(i));
            let a_1 = t_2.live();
            unique_ptr_ImportType_destroyer::op_assign(
                vec_unique_ptr_ImportType_destroyer::op_index(&raw mut v2, i),
                a_1,
            )
        };
        i = i.wrapping_add(1);
    }
    *out = release_importtype_vec(&raw mut v2);
}

pub unsafe fn wasm_importtype_vec_new_empty(out: *mut wasm_importtype_vec_t) {
    wasm_importtype_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_importtype_vec_new_uninitialized(out: *mut wasm_importtype_vec_t, size: usize) {
    {
        rt::temp!(t_1, vec_unique_ptr_ImportType_destroyer);
        vec_unique_ptr_ImportType_destroyer::make_uninitialized(t_1.p(), size);
        *out = release_importtype_vec(t_1.live());
    }
}

pub unsafe fn wasm_importtype_new(
    module: *mut wasm_byte_vec_t,
    name: *mut wasm_byte_vec_t,
    type_: *mut wasm_externtype_t,
) -> *mut wasm_importtype_t {
    rt::temp!(t_1, Name);
    rt::temp!(t_2, Name);
    rt::temp!(t_3, unique_ptr_ExternType_destroyer);
    rt::temp!(t_4, unique_ptr_ImportType_destroyer);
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

#[inline]
pub unsafe fn adopt_exporttype(x: *mut wasm_exporttype_t) -> unique_ptr_ExportType_destroyer {
    unique_ptr_ExportType_destroyer::new_91b4(&mut rt::scoped(make_own_wasm_exporttype_t(x)).0)
}

#[inline]
pub unsafe fn adopt_exporttype_vec(ret: *mut vec_unique_ptr_ExportType_destroyer, v: *mut wasm_exporttype_vec_t) {
    vec_unique_ptr_ExportType_destroyer::adopt(ret, (*v).size, reveal_exporttype_vec((*v).data));
}

#[inline]
pub unsafe fn hide_exporttype(x: *mut ExportType) -> *mut wasm_exporttype_t { x as *mut wasm_exporttype_t }

#[inline]
pub unsafe fn hide_exporttype_vec(v: *mut unique_ptr_ExportType_destroyer) -> *mut *mut wasm_exporttype_t {
    v as *mut *mut wasm_exporttype_t
}

#[inline]
pub unsafe fn release_exporttype(x: *mut unique_ptr_ExportType_destroyer) -> *mut wasm_exporttype_t {
    hide_exporttype(unique_ptr_ExportType_destroyer::release(x))
}

#[inline]
pub unsafe fn release_exporttype_vec(v: *mut vec_unique_ptr_ExportType_destroyer) -> wasm_exporttype_vec_t {
    let v2 = wasm_exporttype_vec_t {
        size: vec_unique_ptr_ExportType_destroyer::size(v),
        data: hide_exporttype_vec(vec_unique_ptr_ExportType_destroyer::release(v)),
    };
    v2
}

#[inline]
pub unsafe fn reveal_exporttype_vec(v: *mut *mut wasm_exporttype_t) -> *mut unique_ptr_ExportType_destroyer {
    v as *mut unique_ptr_ExportType_destroyer
}

pub unsafe fn wasm_exporttype_copy(t: *const wasm_exporttype_t) -> *mut wasm_exporttype_t {
    release_exporttype(&mut rt::scoped(ExportType::copy(t as *const ExportType)).0)
}

pub unsafe fn wasm_exporttype_delete(x: *mut wasm_exporttype_t) {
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
    let mut v2 = rt::room!(vec_unique_ptr_ExportType_destroyer);
    vec_unique_ptr_ExportType_destroyer::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ExportType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_ExportType_destroyer);
            *t_2.p() = adopt_exporttype(wasm_exporttype_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            unique_ptr_ExportType_destroyer::op_assign(
                vec_unique_ptr_ExportType_destroyer::op_index(&raw mut v2, i),
                a_1,
            )
        };
        i = i.wrapping_add(1);
    }
    *out = release_exporttype_vec(&raw mut v2);
}

pub unsafe fn wasm_exporttype_vec_delete(v: *mut wasm_exporttype_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_ExportType_destroyer);
        adopt_exporttype_vec(t_1.p(), v);
        t_1.live()
    };
}

pub unsafe fn wasm_exporttype_vec_new(
    out: *mut wasm_exporttype_vec_t,
    size: usize,
    data: *const *mut wasm_exporttype_t,
) {
    let mut v2 = rt::room!(vec_unique_ptr_ExportType_destroyer);
    vec_unique_ptr_ExportType_destroyer::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_ExportType_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_ExportType_destroyer);
            *t_2.p() = adopt_exporttype(*data.add(i));
            let a_1 = t_2.live();
            unique_ptr_ExportType_destroyer::op_assign(
                vec_unique_ptr_ExportType_destroyer::op_index(&raw mut v2, i),
                a_1,
            )
        };
        i = i.wrapping_add(1);
    }
    *out = release_exporttype_vec(&raw mut v2);
}

pub unsafe fn wasm_exporttype_vec_new_empty(out: *mut wasm_exporttype_vec_t) {
    wasm_exporttype_vec_new_uninitialized(out, 0);
}

pub unsafe fn wasm_exporttype_vec_new_uninitialized(out: *mut wasm_exporttype_vec_t, size: usize) {
    {
        rt::temp!(t_1, vec_unique_ptr_ExportType_destroyer);
        vec_unique_ptr_ExportType_destroyer::make_uninitialized(t_1.p(), size);
        *out = release_exporttype_vec(t_1.live());
    }
}

pub unsafe fn wasm_exporttype_new(name: *mut wasm_byte_vec_t, type_: *mut wasm_externtype_t) -> *mut wasm_exporttype_t {
    rt::temp!(t_1, Name);
    rt::temp!(t_2, unique_ptr_ExternType_destroyer);
    rt::temp!(t_3, unique_ptr_ExportType_destroyer);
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
pub unsafe fn adopt_ref(x: *mut wasm_ref_t) -> unique_ptr_Ref_destroyer {
    unique_ptr_Ref_destroyer::new_wasm_ref_t_destroyer_void_void(&mut rt::scoped(make_own_wasm_ref_t(x)).0)
}

#[inline]
pub unsafe fn hide_ref_Ref_ptr_8274a(x: *const Ref) -> *const wasm_ref_t { x as *const wasm_ref_t }

#[inline]
pub unsafe fn hide_ref_Ref_ptr_5b53c(x: *mut Ref) -> *mut wasm_ref_t { x as *mut wasm_ref_t }

#[inline]
pub unsafe fn release_ref(x: *mut unique_ptr_Ref_destroyer) -> *mut wasm_ref_t {
    hide_ref_Ref_ptr_5b53c(unique_ptr_Ref_destroyer::release(x))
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
            unique_ptr_Ref_destroyer::release(&mut rt::scoped(Val::release_ref(&raw mut (*this).it)).0);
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
pub unsafe fn adopt_val_vec_wasm_val_vec_t_ptr_96b83(ret: *mut vec_Val, v: *const wasm_val_vec_t) {
    vec_Val::adopt(ret, (*v).size, reveal_val_vec((*v).data));
}

#[inline]
pub unsafe fn adopt_val_vec_wasm_val_vec_t_ptr_1b769(ret: *mut vec_Val, v: *mut wasm_val_vec_t) {
    vec_Val::adopt(ret, (*v).size, reveal_val_vec((*v).data));
}

#[inline]
pub unsafe fn hide_val_vec_vec_Val_ref_3494d(v: *const vec_Val) -> *const wasm_val_vec_t { v as *const wasm_val_vec_t }

#[inline]
pub unsafe fn hide_val_vec_vec_Val_ref_89085(v: *mut vec_Val) -> *mut wasm_val_vec_t { v as *mut wasm_val_vec_t }

#[inline]
pub unsafe fn hide_val_vec(v: *mut Val) -> *mut wasm_val_t { v as *mut wasm_val_t }

#[inline]
pub unsafe fn release_val_vec(v: *mut vec_Val) -> wasm_val_vec_t {
    let v2 = wasm_val_vec_t { size: vec_Val::size(v), data: hide_val_vec(vec_Val::release(v)) };
    v2
}

#[inline]
pub unsafe fn reveal_val_vec(v: *mut wasm_val_t) -> *mut Val { v as *mut Val }

pub unsafe fn wasm_val_vec_delete(v: *mut wasm_val_vec_t) {
    {
        rt::temp!(t_1, vec_Val);
        adopt_val_vec_wasm_val_vec_t_ptr_1b769(t_1.p(), v);
        t_1.live()
    };
}

pub unsafe fn wasm_val_vec_new_empty(out: *mut wasm_val_vec_t) { wasm_val_vec_new_uninitialized(out, 0); }

pub unsafe fn wasm_val_vec_new_uninitialized(out: *mut wasm_val_vec_t, size: usize) {
    {
        rt::temp!(t_1, vec_Val);
        vec_Val::make_uninitialized(t_1.p(), size);
        *out = release_val_vec(t_1.live());
    }
}

pub unsafe fn wasm_val_vec_new(out: *mut wasm_val_vec_t, size: usize, data: *const wasm_val_t) {
    let mut v2 = rt::room!(vec_Val);
    vec_Val::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_Val::size(&raw const v2) {
        {
            rt::temp!(t_1, Val);
            adopt_val(t_1.p(), *data.add(i));
            let a_2 = t_1.live();
            Val::op_assign(vec_Val::op_index(&raw mut v2, i), a_2)
        };
        i = i.wrapping_add(1);
    }
    *out = release_val_vec(&raw mut v2);
}

pub unsafe fn wasm_val_vec_copy(out: *mut wasm_val_vec_t, v: *const wasm_val_vec_t) {
    let mut v2 = rt::room!(vec_Val);
    vec_Val::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_Val::size(&raw const v2) {
        {
            let val = rt::room!(wasm_val_t);
            wasm_val_copy((*v).data.add(i), &raw const val);
            {
                rt::temp!(t_1, Val);
                adopt_val(t_1.p(), val);
                let a_2 = t_1.live();
                Val::op_assign(vec_Val::op_index(&raw mut v2, i), a_2)
            };
        }
        i = i.wrapping_add(1);
    }
    *out = release_val_vec(&raw mut v2);
}

pub unsafe fn wasm_val_delete(v: *mut wasm_val_t) {
    if is_ref(reveal_valkind((*v).kind)) {
        &mut rt::scoped(adopt_ref(*(*v).of.ref_())).0 as *mut unique_ptr_Ref_destroyer;
    }
}

pub unsafe fn wasm_val_copy(out: *mut wasm_val_t, v: *const wasm_val_t) {
    *out = *v;
    if is_ref(reveal_valkind((*v).kind)) {
        {
            rt::temp!(t_1, unique_ptr_Ref_destroyer);
            *(*out).of.ref_() = if !(*(*v).of.ref_()).is_null() {
                *t_1.p() = Ref::copy(*(*v).of.ref_() as *const Ref);
                release_ref(t_1.live())
            } else {
                std::ptr::null_mut::<wasm_ref_t>()
            };
        }
    }
}

#[inline]
pub unsafe fn adopt_frame(x: *mut wasm_frame_t) -> unique_ptr_Frame_destroyer {
    unique_ptr_Frame_destroyer::new_wasm_frame_t_destroyer_void_void(&mut rt::scoped(make_own_wasm_frame_t(x)).0)
}

#[inline]
pub unsafe fn hide_frame(x: *mut Frame) -> *mut wasm_frame_t { x as *mut wasm_frame_t }

#[inline]
pub unsafe fn release_frame(x: *mut unique_ptr_Frame_destroyer) -> *mut wasm_frame_t {
    hide_frame(unique_ptr_Frame_destroyer::release(x))
}

#[inline]
pub unsafe fn reveal_frame(x: *const wasm_frame_t) -> *const Frame { x as *const Frame }

pub unsafe fn wasm_frame_delete(x: *mut wasm_frame_t) {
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
pub unsafe fn hide_frame_vec(v: *mut unique_ptr_Frame_destroyer) -> *mut *mut wasm_frame_t {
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
pub unsafe fn reveal_frame_vec(v: *mut *mut wasm_frame_t) -> *mut unique_ptr_Frame_destroyer {
    v as *mut unique_ptr_Frame_destroyer
}

pub unsafe fn wasm_frame_vec_copy(out: *mut wasm_frame_vec_t, v: *const wasm_frame_vec_t) {
    let mut v2 = rt::room!(vec_unique_ptr_Frame_destroyer);
    vec_unique_ptr_Frame_destroyer::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_Frame_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_Frame_destroyer);
            *t_2.p() = adopt_frame(wasm_frame_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            unique_ptr_Frame_destroyer::op_assign(vec_unique_ptr_Frame_destroyer::op_index(&raw mut v2, i), a_1)
        };
        i = i.wrapping_add(1);
    }
    *out = release_frame_vec(&raw mut v2);
}

pub unsafe fn wasm_frame_vec_delete(v: *mut wasm_frame_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_Frame_destroyer);
        adopt_frame_vec(t_1.p(), v);
        t_1.live()
    };
}

pub unsafe fn wasm_frame_vec_new(out: *mut wasm_frame_vec_t, size: usize, data: *const *mut wasm_frame_t) {
    let mut v2 = rt::room!(vec_unique_ptr_Frame_destroyer);
    vec_unique_ptr_Frame_destroyer::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_Frame_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_Frame_destroyer);
            *t_2.p() = adopt_frame(*data.add(i));
            let a_1 = t_2.live();
            unique_ptr_Frame_destroyer::op_assign(vec_unique_ptr_Frame_destroyer::op_index(&raw mut v2, i), a_1)
        };
        i = i.wrapping_add(1);
    }
    *out = release_frame_vec(&raw mut v2);
}

pub unsafe fn wasm_frame_vec_new_empty(out: *mut wasm_frame_vec_t) { wasm_frame_vec_new_uninitialized(out, 0); }

pub unsafe fn wasm_frame_vec_new_uninitialized(out: *mut wasm_frame_vec_t, size: usize) {
    {
        rt::temp!(t_1, vec_unique_ptr_Frame_destroyer);
        vec_unique_ptr_Frame_destroyer::make_uninitialized(t_1.p(), size);
        *out = release_frame_vec(t_1.live());
    }
}

pub unsafe fn wasm_frame_copy(frame: *const wasm_frame_t) -> *mut wasm_frame_t {
    release_frame(&mut rt::scoped(Frame::copy(frame as *const Frame)).0)
}

pub unsafe fn wasm_frame_func_index(frame: *const wasm_frame_t) -> u32 { Frame::func_index(reveal_frame(frame)) }

pub unsafe fn wasm_frame_func_offset(frame: *const wasm_frame_t) -> usize { Frame::func_offset(reveal_frame(frame)) }

pub unsafe fn wasm_frame_module_offset(frame: *const wasm_frame_t) -> usize {
    Frame::module_offset(reveal_frame(frame))
}

#[inline]
pub unsafe fn adopt_trap(x: *mut wasm_trap_t) -> unique_ptr_Trap_destroyer {
    unique_ptr_Trap_destroyer::new_wasm_trap_t_destroyer_void_void(&mut rt::scoped(make_own_wasm_trap_t(x)).0)
}

#[inline]
pub unsafe fn hide_trap_Trap_ptr_78294(x: *const Trap) -> *const wasm_trap_t { x as *const wasm_trap_t }

#[inline]
pub unsafe fn hide_trap_Trap_ptr_c7da4(x: *mut Trap) -> *mut wasm_trap_t { x as *mut wasm_trap_t }

#[inline]
pub unsafe fn release_trap(x: *mut unique_ptr_Trap_destroyer) -> *mut wasm_trap_t {
    hide_trap_Trap_ptr_c7da4(unique_ptr_Trap_destroyer::release(x))
}

#[inline]
pub unsafe fn reveal_trap_wasm_trap_t_ptr_3dda1(x: *const wasm_trap_t) -> *const Trap { x as *const Trap }

#[inline]
pub unsafe fn reveal_trap_wasm_trap_t_ptr_32eac(x: *mut wasm_trap_t) -> *mut Trap { x as *mut Trap }

pub unsafe fn wasm_ref_as_trap(r: *mut wasm_ref_t) -> *mut wasm_trap_t {
    hide_trap_Trap_ptr_c7da4(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Trap)
}

pub unsafe fn wasm_ref_as_trap_const(r: *const wasm_ref_t) -> *const wasm_trap_t {
    hide_trap_Trap_ptr_78294(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Trap)
}

pub unsafe fn wasm_trap_as_ref(r: *mut wasm_trap_t) -> *mut wasm_ref_t {
    hide_ref_Ref_ptr_5b53c(reveal_trap_wasm_trap_t_ptr_32eac(r) as *mut Ref)
}

pub unsafe fn wasm_trap_as_ref_const(r: *const wasm_trap_t) -> *const wasm_ref_t {
    hide_ref_Ref_ptr_8274a(reveal_trap_wasm_trap_t_ptr_3dda1(r) as *const Ref)
}

pub unsafe fn wasm_trap_copy(t: *const wasm_trap_t) -> *mut wasm_trap_t {
    release_trap(&mut rt::scoped(Trap::copy(t as *const Trap)).0)
}

pub unsafe fn wasm_trap_delete(x: *mut wasm_trap_t) {
    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_trap_get_host_info(r: *const wasm_trap_t) -> *mut rt::c_void { Ref::get_host_info(r as *const Ref) }

pub unsafe fn wasm_trap_same(t1: *const wasm_trap_t, t2: *const wasm_trap_t) -> bool {
    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_trap_set_host_info(r: *mut wasm_trap_t, info: *mut rt::c_void) {
    Ref::set_host_info(r as *mut Ref, info, None);
}

pub unsafe fn wasm_trap_set_host_info_with_finalizer(
    r: *mut wasm_trap_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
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
        rt::temp!(t_1, Name);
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

#[inline]
pub unsafe fn hide_foreign_Foreign_ptr_e36dd(x: *const Foreign) -> *const wasm_foreign_t { x as *const wasm_foreign_t }

#[inline]
pub unsafe fn hide_foreign_Foreign_ptr_d2555(x: *mut Foreign) -> *mut wasm_foreign_t { x as *mut wasm_foreign_t }

#[inline]
pub unsafe fn release_foreign(x: *mut unique_ptr_Foreign_destroyer) -> *mut wasm_foreign_t {
    hide_foreign_Foreign_ptr_d2555(unique_ptr_Foreign_destroyer::release(x))
}

#[inline]
pub unsafe fn reveal_foreign_wasm_foreign_t_ptr_65277(x: *const wasm_foreign_t) -> *const Foreign {
    x as *const Foreign
}

#[inline]
pub unsafe fn reveal_foreign_wasm_foreign_t_ptr_34123(x: *mut wasm_foreign_t) -> *mut Foreign { x as *mut Foreign }

pub unsafe fn wasm_foreign_as_ref(r: *mut wasm_foreign_t) -> *mut wasm_ref_t {
    hide_ref_Ref_ptr_5b53c(reveal_foreign_wasm_foreign_t_ptr_34123(r) as *mut Ref)
}

pub unsafe fn wasm_foreign_as_ref_const(r: *const wasm_foreign_t) -> *const wasm_ref_t {
    hide_ref_Ref_ptr_8274a(reveal_foreign_wasm_foreign_t_ptr_65277(r) as *const Ref)
}

pub unsafe fn wasm_foreign_copy(t: *const wasm_foreign_t) -> *mut wasm_foreign_t {
    release_foreign(&mut rt::scoped(Foreign::copy(t as *const Foreign)).0)
}

pub unsafe fn wasm_foreign_delete(x: *mut wasm_foreign_t) {
    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_foreign_get_host_info(r: *const wasm_foreign_t) -> *mut rt::c_void {
    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_foreign_same(t1: *const wasm_foreign_t, t2: *const wasm_foreign_t) -> bool {
    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_foreign_set_host_info(r: *mut wasm_foreign_t, info: *mut rt::c_void) {
    Ref::set_host_info(r as *mut Ref, info, None);
}

pub unsafe fn wasm_foreign_set_host_info_with_finalizer(
    r: *mut wasm_foreign_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_foreign_t {
    pub _empty: u8,
}

pub unsafe fn wasm_ref_as_foreign(r: *mut wasm_ref_t) -> *mut wasm_foreign_t {
    hide_foreign_Foreign_ptr_d2555(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Foreign)
}

pub unsafe fn wasm_ref_as_foreign_const(r: *const wasm_ref_t) -> *const wasm_foreign_t {
    hide_foreign_Foreign_ptr_e36dd(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Foreign)
}

pub unsafe fn wasm_foreign_new(store: *mut wasm_store_t) -> *mut wasm_foreign_t {
    release_foreign(&mut rt::scoped(Foreign::make(store as *mut Store)).0)
}

#[inline]
pub unsafe fn hide_module_Module_ptr_e3485(x: *const Module) -> *const wasm_module_t { x as *const wasm_module_t }

#[inline]
pub unsafe fn hide_module_Module_ptr_19746(x: *mut Module) -> *mut wasm_module_t { x as *mut wasm_module_t }

#[inline]
pub unsafe fn hide_shared_module(x: *mut Shared_Module) -> *mut wasm_shared_module_t { x as *mut wasm_shared_module_t }

#[inline]
pub unsafe fn release_module(x: *mut unique_ptr_Module_destroyer) -> *mut wasm_module_t {
    hide_module_Module_ptr_19746(unique_ptr_Module_destroyer::release(x))
}

#[inline]
pub unsafe fn release_shared_module(x: *mut unique_ptr_Shared_Module_destroyer) -> *mut wasm_shared_module_t {
    hide_shared_module(unique_ptr_Shared_Module_destroyer::release(x))
}

#[inline]
pub unsafe fn reveal_module_wasm_module_t_ptr_503d0(x: *const wasm_module_t) -> *const Module { x as *const Module }

#[inline]
pub unsafe fn reveal_module_wasm_module_t_ptr_cb2d0(x: *mut wasm_module_t) -> *mut Module { x as *mut Module }

pub unsafe fn wasm_module_as_ref(r: *mut wasm_module_t) -> *mut wasm_ref_t {
    hide_ref_Ref_ptr_5b53c(reveal_module_wasm_module_t_ptr_cb2d0(r) as *mut Ref)
}

pub unsafe fn wasm_module_as_ref_const(r: *const wasm_module_t) -> *const wasm_ref_t {
    hide_ref_Ref_ptr_8274a(reveal_module_wasm_module_t_ptr_503d0(r) as *const Ref)
}

pub unsafe fn wasm_module_copy(t: *const wasm_module_t) -> *mut wasm_module_t {
    release_module(&mut rt::scoped(Module::copy(t as *const Module)).0)
}

pub unsafe fn wasm_module_delete(x: *mut wasm_module_t) {
    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_module_get_host_info(r: *const wasm_module_t) -> *mut rt::c_void {
    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_module_same(t1: *const wasm_module_t, t2: *const wasm_module_t) -> bool {
    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_module_set_host_info(r: *mut wasm_module_t, info: *mut rt::c_void) {
    Ref::set_host_info(r as *mut Ref, info, None);
}

pub unsafe fn wasm_module_set_host_info_with_finalizer(
    r: *mut wasm_module_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_module_t {
    pub _empty: u8,
}

pub unsafe fn wasm_ref_as_module(r: *mut wasm_ref_t) -> *mut wasm_module_t {
    hide_module_Module_ptr_19746(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Module)
}

pub unsafe fn wasm_ref_as_module_const(r: *const wasm_ref_t) -> *const wasm_module_t {
    hide_module_Module_ptr_e3485(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Module)
}

pub unsafe fn wasm_shared_module_delete(x: *mut wasm_shared_module_t) {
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
        rt::temp!(t_1, Name);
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

pub unsafe fn wasm_module_share(module: *const wasm_module_t) -> *mut wasm_shared_module_t {
    release_shared_module(&mut rt::scoped(Module::share(reveal_module_wasm_module_t_ptr_503d0(module))).0)
}

pub unsafe fn wasm_module_obtain(store: *mut wasm_store_t, shared: *const wasm_shared_module_t) -> *mut wasm_module_t {
    release_module(&mut rt::scoped(Module::obtain(store as *mut Store, shared as *const Shared_Module)).0)
}

#[inline]
pub unsafe fn hide_func_Func_ptr_cc795(x: *const Func) -> *const wasm_func_t { x as *const wasm_func_t }

#[inline]
pub unsafe fn hide_func_Func_ptr_1146d(x: *mut Func) -> *mut wasm_func_t { x as *mut wasm_func_t }

#[inline]
pub unsafe fn release_func(x: *mut unique_ptr_Func_destroyer) -> *mut wasm_func_t {
    hide_func_Func_ptr_1146d(unique_ptr_Func_destroyer::release(x))
}

#[inline]
pub unsafe fn reveal_func_wasm_func_t_ptr_d287f(x: *const wasm_func_t) -> *const Func { x as *const Func }

#[inline]
pub unsafe fn reveal_func_wasm_func_t_ptr_efc90(x: *mut wasm_func_t) -> *mut Func { x as *mut Func }

pub unsafe fn wasm_func_as_ref(r: *mut wasm_func_t) -> *mut wasm_ref_t {
    hide_ref_Ref_ptr_5b53c(reveal_func_wasm_func_t_ptr_efc90(r) as *mut Ref)
}

pub unsafe fn wasm_func_as_ref_const(r: *const wasm_func_t) -> *const wasm_ref_t {
    hide_ref_Ref_ptr_8274a(reveal_func_wasm_func_t_ptr_d287f(r) as *const Ref)
}

pub unsafe fn wasm_func_copy(t: *const wasm_func_t) -> *mut wasm_func_t {
    release_func(&mut rt::scoped(Func::copy(t as *const Func)).0)
}

pub unsafe fn wasm_func_delete(x: *mut wasm_func_t) {
    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_func_get_host_info(r: *const wasm_func_t) -> *mut rt::c_void { Ref::get_host_info(r as *const Ref) }

pub unsafe fn wasm_func_same(t1: *const wasm_func_t, t2: *const wasm_func_t) -> bool {
    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_func_set_host_info(r: *mut wasm_func_t, info: *mut rt::c_void) {
    Ref::set_host_info(r as *mut Ref, info, None);
}

pub unsafe fn wasm_func_set_host_info_with_finalizer(
    r: *mut wasm_func_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_func_t {
    pub _empty: u8,
}

pub unsafe fn wasm_ref_as_func(r: *mut wasm_ref_t) -> *mut wasm_func_t {
    hide_func_Func_ptr_1146d(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Func)
}

pub unsafe fn wasm_ref_as_func_const(r: *const wasm_ref_t) -> *const wasm_func_t {
    hide_func_Func_ptr_cc795(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Func)
}

pub unsafe fn wasm_callback(
    env: *mut rt::c_void,
    args: *const vec_Val,
    results: *mut vec_Val,
) -> unique_ptr_Trap_destroyer {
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
    args: *const vec_Val,
    results: *mut vec_Val,
) -> unique_ptr_Trap_destroyer {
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
    let env2: *mut wasm_callback_env_t = rt::new_at(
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
    let mut v8_results = rt::room!(vec_Val);
    adopt_val_vec_wasm_val_vec_t_ptr_1b769(&raw mut v8_results, results);
    let _v8_results = rt::guard(&raw mut v8_results);
    let ret_: *mut wasm_trap_t = {
        rt::temp!(t_1, vec_Val);
        rt::temp!(t_2, unique_ptr_Trap_destroyer);
        adopt_val_vec_wasm_val_vec_t_ptr_96b83(t_1.p(), args);
        *t_2.p() = Func::call(func as *const Func, t_1.live(), &raw mut v8_results);
        release_trap(t_2.live())
    };
    *results = release_val_vec(&raw mut v8_results);
    ret_
}

#[inline]
pub unsafe fn hide_global_Global_ptr_fb2c5(x: *const Global) -> *const wasm_global_t { x as *const wasm_global_t }

#[inline]
pub unsafe fn hide_global_Global_ptr_4f953(x: *mut Global) -> *mut wasm_global_t { x as *mut wasm_global_t }

#[inline]
pub unsafe fn release_global(x: *mut unique_ptr_Global_destroyer) -> *mut wasm_global_t {
    hide_global_Global_ptr_4f953(unique_ptr_Global_destroyer::release(x))
}

#[inline]
pub unsafe fn reveal_global_wasm_global_t_ptr_ca999(x: *const wasm_global_t) -> *const Global { x as *const Global }

#[inline]
pub unsafe fn reveal_global_wasm_global_t_ptr_0dc85(x: *mut wasm_global_t) -> *mut Global { x as *mut Global }

pub unsafe fn wasm_global_as_ref(r: *mut wasm_global_t) -> *mut wasm_ref_t {
    hide_ref_Ref_ptr_5b53c(reveal_global_wasm_global_t_ptr_0dc85(r) as *mut Ref)
}

pub unsafe fn wasm_global_as_ref_const(r: *const wasm_global_t) -> *const wasm_ref_t {
    hide_ref_Ref_ptr_8274a(reveal_global_wasm_global_t_ptr_ca999(r) as *const Ref)
}

pub unsafe fn wasm_global_copy(t: *const wasm_global_t) -> *mut wasm_global_t {
    release_global(&mut rt::scoped(Global::copy(t as *const Global)).0)
}

pub unsafe fn wasm_global_delete(x: *mut wasm_global_t) {
    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_global_get_host_info(r: *const wasm_global_t) -> *mut rt::c_void {
    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_global_same(t1: *const wasm_global_t, t2: *const wasm_global_t) -> bool {
    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_global_set_host_info(r: *mut wasm_global_t, info: *mut rt::c_void) {
    Ref::set_host_info(r as *mut Ref, info, None);
}

pub unsafe fn wasm_global_set_host_info_with_finalizer(
    r: *mut wasm_global_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_global_t {
    pub _empty: u8,
}

pub unsafe fn wasm_ref_as_global(r: *mut wasm_ref_t) -> *mut wasm_global_t {
    hide_global_Global_ptr_4f953(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Global)
}

pub unsafe fn wasm_ref_as_global_const(r: *const wasm_ref_t) -> *const wasm_global_t {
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

#[inline]
pub unsafe fn hide_table_Table_ptr_22003(x: *const Table) -> *const wasm_table_t { x as *const wasm_table_t }

#[inline]
pub unsafe fn hide_table_Table_ptr_7f1e4(x: *mut Table) -> *mut wasm_table_t { x as *mut wasm_table_t }

#[inline]
pub unsafe fn release_table(x: *mut unique_ptr_Table_destroyer) -> *mut wasm_table_t {
    hide_table_Table_ptr_7f1e4(unique_ptr_Table_destroyer::release(x))
}

#[inline]
pub unsafe fn reveal_table_wasm_table_t_ptr_20c4e(x: *const wasm_table_t) -> *const Table { x as *const Table }

#[inline]
pub unsafe fn reveal_table_wasm_table_t_ptr_62ff2(x: *mut wasm_table_t) -> *mut Table { x as *mut Table }

pub unsafe fn wasm_ref_as_table(r: *mut wasm_ref_t) -> *mut wasm_table_t {
    hide_table_Table_ptr_7f1e4(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Table)
}

pub unsafe fn wasm_ref_as_table_const(r: *const wasm_ref_t) -> *const wasm_table_t {
    hide_table_Table_ptr_22003(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Table)
}

pub unsafe fn wasm_table_as_ref(r: *mut wasm_table_t) -> *mut wasm_ref_t {
    hide_ref_Ref_ptr_5b53c(reveal_table_wasm_table_t_ptr_62ff2(r) as *mut Ref)
}

pub unsafe fn wasm_table_as_ref_const(r: *const wasm_table_t) -> *const wasm_ref_t {
    hide_ref_Ref_ptr_8274a(reveal_table_wasm_table_t_ptr_20c4e(r) as *const Ref)
}

pub unsafe fn wasm_table_copy(t: *const wasm_table_t) -> *mut wasm_table_t {
    release_table(&mut rt::scoped(Table::copy(t as *const Table)).0)
}

pub unsafe fn wasm_table_delete(x: *mut wasm_table_t) {
    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_table_get_host_info(r: *const wasm_table_t) -> *mut rt::c_void {
    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_table_same(t1: *const wasm_table_t, t2: *const wasm_table_t) -> bool {
    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_table_set_host_info(r: *mut wasm_table_t, info: *mut rt::c_void) {
    Ref::set_host_info(r as *mut Ref, info, None);
}

pub unsafe fn wasm_table_set_host_info_with_finalizer(
    r: *mut wasm_table_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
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

#[inline]
pub unsafe fn hide_memory_Memory_ptr_a6bba(x: *const Memory) -> *const wasm_memory_t { x as *const wasm_memory_t }

#[inline]
pub unsafe fn hide_memory_Memory_ptr_7885d(x: *mut Memory) -> *mut wasm_memory_t { x as *mut wasm_memory_t }

#[inline]
pub unsafe fn release_memory(x: *mut unique_ptr_Memory_destroyer) -> *mut wasm_memory_t {
    hide_memory_Memory_ptr_7885d(unique_ptr_Memory_destroyer::release(x))
}

#[inline]
pub unsafe fn reveal_memory_wasm_memory_t_ptr_01f64(x: *const wasm_memory_t) -> *const Memory { x as *const Memory }

#[inline]
pub unsafe fn reveal_memory_wasm_memory_t_ptr_261d0(x: *mut wasm_memory_t) -> *mut Memory { x as *mut Memory }

pub unsafe fn wasm_memory_as_ref(r: *mut wasm_memory_t) -> *mut wasm_ref_t {
    hide_ref_Ref_ptr_5b53c(reveal_memory_wasm_memory_t_ptr_261d0(r) as *mut Ref)
}

pub unsafe fn wasm_memory_as_ref_const(r: *const wasm_memory_t) -> *const wasm_ref_t {
    hide_ref_Ref_ptr_8274a(reveal_memory_wasm_memory_t_ptr_01f64(r) as *const Ref)
}

pub unsafe fn wasm_memory_copy(t: *const wasm_memory_t) -> *mut wasm_memory_t {
    release_memory(&mut rt::scoped(Memory::copy(t as *const Memory)).0)
}

pub unsafe fn wasm_memory_delete(x: *mut wasm_memory_t) {
    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_memory_get_host_info(r: *const wasm_memory_t) -> *mut rt::c_void {
    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_memory_same(t1: *const wasm_memory_t, t2: *const wasm_memory_t) -> bool {
    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_memory_set_host_info(r: *mut wasm_memory_t, info: *mut rt::c_void) {
    Ref::set_host_info(r as *mut Ref, info, None);
}

pub unsafe fn wasm_memory_set_host_info_with_finalizer(
    r: *mut wasm_memory_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_memory_t {
    pub _empty: u8,
}

pub unsafe fn wasm_ref_as_memory(r: *mut wasm_ref_t) -> *mut wasm_memory_t {
    hide_memory_Memory_ptr_7885d(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Memory)
}

pub unsafe fn wasm_ref_as_memory_const(r: *const wasm_ref_t) -> *const wasm_memory_t {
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

#[inline]
pub unsafe fn adopt_extern(x: *mut wasm_extern_t) -> unique_ptr_Extern_destroyer {
    unique_ptr_Extern_destroyer::new_wasm_extern_t_1b3a(&mut rt::scoped(make_own_wasm_extern_t(x)).0)
}

#[inline]
pub unsafe fn hide_extern_Extern_ptr_3fe80(x: *const Extern) -> *const wasm_extern_t { x as *const wasm_extern_t }

#[inline]
pub unsafe fn hide_extern_Extern_ptr_27ebb(x: *mut Extern) -> *mut wasm_extern_t { x as *mut wasm_extern_t }

#[inline]
pub unsafe fn release_extern(x: *mut unique_ptr_Extern_destroyer) -> *mut wasm_extern_t {
    hide_extern_Extern_ptr_27ebb(unique_ptr_Extern_destroyer::release(x))
}

#[inline]
pub unsafe fn reveal_extern_wasm_extern_t_ptr_26f70(x: *const wasm_extern_t) -> *const Extern { x as *const Extern }

#[inline]
pub unsafe fn reveal_extern_wasm_extern_t_ptr_c06d4(x: *mut wasm_extern_t) -> *mut Extern { x as *mut Extern }

pub unsafe fn wasm_extern_as_ref(r: *mut wasm_extern_t) -> *mut wasm_ref_t {
    hide_ref_Ref_ptr_5b53c(reveal_extern_wasm_extern_t_ptr_c06d4(r) as *mut Ref)
}

pub unsafe fn wasm_extern_as_ref_const(r: *const wasm_extern_t) -> *const wasm_ref_t {
    hide_ref_Ref_ptr_8274a(reveal_extern_wasm_extern_t_ptr_26f70(r) as *const Ref)
}

pub unsafe fn wasm_extern_copy(t: *const wasm_extern_t) -> *mut wasm_extern_t {
    release_extern(&mut rt::scoped(Extern::copy(t as *const Extern)).0)
}

pub unsafe fn wasm_extern_delete(x: *mut wasm_extern_t) {
    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_extern_get_host_info(r: *const wasm_extern_t) -> *mut rt::c_void {
    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_extern_same(t1: *const wasm_extern_t, t2: *const wasm_extern_t) -> bool {
    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_extern_set_host_info(r: *mut wasm_extern_t, info: *mut rt::c_void) {
    Ref::set_host_info(r as *mut Ref, info, None);
}

pub unsafe fn wasm_extern_set_host_info_with_finalizer(
    r: *mut wasm_extern_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_extern_t {
    pub _empty: u8,
}

pub unsafe fn wasm_ref_as_extern(r: *mut wasm_ref_t) -> *mut wasm_extern_t {
    hide_extern_Extern_ptr_27ebb(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Extern)
}

pub unsafe fn wasm_ref_as_extern_const(r: *const wasm_ref_t) -> *const wasm_extern_t {
    hide_extern_Extern_ptr_3fe80(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Extern)
}

#[inline]
pub unsafe fn adopt_extern_vec(ret: *mut vec_unique_ptr_Extern_destroyer, v: *mut wasm_extern_vec_t) {
    vec_unique_ptr_Extern_destroyer::adopt(ret, (*v).size, reveal_extern_vec((*v).data));
}

#[inline]
pub unsafe fn hide_extern_vec(v: *mut unique_ptr_Extern_destroyer) -> *mut *mut wasm_extern_t {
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
pub unsafe fn reveal_extern_vec(v: *mut *mut wasm_extern_t) -> *mut unique_ptr_Extern_destroyer {
    v as *mut unique_ptr_Extern_destroyer
}

pub unsafe fn wasm_extern_vec_copy(out: *mut wasm_extern_vec_t, v: *const wasm_extern_vec_t) {
    let mut v2 = rt::room!(vec_unique_ptr_Extern_destroyer);
    vec_unique_ptr_Extern_destroyer::make_uninitialized(&raw mut v2, (*v).size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_Extern_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_Extern_destroyer);
            *t_2.p() = adopt_extern(wasm_extern_copy(*(*v).data.add(i)));
            let a_1 = t_2.live();
            unique_ptr_Extern_destroyer::op_assign(vec_unique_ptr_Extern_destroyer::op_index(&raw mut v2, i), a_1)
        };
        i = i.wrapping_add(1);
    }
    *out = release_extern_vec(&raw mut v2);
}

pub unsafe fn wasm_extern_vec_delete(v: *mut wasm_extern_vec_t) {
    {
        rt::temp!(t_1, vec_unique_ptr_Extern_destroyer);
        adopt_extern_vec(t_1.p(), v);
        t_1.live()
    };
}

pub unsafe fn wasm_extern_vec_new(out: *mut wasm_extern_vec_t, size: usize, data: *const *mut wasm_extern_t) {
    let mut v2 = rt::room!(vec_unique_ptr_Extern_destroyer);
    vec_unique_ptr_Extern_destroyer::make_uninitialized(&raw mut v2, size);
    let _v2 = rt::guard(&raw mut v2);
    let mut i: usize = 0;
    while i < vec_unique_ptr_Extern_destroyer::size(&raw const v2) {
        {
            rt::temp!(t_2, unique_ptr_Extern_destroyer);
            *t_2.p() = adopt_extern(*data.add(i));
            let a_1 = t_2.live();
            unique_ptr_Extern_destroyer::op_assign(vec_unique_ptr_Extern_destroyer::op_index(&raw mut v2, i), a_1)
        };
        i = i.wrapping_add(1);
    }
    *out = release_extern_vec(&raw mut v2);
}

pub unsafe fn wasm_extern_vec_new_empty(out: *mut wasm_extern_vec_t) { wasm_extern_vec_new_uninitialized(out, 0); }

pub unsafe fn wasm_extern_vec_new_uninitialized(out: *mut wasm_extern_vec_t, size: usize) {
    {
        rt::temp!(t_1, vec_unique_ptr_Extern_destroyer);
        vec_unique_ptr_Extern_destroyer::make_uninitialized(t_1.p(), size);
        *out = release_extern_vec(t_1.live());
    }
}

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

#[inline]
pub unsafe fn hide_instance_Instance_ptr_f62de(x: *const Instance) -> *const wasm_instance_t {
    x as *const wasm_instance_t
}

#[inline]
pub unsafe fn hide_instance_Instance_ptr_97bd9(x: *mut Instance) -> *mut wasm_instance_t { x as *mut wasm_instance_t }

#[inline]
pub unsafe fn release_instance(x: *mut unique_ptr_Instance_destroyer) -> *mut wasm_instance_t {
    hide_instance_Instance_ptr_97bd9(unique_ptr_Instance_destroyer::release(x))
}

#[inline]
pub unsafe fn reveal_instance_wasm_instance_t_ptr_af779(x: *const wasm_instance_t) -> *const Instance {
    x as *const Instance
}

#[inline]
pub unsafe fn reveal_instance_wasm_instance_t_ptr_4ef52(x: *mut wasm_instance_t) -> *mut Instance { x as *mut Instance }

pub unsafe fn wasm_instance_as_ref(r: *mut wasm_instance_t) -> *mut wasm_ref_t {
    hide_ref_Ref_ptr_5b53c(reveal_instance_wasm_instance_t_ptr_4ef52(r) as *mut Ref)
}

pub unsafe fn wasm_instance_as_ref_const(r: *const wasm_instance_t) -> *const wasm_ref_t {
    hide_ref_Ref_ptr_8274a(reveal_instance_wasm_instance_t_ptr_af779(r) as *const Ref)
}

pub unsafe fn wasm_instance_copy(t: *const wasm_instance_t) -> *mut wasm_instance_t {
    release_instance(&mut rt::scoped(Instance::copy(t as *const Instance)).0)
}

pub unsafe fn wasm_instance_delete(x: *mut wasm_instance_t) {
    if !x.is_null() {
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn wasm_instance_get_host_info(r: *const wasm_instance_t) -> *mut rt::c_void {
    Ref::get_host_info(r as *const Ref)
}

pub unsafe fn wasm_instance_same(t1: *const wasm_instance_t, t2: *const wasm_instance_t) -> bool {
    Ref::same(t1 as *const Ref, t2 as *const Ref)
}

pub unsafe fn wasm_instance_set_host_info(r: *mut wasm_instance_t, info: *mut rt::c_void) {
    Ref::set_host_info(r as *mut Ref, info, None);
}

pub unsafe fn wasm_instance_set_host_info_with_finalizer(
    r: *mut wasm_instance_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe fn(*mut rt::c_void)>,
) {
    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_instance_t {
    pub _empty: u8,
}

pub unsafe fn wasm_ref_as_instance(r: *mut wasm_ref_t) -> *mut wasm_instance_t {
    hide_instance_Instance_ptr_97bd9(reveal_ref_wasm_ref_t_ptr_c213f(r) as *mut Instance)
}

pub unsafe fn wasm_ref_as_instance_const(r: *const wasm_ref_t) -> *const wasm_instance_t {
    hide_instance_Instance_ptr_f62de(reveal_ref_wasm_ref_t_ptr_9da14(r) as *const Instance)
}

pub unsafe fn wasm_instance_new(
    store: *mut wasm_store_t,
    module: *const wasm_module_t,
    imports: *const wasm_extern_vec_t,
    trap: *mut *mut wasm_trap_t,
) -> *mut wasm_instance_t {
    let mut error = unique_ptr_Trap_destroyer::new_destroyer_0();
    let _error = rt::guard(&raw mut error);
    let mut size: usize = 0;
    if !(*imports).data.is_null() && (*imports).size > 0 {
        size = (*imports).size;
    }
    let mut v8_imports = rt::room!(vec_Extern_ptr);
    vec_Extern_ptr::make_uninitialized(&raw mut v8_imports, size);
    let _v8_imports = rt::guard(&raw mut v8_imports);
    let mut i: usize = 0;
    while i < vec_Extern_ptr::size(&raw const v8_imports) {
        *vec_Extern_ptr::op_index(&raw mut v8_imports, i) =
            reveal_extern_wasm_extern_t_ptr_c06d4(*(*imports).data.add(i));
        i = i.wrapping_add(1);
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
        *trap = hide_trap_Trap_ptr_c7da4(unique_ptr_Trap_destroyer::release(&raw mut error));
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
    pub context_: Eternal_Context,
    pub host_info_map_: Handle_JSWeakMap,
}

impl StoreImpl {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut crate::include::v8_isolate::Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ as *mut Isolate }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Local_Context {
        Eternal_Context::Get(&raw const (*this).context_, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Isolate_CreateParams::ctor(&raw mut (*this).create_params_);
        (*this).isolate_ = std::ptr::null_mut::<crate::include::v8_isolate::Isolate>();
        (*this).context_ = Eternal_Context::new();
        (*this).host_info_map_ = Handle_JSWeakMap::new();
    }
}
