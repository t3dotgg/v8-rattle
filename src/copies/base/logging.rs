// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::include::cppgc::heap::Heap_MarkingType;
use crate::include::libplatform::libplatform::IdleTaskSupport;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, op_ge_strong_ordering};
use crate::lib::__hash_table::{
    __Cr_op_ne_T_T_abc4b, __hash_const_iterator, __hash_iterator, __hash_node_5af7, __hash_node_ab28,
};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{unique_ptr_AsyncCompileJob, unique_ptr_ProtocolPromiseHandler};
use crate::lib::__tree::{
    __tree_iterator_5588, __tree_iterator_a7fc, __tree_iterator_a99e, __tree_node_05fb, __tree_node_8e5b,
    __tree_node_a66a,
};
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, __hash_map_iterator};
use crate::opaque::{JSDispatchHandleAliasTag, SharedFlagTag};
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpEQImpl_i32_usize, CmpLEImpl_i32_usize, base_CmpEQImpl_i32_T_443_64a3b};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_53011, base_op_eq_T_T_b5b25};
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::{UniqueArray, op_eq};
use crate::src::builtins::builtins_console::Enum;
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister, YMMRegister};
use crate::src::common::code_memory_access::ThreadIsolation_JitAllocation;
use crate::src::compiler::backend::register_allocator::LifetimePosition;
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, op_eq_MaybeRegisterRepresentation};
use crate::src::compiler::turboshaft::utils::{op_eq_Inlineability_3d39, turboshaft_any_of_2aecf};
use crate::src::compiler::use_info::{Truncation, TypeCheckKind};
use crate::src::copies::lib::tuple::__tuple_impl_960a;
use crate::src::deoptimizer::translated_state::TranslatedFrame_iterator;
use crate::src::handles::handles::Handle;
use crate::src::heap::memory_chunk::MemoryChunk_Flag;
use crate::src::inspector::injected_script::EvaluateCallback;
use crate::src::maglev::maglev_regalloc_node_info::InputLocation;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::src::objects::contexts::Context_Field;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfo_Inlineability};
use crate::src::objects::slots::FullMaybeObjectSlot;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_JSPrototype, Tagged_MaybeObject, Tagged_Object, Tagged_ReadOnly_Map,
    Tagged_ReadOnly_TheHole, Tagged_Smi, Weak, internal_Tagged_91371, internal_Tagged_c3d49,
};
use crate::src::regexp::regexp_nodes::Node;
use crate::src::sandbox::code_entrypoint_tag::CodeEntrypointTag;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::module_compiler::AsyncCompileJob;
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::value_type::{CanonicalValueType, IndependentValueType, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmModule;

#[inline(always)]
pub unsafe fn CmpEQImpl_i8_i8(lhs: i8, rhs: i8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_5a6c(
    lhs: __map_iterator<__tree_iterator_5588>,
    rhs: __map_iterator<__tree_iterator_5588>,
) -> bool {
    __Cr_op_eq_T_T_414b9::<*mut *const rt::c_void, *mut u8, __tree_node_a66a>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_3d85(lhs: __wrap_iter<*const usize>, rhs: __wrap_iter<*const usize>) -> bool {
    __Cr_op_eq_T_T_1f82b::<usize>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_d0a9(lhs: AddressRegion, rhs: AddressRegion) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_395b(lhs: Flags<MemoryChunk_Flag, usize>, rhs: Flags<MemoryChunk_Flag, usize>) -> bool {
    lhs.op_eq_Flags_Flag_usize_ref(rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_1908(
    lhs: StrongAlias<JSDispatchHandleAliasTag, u32>,
    rhs: StrongAlias<JSDispatchHandleAliasTag, u32>,
) -> bool {
    base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_SharedFlag_ref_SharedFlag_ref(
    lhs: StrongAlias<SharedFlagTag, bool>,
    rhs: StrongAlias<SharedFlagTag, bool>,
) -> bool {
    base_op_eq_T_T_b5b25::<SharedFlagTag>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ThreadId_ref_ThreadId_ref(lhs: ThreadId, rhs: ThreadId) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_1f9a(lhs: *const UniqueArray<u32, *mut u32>, rhs: *const UniqueArray<u32, *mut u32>) -> bool {
    op_eq::<u32>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_5604(lhs: FullMaybeObjectSlot, rhs: FullMaybeObjectSlot) -> bool { lhs.base.op_eq(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_0611(lhs: InternalIndex, rhs: InternalIndex) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_MachineType_ref_MachineType_ref(lhs: MachineType, rhs: MachineType) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_deaa(lhs: Tagged_HeapObject, rhs: internal_Tagged_c3d49<Script, Tagged_HeapObject>) -> bool {
    lhs.base.op_eq::<1>(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_8300(lhs: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>, rhs: Tagged_Object) -> bool {
    lhs.base.base.op_eq::<1>(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_e869(lhs: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>, rhs: Tagged_JSPrototype) -> bool {
    lhs.base.base.op_eq::<1>(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Map_ref_d225(
    lhs: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    rhs: Tagged_ReadOnly_Map,
) -> bool {
    lhs.base.base.op_eq::<1>(rhs.base.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_478f(lhs: Tagged_Object, rhs: internal_Tagged_c3d49<FieldType, Tagged_Object>) -> bool {
    lhs.base.op_eq::<1>(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Object_ref_Tagged_Map_ref(
    lhs: Tagged_Object,
    rhs: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) -> bool {
    lhs.base.op_eq::<1>(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_5af9(lhs: Tagged_Object, rhs: Tagged_Object) -> bool { lhs.base.op_eq::<1>(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_ee2b(
    lhs: Tagged_Object,
    rhs: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
) -> bool {
    lhs.base.op_eq::<1>(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(lhs: Tagged_Object, rhs: Tagged_Smi) -> bool {
    lhs.base.op_eq::<1>(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_6c20(lhs: Tagged_ReadOnly_TheHole, rhs: Tagged_Object) -> bool {
    lhs.base.base.base.op_eq::<1>(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_6299(lhs: Tagged_MaybeObject, rhs: Tagged_MaybeObject) -> bool { lhs.base.op_eq::<0>(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_62a1(lhs: internal_Tagged_91371<Weak<SharedFunctionInfo>>, rhs: Tagged_MaybeObject) -> bool {
    lhs.base.base.op_eq::<0>(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_iterator_ref_iterator_ref(
    lhs: TranslatedFrame_iterator,
    rhs: TranslatedFrame_iterator,
) -> bool {
    lhs.op_eq(rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_XMMRegister_ref_XMMRegister_ref(lhs: XMMRegister, rhs: XMMRegister) -> bool {
    lhs.base.op_eq(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_YMMRegister_ref_YMMRegister_ref(lhs: YMMRegister, rhs: YMMRegister) -> bool {
    lhs.base.base.op_eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Truncation_ref_Truncation_ref(lhs: Truncation, rhs: Truncation) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_7eb8(lhs: RegisterRepresentation, rhs: RegisterRepresentation) -> bool {
    op_eq_MaybeRegisterRepresentation(lhs.base, rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_db87(lhs: CanonicalValueType, rhs: CanonicalValueType) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_46fe(lhs: ModuleTypeIndex, rhs: ModuleTypeIndex) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_ValueType_ref_fe50(lhs: ValueType, rhs: IndependentValueType) -> bool { rhs.op_eq(lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_bedd(lhs: *const WasmModule, rhs: *const WasmModule) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_void_ptr_ptr_void_ptr_ptr(lhs: *mut *const rt::c_void, rhs: *mut *const rt::c_void) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_const_void_ptr_void_ptr(lhs: *const rt::c_void, rhs: *mut rt::c_void) -> bool {
    lhs == rhs as *const rt::c_void
}

#[inline(always)]
pub unsafe fn CmpEQImpl_MarkingType_MarkingType(lhs: Heap_MarkingType, rhs: Heap_MarkingType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_f64(lhs: i32, rhs: f64) -> bool { lhs as f64 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_isize(lhs: i32, rhs: isize) -> bool { lhs as isize == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_isize_i32(lhs: isize, rhs: i32) -> bool { lhs == rhs as isize }

#[inline(always)]
pub unsafe fn CmpEQImpl_isize_isize(lhs: isize, rhs: isize) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_u32(lhs: usize, rhs: u32) -> bool { lhs == rhs as usize }

#[inline(always)]
pub unsafe fn CmpEQImpl_u16_usize(lhs: u16, rhs: usize) -> bool { lhs as usize == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_6a02(lhs: CodeEntrypointTag, rhs: CodeEntrypointTag) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_CodeKind_CodeKind(lhs: CodeKind, rhs: CodeKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Scope_ptr_DeclarationScope_ptr(lhs: *mut Scope, rhs: *mut DeclarationScope) -> bool {
    lhs == rhs as *mut Scope
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Inlineability_d30f(
    lhs: SharedFunctionInfo_Inlineability,
    rhs: turboshaft_any_of_2aecf<SharedFunctionInfo_Inlineability, __tuple_impl_960a>,
) -> bool {
    op_eq_Inlineability_3d39(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_5d94(lhs: TrustedPointerTag, rhs: TrustedPointerTag) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_f9cc(lhs: *mut InputLocation, rhs: *const InputLocation) -> bool {
    lhs as *const InputLocation == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_IdleTaskSupport_IdleTaskSupport(lhs: IdleTaskSupport, rhs: IdleTaskSupport) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_void_ptr_u8_ptr(lhs: *mut rt::c_void, rhs: *mut u8) -> bool { lhs == rhs as *mut rt::c_void }

#[inline(always)]
pub unsafe fn CmpNEImpl_dd16(
    lhs: __hash_const_iterator<*mut __hash_node_ab28>,
    rhs: __hash_const_iterator<*mut __hash_node_ab28>,
) -> bool {
    __Cr_op_ne_T_T_abc4b::<
        shared_ptr<EvaluateCallback, *mut EvaluateCallback>,
        shared_ptr<EvaluateCallback, *mut EvaluateCallback>,
    >(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_164c(
    lhs: __hash_map_iterator<__hash_iterator<*mut __hash_node_5af7>>,
    rhs: __hash_map_iterator<__hash_iterator<*mut __hash_node_5af7>>,
) -> bool {
    !__Cr_op_eq_T_T_95895::<*mut AsyncCompileJob, unique_ptr_AsyncCompileJob>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_8afe(
    lhs: __map_iterator<__tree_iterator_a7fc>,
    rhs: __map_iterator<__tree_iterator_a7fc>,
) -> bool {
    __Cr_op_ne_T_T_c0603::<isize, unique_ptr_ProtocolPromiseHandler, __tree_node_05fb>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_9327(
    lhs: __map_iterator<__tree_iterator_a99e>,
    rhs: __map_iterator<__tree_iterator_a99e>,
) -> bool {
    __Cr_op_ne_T_T_c0603::<usize, ThreadIsolation_JitAllocation, __tree_node_8e5b>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_da35(lhs: __wrap_iter<*const usize>, rhs: __wrap_iter<*const usize>) -> bool {
    !__Cr_op_eq_T_T_1f82b::<usize>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_Register_ref_Register_ref(lhs: Register, rhs: Register) -> bool { lhs.base.op_ne(rhs.base) }

#[inline(always)]
pub unsafe fn CmpNEImpl_3cd4(
    lhs: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    rhs: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
) -> bool {
    lhs.base.base.op_ne::<1>(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_i32_i32(lhs: i32, rhs: i32) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_i32_isize(lhs: i32, rhs: isize) -> bool { lhs as isize != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_mutrtcvoid_Node_ptr(lhs: *mut rt::c_void, rhs: *mut Node) -> bool { !rhs.is_null() }

#[inline(always)]
pub unsafe fn CmpNEImpl_fn_fn(
    lhs: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
    rhs: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
) -> bool {
    rt::fn_address(lhs) != rt::fn_address(rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_u16_u16(lhs: u16, rhs: u16) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_Node_ptr_Node_ptr(
    lhs: *mut crate::src::compiler::node::Node,
    rhs: *mut crate::src::compiler::node::Node,
) -> bool {
    lhs != rhs
}

#[inline(always)]
pub unsafe fn CmpNEImpl_TypeCheckKind_TypeCheckKind(lhs: TypeCheckKind, rhs: TypeCheckKind) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_StackMemory_ptr_mutrtcvoid(lhs: *mut StackMemory, rhs: *mut rt::c_void) -> bool {
    !lhs.is_null()
}

#[inline(always)]
pub unsafe fn CmpLEImpl_90f3(lhs: CompressedMaybeObjectSlot, rhs: CompressedMaybeObjectSlot) -> bool {
    lhs.base.op_le(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpLEImpl_f64_f64(lhs: f64, rhs: f64) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_f32_f32(lhs: f32, rhs: f32) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_isize_isize(lhs: isize, rhs: isize) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_u32_u32(lhs: u32, rhs: u32) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_u32_usize(lhs: u32, rhs: usize) -> bool { lhs as usize <= rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_usize_u32(lhs: usize, rhs: u32) -> bool { lhs <= rhs as usize }

#[inline(always)]
pub unsafe fn CmpLTImpl_8a3e(lhs: LifetimePosition, rhs: LifetimePosition) -> bool { lhs.op_lt(rhs) }

#[inline(always)]
pub unsafe fn CmpLTImpl_const_void_ptr_const_u8_ptr(lhs: *const rt::c_void, rhs: *const u8) -> bool {
    lhs < rhs as *const rt::c_void
}

#[inline(always)]
pub unsafe fn CmpLTImpl_i32_i16(lhs: i32, rhs: i16) -> bool { lhs < rhs as i32 }

#[inline(always)]
pub unsafe fn CmpLTImpl_isize_isize(lhs: isize, rhs: isize) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_u32_u32(lhs: u32, rhs: u32) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_u32_usize(lhs: u32, rhs: usize) -> bool { (lhs as usize) < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_usize_u32(lhs: usize, rhs: u32) -> bool { lhs < rhs as usize }

#[inline(always)]
pub unsafe fn CmpLTImpl_usize_u16(lhs: usize, rhs: u16) -> bool { lhs < rhs as usize }

#[inline(always)]
pub unsafe fn CmpLTImpl_BailoutReason_BailoutReason(lhs: BailoutReason, rhs: BailoutReason) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_09e0(lhs: *mut Handle<Object>, rhs: *mut Handle<Object>) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_TimeDelta_ref_TimeDelta_ref(lhs: TimeDelta, rhs: TimeDelta) -> bool {
    op_ge_strong_ordering(lhs.op_cmp(rhs), _CmpUnspecifiedParam { _empty: 0 })
}

#[inline(always)]
pub unsafe fn CmpGEImpl_const_void_ptr_const_void_ptr(lhs: *const rt::c_void, rhs: *const rt::c_void) -> bool {
    lhs >= rhs
}

#[inline(always)]
pub unsafe fn CmpGEImpl_i32_i32(lhs: i32, rhs: i32) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_isize_isize(lhs: isize, rhs: isize) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_u32_usize(lhs: u32, rhs: usize) -> bool { lhs as usize >= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_usize_u8(lhs: usize, rhs: u8) -> bool { lhs >= rhs as usize }

#[inline(always)]
pub unsafe fn CmpGEImpl_InstanceType_InstanceType(lhs: InstanceType, rhs: InstanceType) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_4f2d(lhs: LifetimePosition, rhs: LifetimePosition) -> bool { lhs.op_gt(rhs) }

#[inline(always)]
pub unsafe fn CmpGTImpl_i32_isize(lhs: i32, rhs: isize) -> bool { lhs as isize > rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_u32_u32(lhs: u32, rhs: u32) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_usize_u32(lhs: usize, rhs: u32) -> bool { lhs > rhs as usize }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_Enum(lhs: i32, rhs: Enum) -> bool { lhs >= 0 && lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_i32_u32(lhs: i32, rhs: u32) -> bool { lhs < 0 || (lhs as u32) < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_i32_usize(lhs: i32, rhs: usize) -> bool { lhs < 0 || (lhs as u32 as usize) < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_i32_Field(lhs: i32, rhs: Context_Field) -> bool { lhs < 0 || (lhs as u32) < rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_i32_u8(lhs: i32, rhs: u8) -> bool { lhs <= 0 || lhs as u32 <= rhs as u32 }

#[inline(always)]
pub unsafe fn CmpLEImpl_i32_u32(lhs: i32, rhs: u32) -> bool { lhs <= 0 || lhs as u32 <= rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_i32_u16(lhs: i32, rhs: u16) -> bool { lhs <= 0 || lhs as u32 <= rhs as u32 }

#[inline(always)]
pub unsafe fn CmpNEImpl_i32_u32(lhs: i32, rhs: u32) -> bool { !base_CmpEQImpl_i32_T_443_64a3b(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGTImpl_i32_u8(lhs: i32, rhs: u8) -> bool { !CmpLEImpl_i32_u8(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGTImpl_i32_u32(lhs: i32, rhs: u32) -> bool { !CmpLEImpl_i32_u32(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGTImpl_i32_usize(lhs: i32, rhs: usize) -> bool { !CmpLEImpl_i32_usize(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGTImpl_i32_u16(lhs: i32, rhs: u16) -> bool { !CmpLEImpl_i32_u16(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGEImpl_i32_u32(lhs: i32, rhs: u32) -> bool { !CmpLTImpl_i32_u32(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGEImpl_i32_usize(lhs: i32, rhs: usize) -> bool { !CmpLTImpl_i32_usize(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGEImpl_i32_Field(lhs: i32, rhs: Context_Field) -> bool { !CmpLTImpl_i32_Field(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_i32(lhs: usize, rhs: i32) -> bool { CmpEQImpl_i32_usize(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_Enum_i32(lhs: Enum, rhs: i32) -> bool { CmpEQImpl_i32_Enum(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpNEImpl_u32_i32(lhs: u32, rhs: i32) -> bool { CmpNEImpl_i32_u32(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLTImpl_u8_i32(lhs: u8, rhs: i32) -> bool { CmpGTImpl_i32_u8(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLTImpl_u32_i32(lhs: u32, rhs: i32) -> bool { CmpGTImpl_i32_u32(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLTImpl_usize_i32(lhs: usize, rhs: i32) -> bool { CmpGTImpl_i32_usize(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLTImpl_u16_i32(lhs: u16, rhs: i32) -> bool { CmpGTImpl_i32_u16(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLEImpl_u32_i32(lhs: u32, rhs: i32) -> bool { CmpGEImpl_i32_u32(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLEImpl_usize_i32(lhs: usize, rhs: i32) -> bool { CmpGEImpl_i32_usize(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpGTImpl_u32_i32(lhs: u32, rhs: i32) -> bool { CmpLTImpl_i32_u32(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpGTImpl_usize_i32(lhs: usize, rhs: i32) -> bool { CmpLTImpl_i32_usize(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpGEImpl_u32_i32(lhs: u32, rhs: i32) -> bool { CmpLEImpl_i32_u32(rhs, lhs) }
