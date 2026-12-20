// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/translated-state.cc, src/deoptimizer/translated-state.h

use crate::instance_types;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::{TagRange, kHeapObjectTag, kNullAddress};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::{vector_DeoptimizationLiteral, vector_ObjectPosition};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::ios::{dec, hex};
use crate::lib::stack::stack_i32;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::opaque::{
    HeapObjectSizeTag, InvalidateExternalPointerSlotsTag, InvalidateRecordedSlotsTag, JSDispatchHandleAliasTag,
};
use crate::src::base::atomicops::Relaxed_Store_i32;
use crate::src::base::bit_field::{BitField_i32_0_10, base_kShift_185f4};
use crate::src::base::logging::{
    CmpLTImpl_usize_usize, FatalNoSecurityImpact, V8_Fatal, base_CmpEQImpl_T_T_424_3247d, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_a50cb, base_CmpEQImpl_T_T_424_cba87,
    base_CmpEQImpl_T_T_424_f7a63, base_CmpEQImpl_T_T_424_ff5e1, base_CmpEQImpl_T_i32_455_c5fa3,
    base_CmpNEImpl_T_T_425_e82cf, kUnimplementedCodeMessage,
};
use crate::src::base::memory::{Memory, ReadUnalignedValue_Simd128};
use crate::src::base::numerics::safe_conversions::{
    checked_cast_u32_CheckOnFailure_i32, checked_cast_u32_CheckOnFailure_usize,
};
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_c63ae, base_kInlineSize_ff5f3};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::register_base::{RegisterBase, op_shl_XMMRegister_const_i8_ptr};
use crate::src::codegen::safepoint_table_base::SafepointEntryBase;
use crate::src::codegen::x64::register_x64::{RegisterName_XMMRegister, XMMRegister};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AllocationHint, CreateArgumentsType, allocation_type, create_arguments_type, kReleaseStore, kSystemPointerSize,
    kTaggedAligned, kTaggedSize, op_shl_CreateArgumentsType, speculation_mode,
};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::logging::{
    CmpEQImpl_8300, CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref, CmpGEImpl_i32_i32, CmpGTImpl_u32_i32,
    CmpLTImpl_i32_usize,
};
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason, lazy_deoptimize_reason};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::frame_description::RegisterValues;
use crate::src::deoptimizer::materialized_object_store::MaterializedObjectStore;
use crate::src::deoptimizer::translation_opcode::{
    TranslationOpcode, TranslationOpcodeIsBegin, TranslationOpcodeOperandCount, translation_opcode,
};
use crate::src::diagnostics::disasm::NameConverter;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::frames::{JavaScriptFrame, OptimizedJSFrame, StackFrame};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::numbers::conversions::DoubleToSmiInteger;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, Cast_Smi_Object_Tagged, CheckedCast_RegExpData_HeapObject_Tagged,
    Is_RegExpDataWrapper_HeapObject, SbxCast_BytecodeArray_c460, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_Cast_Tagged_Object_SourceLocation_520_4a3b5,
};
use crate::src::objects::code::Code;
use crate::src::objects::deoptimization_data::{
    DeoptTranslationIterator, DeoptimizationData, DeoptimizationFrameTranslation_Iterator_, DeoptimizationLiteralArray,
    deoptimization_literal_kind,
};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{
    FixedArray, ProtectedFixedArray, TaggedArrayBase, TaggedArrayBase_a8fc, TaggedArrayBase_bd90, kDefaultMode,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray, PrimitiveArrayBase};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{
    HeapObject, IsFixedDoubleArray_Tagged_HeapObject, IsHeapNumber, IsHeapNumber_Tagged_HeapObject,
    IsMap_Tagged_HeapObject,
};
use crate::src::objects::hole::{ArgumentsMarker, TheHole};
use crate::src::objects::instance_type::{IsJSArrayMap, IsJSFunction_InstanceType, IsJSObjectMap, IsJSRegExp_InstanceType};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_regexp::{JSRegExp, RegExpData, RegExpDataWrapper};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::{IsHeapObject, IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::{Brief, Object, ShortPrint__IO_FILE_ptr, UPDATE_WRITE_BARRIER, op_shl};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer_tag::kRegExpDataTrustedPointerTag;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot, PrintF__IO_FILE_ptr};
use crate::src::wasm::value_type::ValueKind;
use rt::offset_of;

/// TODO(jgruber): This duplicates decoding logic already present in
/// TranslatedState/TranslatedFrame. Deduplicate into one class, e.g. by basing
/// printing off TranslatedFrame.
pub unsafe fn DeoptimizationFrameTranslationPrintSingleOpcode(
    os: *mut ostream,
    opcode: TranslationOpcode,
    iterator: *mut DeoptimizationFrameTranslation_Iterator_,
    protected_literal_array: internal_Tagged_c3d49<ProtectedFixedArray>,
    literal_array: internal_Tagged_c3d49<DeoptimizationLiteralArray>,
) {
    rt::local!(converter, NameConverter);
    NameConverter::ctor(converter);
    match opcode {
        translation_opcode::BEGIN_WITH_FEEDBACK
        | translation_opcode::BEGIN_WITHOUT_FEEDBACK
        | translation_opcode::MATCH_PREVIOUS_TRANSLATION => {
            DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator); // Skip the lookback distance.
            let frame_count = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let jsframe_count = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"{frame count=".as_ptr()), frame_count),
                        c", js frame count=".as_ptr(),
                    ),
                    jsframe_count,
                ),
                c"}".as_ptr(),
            );
        }
        translation_opcode::INTERPRETED_FRAME_WITH_RETURN | translation_opcode::INTERPRETED_FRAME_WITHOUT_RETURN => {
            let bytecode_offset = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let shared_info_id = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let bytecode_array_id = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let height = DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator);
            let mut return_value_offset: i32 = 0;
            let mut return_value_count: i32 = 0;
            if opcode == translation_opcode::INTERPRETED_FRAME_WITH_RETURN {
                return_value_offset = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
                return_value_count = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            }
            let shared_info = DeoptimizationLiteralArray::get(literal_array.op_arrow(), shared_info_id);
            let bytecode_array = TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
                protected_literal_array.op_arrow() as *const TaggedArrayBase_a8fc,
                bytecode_array_id as u32,
            )
            .base;
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_u32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        ostream::op_shl_i32(
                                                            op_shl_char_traits_i8_i8_ptr(
                                                                os,
                                                                c"{bytecode_offset=".as_ptr(),
                                                            ),
                                                            bytecode_offset,
                                                        ),
                                                        c", function=".as_ptr(),
                                                    ),
                                                    rt::scoped(SharedFunctionInfo::DebugNameCStr(
                                                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<
                                                            SharedFunctionInfo,
                                                        >(
                                                            shared_info, SourceLocation::CurrentIfDebug()
                                                        )
                                                        .op_arrow(),
                                                    ))
                                                    .0
                                                    .get(),
                                                ),
                                                c", bytecode=".as_ptr(),
                                            ),
                                            &Brief::new::<1>(bytecode_array.base),
                                        ),
                                        c", height=".as_ptr(),
                                    ),
                                    height,
                                ),
                                c", retval=@".as_ptr(),
                            ),
                            return_value_offset,
                        ),
                        c"(#".as_ptr(),
                    ),
                    return_value_count,
                ),
                c")}".as_ptr(),
            );
        }
        translation_opcode::WASM_INLINED_INTO_JS_FRAME => {
            let bailout_id = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let shared_info_id = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let shared_info = DeoptimizationLiteralArray::get(literal_array.op_arrow(), shared_info_id);
            let height = DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(os, c"{bailout_id=".as_ptr()),
                                    bailout_id,
                                ),
                                c", function=".as_ptr(),
                            ),
                            rt::scoped(SharedFunctionInfo::DebugNameCStr(
                                internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                                    shared_info,
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow(),
                            ))
                            .0
                            .get(),
                        ),
                        c", height=".as_ptr(),
                    ),
                    height,
                ),
                c"}".as_ptr(),
            );
        }
        translation_opcode::CONSTRUCT_CREATE_STUB_FRAME => {
            let shared_info_id = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let shared_info = DeoptimizationLiteralArray::get(literal_array.op_arrow(), shared_info_id);
            let height = DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(os, c"{construct create stub, function=".as_ptr()),
                            rt::scoped(SharedFunctionInfo::DebugNameCStr(
                                internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                                    shared_info,
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow(),
                            ))
                            .0
                            .get(),
                        ),
                        c", height=".as_ptr(),
                    ),
                    height,
                ),
                c"}".as_ptr(),
            );
        }
        translation_opcode::CONSTRUCT_INVOKE_STUB_FRAME => {
            let shared_info_id = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let shared_info = DeoptimizationLiteralArray::get(literal_array.op_arrow(), shared_info_id);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"{construct invoke stub, function=".as_ptr()),
                    rt::scoped(SharedFunctionInfo::DebugNameCStr(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                            shared_info,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ))
                    .0
                    .get(),
                ),
                c"}".as_ptr(),
            );
        }
        translation_opcode::BUILTIN_CONTINUATION_FRAME
        | translation_opcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME
        | translation_opcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME => {
            let bailout_id = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let shared_info_id = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let shared_info = DeoptimizationLiteralArray::get(literal_array.op_arrow(), shared_info_id);
            let height = DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(os, c"{bailout_id=".as_ptr()),
                                    bailout_id,
                                ),
                                c", function=".as_ptr(),
                            ),
                            rt::scoped(SharedFunctionInfo::DebugNameCStr(
                                internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                                    shared_info,
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow(),
                            ))
                            .0
                            .get(),
                        ),
                        c", height=".as_ptr(),
                    ),
                    height,
                ),
                c"}".as_ptr(),
            );
        }
        translation_opcode::JS_TO_WASM_BUILTIN_CONTINUATION_FRAME => {
            let bailout_id = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let shared_info_id = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let shared_info = DeoptimizationLiteralArray::get(literal_array.op_arrow(), shared_info_id);
            let height = DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator);
            let wasm_return_type = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_i32(
                                            op_shl_char_traits_i8_i8_ptr(os, c"{bailout_id=".as_ptr()),
                                            bailout_id,
                                        ),
                                        c", function=".as_ptr(),
                                    ),
                                    rt::scoped(SharedFunctionInfo::DebugNameCStr(
                                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                                            shared_info,
                                            SourceLocation::CurrentIfDebug(),
                                        )
                                        .op_arrow(),
                                    ))
                                    .0
                                    .get(),
                                ),
                                c", height=".as_ptr(),
                            ),
                            height,
                        ),
                        c", wasm_return_type=".as_ptr(),
                    ),
                    wasm_return_type,
                ),
                c"}".as_ptr(),
            );
        }
        translation_opcode::LIFTOFF_FRAME => {
            let bailout_id = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let height = DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator);
            let function_id = DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(os, c"{bailout_id=".as_ptr()),
                                    bailout_id,
                                ),
                                c", height=".as_ptr(),
                            ),
                            height,
                        ),
                        c", function_id=".as_ptr(),
                    ),
                    function_id,
                ),
                c"}".as_ptr(),
            );
        }
        translation_opcode::INLINED_EXTRA_ARGUMENTS => {
            let shared_info_id = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let shared_info = DeoptimizationLiteralArray::get(literal_array.op_arrow(), shared_info_id);
            let height = DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator);
            let parameter_count =
                DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(os, c"{function=".as_ptr()),
                                    rt::scoped(SharedFunctionInfo::DebugNameCStr(
                                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                                            shared_info,
                                            SourceLocation::CurrentIfDebug(),
                                        )
                                        .op_arrow(),
                                    ))
                                    .0
                                    .get(),
                                ),
                                c", height=".as_ptr(),
                            ),
                            height,
                        ),
                        c", parameter_count=".as_ptr(),
                    ),
                    parameter_count,
                ),
                c"}".as_ptr(),
            );
        }
        translation_opcode::REGISTER => {
            let reg_code =
                DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator) as i32;
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()),
                    NameConverter::NameOfCPURegister(converter, reg_code),
                ),
                c"}".as_ptr(),
            );
        }
        translation_opcode::INT32_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator) as i32;
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()),
                    NameConverter::NameOfCPURegister(converter, reg_code),
                ),
                c" (int32)}".as_ptr(),
            );
        }
        translation_opcode::INT64_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator) as i32;
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()),
                    NameConverter::NameOfCPURegister(converter, reg_code),
                ),
                c" (int64)}".as_ptr(),
            );
        }
        translation_opcode::SIGNED_BIGINT64_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator) as i32;
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()),
                    NameConverter::NameOfCPURegister(converter, reg_code),
                ),
                c" (signed bigint64)}".as_ptr(),
            );
        }
        translation_opcode::UNSIGNED_BIGINT64_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator) as i32;
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()),
                    NameConverter::NameOfCPURegister(converter, reg_code),
                ),
                c" (unsigned bigint64)}".as_ptr(),
            );
        }
        translation_opcode::UINT32_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator) as i32;
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()),
                    NameConverter::NameOfCPURegister(converter, reg_code),
                ),
                c" (uint32)}".as_ptr(),
            );
        }
        translation_opcode::BOOL_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator) as i32;
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()),
                    NameConverter::NameOfCPURegister(converter, reg_code),
                ),
                c" (bool)}".as_ptr(),
            );
        }
        translation_opcode::FLOAT_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator) as i32;
            op_shl_char_traits_i8_i8_ptr(
                op_shl_XMMRegister_const_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()),
                    RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(reg_code as i8),
                ),
                c"}".as_ptr(),
            );
        }
        translation_opcode::DOUBLE_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator) as i32;
            op_shl_char_traits_i8_i8_ptr(
                op_shl_XMMRegister_const_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()),
                    RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(reg_code as i8),
                ),
                c"}".as_ptr(),
            );
        }
        translation_opcode::HOLEY_DOUBLE_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator) as i32;
            op_shl_char_traits_i8_i8_ptr(
                op_shl_XMMRegister_const_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()),
                    RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(reg_code as i8),
                ),
                c" (holey)}".as_ptr(),
            );
        }
        translation_opcode::SIMD128_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator) as i32;
            op_shl_char_traits_i8_i8_ptr(
                op_shl_XMMRegister_const_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()),
                    RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(reg_code as i8),
                ),
                c" (Simd128)}".as_ptr(),
            );
        }
        translation_opcode::TAGGED_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()), input_slot_index),
                c"}".as_ptr(),
            );
        }
        translation_opcode::INT32_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()), input_slot_index),
                c" (int32)}".as_ptr(),
            );
        }
        translation_opcode::INT64_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()), input_slot_index),
                c" (int64)}".as_ptr(),
            );
        }
        translation_opcode::SIGNED_BIGINT64_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()), input_slot_index),
                c" (signed bigint64)}".as_ptr(),
            );
        }
        translation_opcode::UNSIGNED_BIGINT64_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()), input_slot_index),
                c" (unsigned bigint64)}".as_ptr(),
            );
        }
        translation_opcode::UINT32_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()), input_slot_index),
                c" (uint32)}".as_ptr(),
            );
        }
        translation_opcode::BOOL_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()), input_slot_index),
                c" (bool)}".as_ptr(),
            );
        }
        translation_opcode::FLOAT_STACK_SLOT
        | translation_opcode::DOUBLE_STACK_SLOT
        | translation_opcode::SIMD128_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()), input_slot_index),
                c"}".as_ptr(),
            );
        }
        translation_opcode::HOLEY_DOUBLE_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"{input=".as_ptr()), input_slot_index),
                c" (holey)}".as_ptr(),
            );
        }
        translation_opcode::OPTIMIZED_OUT => {
            op_shl_char_traits_i8_i8_ptr(os, c"{optimized_out}}".as_ptr());
        }
        translation_opcode::LITERAL => {
            let literal_index = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let literal_value = DeoptimizationLiteralArray::get(literal_array.op_arrow(), literal_index);
            op_shl_char_traits_i8_i8_ptr(
                op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"{literal_id=".as_ptr()), literal_index),
                        c" (".as_ptr(),
                    ),
                    &Brief::new::<1>(literal_value.base),
                ),
                c")}".as_ptr(),
            );
        }
        translation_opcode::DOUBLE_LITERAL | translation_opcode::HOLEY_DOUBLE_LITERAL => {
            let low = DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator);
            let high = DeoptTranslationIterator::NextOperandUnsigned(iterator as *mut DeoptTranslationIterator);
            let value = Float64::FromBits(((high as usize) << 32) | low as usize);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::__Cr_op_shl_fn_912af(
                            ostream::op_shl_usize(
                                ostream::__Cr_op_shl_fn_912af(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_f64(
                                            op_shl_char_traits_i8_i8_ptr(os, c"{double_literal=".as_ptr()),
                                            Float64::get_scalar(&raw const value),
                                        ),
                                        c" (0x".as_ptr(),
                                    ),
                                    Some(hex),
                                ),
                                value.get_bits(),
                            ),
                            Some(dec),
                        ),
                        c")".as_ptr(),
                    ),
                    if opcode == translation_opcode::HOLEY_DOUBLE_LITERAL {
                        c" (holey)".as_ptr()
                    } else {
                        rt::EMPTY.as_ptr()
                    },
                ),
                c"}".as_ptr(),
            );
        }
        translation_opcode::DUPLICATED_OBJECT => {
            let object_index = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"{object_index=".as_ptr()), object_index),
                c"}".as_ptr(),
            );
        }
        translation_opcode::ARGUMENTS_ELEMENTS => {
            let arguments_type =
                DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator) as CreateArgumentsType;
            op_shl_char_traits_i8_i8_ptr(
                op_shl_CreateArgumentsType(
                    op_shl_char_traits_i8_i8_ptr(os, c"{arguments_type=".as_ptr()),
                    arguments_type,
                ),
                c"}".as_ptr(),
            );
        }
        translation_opcode::ARGUMENTS_LENGTH => {
            op_shl_char_traits_i8_i8_ptr(os, c"{arguments_length}".as_ptr());
        }
        translation_opcode::REST_LENGTH => {
            op_shl_char_traits_i8_i8_ptr(os, c"{rest_length}".as_ptr());
        }
        translation_opcode::CAPTURED_OBJECT => {
            let args_length = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"{length=".as_ptr()), args_length),
                c"}".as_ptr(),
            );
        }
        translation_opcode::STRING_CONCAT => {
            op_shl_char_traits_i8_i8_ptr(os, c"{string_concat}".as_ptr());
        }
        translation_opcode::UPDATE_FEEDBACK => {
            let literal_index = DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator);
            let slot =
                FeedbackSlot::new_i32(DeoptTranslationIterator::NextOperand(iterator as *mut DeoptTranslationIterator));
            op_shl_char_traits_i8_i8_ptr(
                crate::src::utils::utils::op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(os, c"{feedback={vector_index=".as_ptr()),
                            literal_index,
                        ),
                        c", slot=".as_ptr(),
                    ),
                    slot,
                ),
                c"}}".as_ptr(),
            );
        }
        _ => {}
    }
    op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
}

impl TranslatedValue {
    pub unsafe fn NewDeferredObject(container: *mut TranslatedState, length: i32, object_index: i32) -> Self {
        let mut slot = Self::new(container, Self::kCapturedObject);
        *slot.materialization_info_() = TranslatedValue_MaterializedObjectInfo { id_: object_index, length_: length };
        slot
    }

    pub unsafe fn NewDuplicateObject(container: *mut TranslatedState, id: i32) -> Self {
        let mut slot = Self::new(container, Self::kDuplicatedObject);
        *slot.materialization_info_() = TranslatedValue_MaterializedObjectInfo { id_: id, length_: -1 };
        slot
    }

    pub unsafe fn NewStringConcat(container: *mut TranslatedState, id: i32) -> Self {
        let mut slot = Self::new(container, Self::kCapturedStringConcat);
        *slot.materialization_info_() = TranslatedValue_MaterializedObjectInfo { id_: id, length_: -1 };
        slot
    }

    pub unsafe fn NewFloat(container: *mut TranslatedState, value: Float32) -> Self {
        let mut slot = Self::new(container, Self::kFloat);
        *slot.float_value_() = value;
        slot
    }

    pub unsafe fn NewDouble(container: *mut TranslatedState, value: Float64) -> Self {
        let mut slot = Self::new(container, Self::kDouble);
        *slot.double_value_() = value;
        slot
    }

    pub unsafe fn NewHoleyDouble(container: *mut TranslatedState, value: Float64) -> Self {
        let mut slot = Self::new(container, Self::kHoleyDouble);
        *slot.double_value_() = value;
        slot
    }

    pub unsafe fn NewSimd128(container: *mut TranslatedState, value: Simd128) -> Self {
        let mut slot = Self::new(container, Self::kSimd128);
        slot.simd128_value_ = value;
        slot
    }

    pub unsafe fn NewInt32(container: *mut TranslatedState, value: i32) -> Self {
        let mut slot = Self::new(container, Self::kInt32);
        *slot.int32_value_() = value;
        slot
    }

    pub unsafe fn NewInt64(container: *mut TranslatedState, value: isize) -> Self {
        let mut slot = Self::new(container, Self::kInt64);
        *slot.int64_value_() = value;
        slot
    }

    pub unsafe fn NewInt64ToBigInt(container: *mut TranslatedState, value: isize) -> Self {
        let mut slot = Self::new(container, Self::kInt64ToBigInt);
        *slot.int64_value_() = value;
        slot
    }

    pub unsafe fn NewUint64ToBigInt(container: *mut TranslatedState, value: usize) -> Self {
        let mut slot = Self::new(container, Self::kUint64ToBigInt);
        *slot.uint64_value_() = value;
        slot
    }

    pub unsafe fn NewUint32(container: *mut TranslatedState, value: u32) -> Self {
        let mut slot = Self::new(container, Self::kUint32);
        *slot.uint32_value_() = value;
        slot
    }

    pub unsafe fn NewUint64(container: *mut TranslatedState, value: usize) -> Self {
        let mut slot = Self::new(container, Self::kUint64);
        *slot.uint64_value_() = value;
        slot
    }

    pub unsafe fn NewBool(container: *mut TranslatedState, value: u32) -> Self {
        let mut slot = Self::new(container, Self::kBoolBit);
        *slot.uint32_value_() = value;
        slot
    }

    pub unsafe fn NewTagged(container: *mut TranslatedState, literal: Tagged_Object) -> Self {
        let mut slot = Self::new(container, Self::kTagged);
        *slot.raw_literal_() = literal;
        slot
    }

    pub unsafe fn NewInvalid(container: *mut TranslatedState) -> Self { Self::new(container, Self::kInvalid) }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { TranslatedState::isolate((*this).container_) }

    /// Checked accessors for the union members.
    pub unsafe fn raw_literal(this: *const Self) -> Tagged_Object { *(*this).raw_literal_() }

    pub unsafe fn int32_value(this: *const Self) -> i32 { *(*this).int32_value_() }

    pub unsafe fn int64_value(this: *const Self) -> isize { *(*this).int64_value_() }

    pub unsafe fn uint64_value(this: *const Self) -> usize { *(*this).uint64_value_() }

    pub unsafe fn uint32_value(this: *const Self) -> u32 { *(*this).uint32_value_() }

    pub unsafe fn float_value(this: *const Self) -> Float32 { *(*this).float_value_() }

    pub unsafe fn double_value(this: *const Self) -> Float64 { *(*this).double_value_() }

    pub unsafe fn simd_value(this: *const Self) -> Simd128 {
        let _cmp = base_CmpEQImpl_T_T_424_3247d(Self::kind(this), Self::kSimd128);
        rt::check!(_cmp, V8_Fatal, c"kind() == kSimd128");
        (*this).simd128_value_
    }

    pub unsafe fn object_length(this: *const Self) -> i32 { (*(*this).materialization_info_()).length_ }

    pub unsafe fn object_index(this: *const Self) -> i32 { (*(*this).materialization_info_()).id_ }

    /// Allocation-free getter of the value.
    /// Returns ReadOnlyRoots::arguments_marker() if allocation would be necessary
    /// to get the value. In the case of numbers, returns a Smi if possible.
    pub unsafe fn GetRawValue(this: *const Self) -> Tagged_Object {
        // If we have a value, return it.
        if Self::materialization_state(this) == Self::kFinished {
            let mut smi: i32 = 0;
            if IsHeapNumber_Tagged_HeapObject((*this).storage_.internal_op_deref_const_34859())
                && DoubleToSmiInteger(
                    Object::NumberValue_Tagged_Object(Tagged_Object::new_TaggedImpl_1_usize(
                        (*this).storage_.internal_op_deref_const_34859().base,
                    )),
                    &raw mut smi,
                )
            {
                return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(smi).base);
            }
            return Tagged_Object::new_TaggedImpl_1_usize((*this).storage_.internal_op_deref_const_34859().base);
        }
        // Otherwise, do a best effort to get the value without allocation.
        let on_1 = Self::kind(this);
        match on_1 {
            Self::kTagged => return Self::raw_literal(this),
            Self::kInt32 => {
                let is_smi = Smi::IsValid_i32(Self::int32_value(this));
                if is_smi {
                    return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(Self::int32_value(this)).base);
                }
            }
            Self::kInt64 => {
                let is_smi = Self::int64_value(this) >= Smi::kMinValue as isize
                    && Self::int64_value(this) <= Smi::kMaxValue as isize;
                if is_smi {
                    return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromIntptr(Self::int64_value(this)).base);
                }
            }
            Self::kInt64ToBigInt => {
                // Return the arguments marker.
            }
            Self::kUint32 => {
                let is_smi = Self::uint32_value(this) as usize <= Smi::kMaxValue as usize;
                if is_smi {
                    return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(Self::uint32_value(this) as i32).base);
                }
            }
            Self::kBoolBit => {
                if Self::uint32_value(this) == 0 {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).false_value().base.base.base,
                    );
                } else {
                    let _cmp = base_CmpEQImpl_T_T_424_88ed3(1, Self::uint32_value(this));
                    rt::check!(_cmp, V8_Fatal, c"1U == uint32_value()");
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).true_value().base.base.base,
                    );
                }
            }
            Self::kFloat => {
                let mut smi: i32 = 0;
                if DoubleToSmiInteger(Float32::get_scalar(&Self::float_value(this)) as f64, &raw mut smi) {
                    return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(smi).base);
                }
            }
            Self::kHoleyDouble | Self::kDouble => {
                if on_1 == Self::kHoleyDouble {
                    // V8_ENABLE_UNDEFINED_DOUBLE
                    if Self::double_value(this).is_hole_nan() || Self::double_value(this).is_undefined_nan() {
                        // Hole NaNs and undefined NaNs that made it to here represent the
                        // undefined value.
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value().base.base.base,
                        );
                    }
                }
                let mut smi: i32 = 0;
                if DoubleToSmiInteger(Float64::get_scalar(&Self::double_value(this)), &raw mut smi) {
                    return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(smi).base);
                }
            }
            _ => {}
        }
        // If we could not get the value without allocation, return the arguments
        // marker.
        Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).arguments_marker().base.base.base,
        )
    }

    pub unsafe fn set_initialized_storage(this: *mut Self, storage: Handle<HeapObject>) {
        (*this).storage_ = storage;
        (*this).materialization_state_ = Self::kFinished;
    }

    /// Returns the value, possibly materializing it first (and the whole subgraph
    /// reachable from this value). In the case of numbers, returns a Smi if
    /// possible.
    pub unsafe fn GetValue(this: *mut Self) -> Handle<Object> {
        let value = Handle::<Object>::new_Tagged_Object_Isolate_ptr(Self::GetRawValue(this), Self::isolate(this));
        if Self::materialization_state(this) == Self::kFinished {
            return value;
        }
        if IsSmi_Tagged_Object(value.internal_op_deref_const_2e33d()) {
            // Even though stored as a Smi, this number might instead be needed as a
            // HeapNumber when materializing a JSObject with a field of HeapObject
            // representation. Since we don't have this information available here, we
            // just always allocate a HeapNumber and later extract the Smi again if we
            // don't need a HeapObject.
            Self::set_initialized_storage(
                this,
                Handle::<HeapObject>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                    Object::NumberValue_Tagged_Object(value.internal_op_deref_const_2e33d()),
                )),
            );
            return value;
        }
        if value
            .internal_op_deref_const_2e33d()
            .base
            .op_ne::<1>(ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).arguments_marker().base.base.base)
        {
            Self::set_initialized_storage(
                this,
                internal_Cast_T_SourceLocation_520_d4b93::<Object, HeapObject>(value, SourceLocation::CurrentIfDebug()),
            );
            return Handle::<Object>::new_T_172::<HeapObject>((*this).storage_);
        }
        // Otherwise we have to materialize.

        if Self::IsCapturedObject(this) || Self::kind(this) == Self::kDuplicatedObject {
            // We need to materialize the object (or possibly even object graphs).
            // To make the object verifier happy, we materialize in two steps.

            // 1. Allocate storage for reachable objects. This makes sure that for
            //    each object we have allocated space on heap. The space will be
            //    a byte array that will be later initialized, or a fully
            //    initialized object if it is safe to allocate one that will
            //    pass the verifier.
            TranslatedState::EnsureObjectAllocatedAt((*this).container_, this);
            // 2. Initialize the objects. If we have allocated only byte arrays
            //    for some objects, we now overwrite the byte arrays with the
            //    correct object fields. Note that this phase does not allocate
            //    any new objects, so it does not trigger the object verifier.
            return Handle::<Object>::new_T_172::<HeapObject>(TranslatedState::InitializeObjectAt(
                (*this).container_,
                this,
            ));
        }
        if Self::kind(this) == Self::kCapturedStringConcat {
            // We need to materialize the string concatenation.
            return Handle::<Object>::new_T_172::<HeapObject>(TranslatedState::ResolveStringConcat(
                (*this).container_,
                this,
            ));
        }
        let mut number: f64 = 0.0;
        let heap_object: Handle<HeapObject> = match Self::kind(this) {
            Self::kInt32 => {
                number = Self::int32_value(this) as f64;
                Handle::<HeapObject>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                    number,
                ))
            }
            Self::kInt64 => {
                number = Self::int64_value(this) as f64;
                Handle::<HeapObject>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                    number,
                ))
            }
            Self::kInt64ToBigInt => Handle::<HeapObject>::new_T_172::<BigInt>(BigInt::FromInt64_Isolate(
                Self::isolate(this),
                Self::int64_value(this),
                allocation_type::kYoung,
            )),
            Self::kUint64ToBigInt => Handle::<HeapObject>::new_T_172::<BigInt>(BigInt::FromUint64_Isolate(
                Self::isolate(this),
                Self::uint64_value(this),
                allocation_type::kYoung,
            )),
            Self::kUint32 => {
                number = Self::uint32_value(this) as f64;
                Handle::<HeapObject>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                    number,
                ))
            }
            Self::kFloat => {
                number = Float32::get_scalar(&Self::float_value(this)) as f64;
                Handle::<HeapObject>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                    number,
                ))
            }
            Self::kDouble | Self::kHoleyDouble => {
                if Float64::is_nan(&Self::double_value(this)) {
                    number = f64::NAN;
                } else {
                    number = Float64::get_scalar(&Self::double_value(this));
                }
                Handle::<HeapObject>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                    number,
                ))
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        Self::set_initialized_storage(this, heap_object);
        Handle::<Object>::new_T_172::<HeapObject>((*this).storage_)
    }

    pub unsafe fn GetDoubleValue(this: *mut Self) -> Float64 {
        match Self::kind(this) {
            Self::kDouble | Self::kHoleyDouble => Self::double_value(this),
            Self::kFloat => Float64::FromMaybeNaN(Float32::get_scalar(&Self::float_value(this)) as f64),
            Self::kInt32 => Float64::new_f64(Self::int32_value(this) as f64),
            Self::kUint32 => Float64::new_f64(Self::uint32_value(this) as f64),
            _ => {
                let value = DirectHandle::<Object>::internal_new_T_674_f08ef(Self::GetValue(this));
                if IsNumber(value.internal_op_deref_const_1a7e3()) {
                    Float64::FromMaybeNaN(Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3()))
                } else if value.is_identical_to::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                )) {
                    Float64::undefined_nan()
                } else {
                    rt::check!(
                        value.is_identical_to::<TheHole>(FactoryBase::<Factory>::internal_the_hole_value_53af7(
                            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                        )),
                        V8_Fatal,
                        c"value.is_identical_to(isolate()->factory()->the_hole_value())"
                    );
                    Float64::hole_nan()
                }
            }
        }
    }

    pub unsafe fn IsMaterializedObject(this: *const Self) -> bool {
        match Self::kind(this) {
            Self::kCapturedObject
            | Self::kUniqueCapturedObject
            | Self::kDuplicatedObject
            | Self::kCapturedStringConcat => true,
            _ => false,
        }
    }

    pub unsafe fn IsMaterializableByDebugger(this: *const Self) -> bool {
        // At the moment, we only allow materialization of doubles.
        Self::kind(this) == Self::kDouble || Self::kind(this) == Self::kHoleyDouble
    }

    pub unsafe fn GetChildrenCount(this: *const Self) -> i32 {
        if Self::IsCapturedObject(this) {
            Self::object_length(this)
        } else if Self::kind(this) == Self::kCapturedStringConcat {
            1 + 1
        } else {
            0
        }
    }
}

impl TranslatedState {
    pub unsafe fn GetUInt64Slot(fp: usize, slot_offset: i32) -> usize {
        *Memory::<usize>(fp.wrapping_add(slot_offset as usize))
    }

    pub unsafe fn GetUInt32Slot(fp: usize, slot_offset: i32) -> u32 {
        let address = fp.wrapping_add(slot_offset as usize);
        *Memory::<u32>(address)
    }

    pub unsafe fn GetFloatSlot(fp: usize, slot_offset: i32) -> Float32 {
        Float32::FromBits(Self::GetUInt32Slot(fp, slot_offset))
    }

    pub unsafe fn GetDoubleSlot(fp: usize, slot_offset: i32) -> Float64 {
        Float64::FromBits(Self::GetUInt64Slot(fp, slot_offset))
    }

    pub unsafe fn getSimd128Slot(fp: usize, slot_offset: i32) -> Simd128 {
        ReadUnalignedValue_Simd128(fp.wrapping_add(slot_offset as usize))
    }
}

impl TranslatedValue {
    pub unsafe fn Handlify(this: *mut Self) {
        if Self::kind(this) == Self::kTagged && IsHeapObject(Self::raw_literal(this)) {
            Self::set_initialized_storage(
                this,
                Handle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(
                    Cast_HeapObject_Object_Tagged(Self::raw_literal(this), SourceLocation::CurrentIfDebug()),
                    Self::isolate(this),
                ),
            );
            *(*this).raw_literal_() = Tagged_Object::new();
        }
    }
}

impl TranslatedFrame {
    /// Constructor static methods.
    pub unsafe fn UnoptimizedJSFrame(
        ret: *mut Self,
        bytecode_offset: BytecodeOffset,
        shared_info: internal_Tagged_c3d49<SharedFunctionInfo>,
        bytecode_array: internal_Tagged_c3d49<BytecodeArray>,
        height: u32,
        return_value_offset: i32,
        return_value_count: i32,
    ) {
        Self::ctor_Kind(
            ret,
            Self::kUnoptimizedFunction,
            shared_info,
            bytecode_array,
            height,
            return_value_offset,
            return_value_count,
        );
        let _frame = rt::guard(ret);
        (*ret).bytecode_offset_ = bytecode_offset;
        core::mem::forget(_frame);
    }

    pub unsafe fn InlinedExtraArguments(
        ret: *mut Self,
        shared_info: internal_Tagged_c3d49<SharedFunctionInfo>,
        height: u32,
        formal_parameter_count: u32,
    ) {
        Self::ctor_Kind(
            ret,
            Self::kInlinedExtraArguments,
            shared_info,
            <internal_Tagged_c3d49<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
        let _frame = rt::guard(ret);
        (*ret).formal_parameter_count_ = formal_parameter_count as i32;
        core::mem::forget(_frame);
    }

    pub unsafe fn ConstructCreateStubFrame(
        ret: *mut Self,
        shared_info: internal_Tagged_c3d49<SharedFunctionInfo>,
        height: u32,
    ) {
        Self::ctor_Kind(
            ret,
            Self::kConstructCreateStub,
            shared_info,
            <internal_Tagged_c3d49<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
    }

    pub unsafe fn ConstructInvokeStubFrame(ret: *mut Self, shared_info: internal_Tagged_c3d49<SharedFunctionInfo>) {
        Self::ctor_Kind(
            ret,
            Self::kConstructInvokeStub,
            shared_info,
            <internal_Tagged_c3d49<BytecodeArray>>::new(),
            0,
            0,
            0,
        );
    }

    pub unsafe fn BuiltinContinuationFrame(
        ret: *mut Self,
        bytecode_offset: BytecodeOffset,
        shared_info: internal_Tagged_c3d49<SharedFunctionInfo>,
        height: u32,
    ) {
        Self::ctor_Kind(
            ret,
            Self::kBuiltinContinuation,
            shared_info,
            <internal_Tagged_c3d49<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
        let _frame = rt::guard(ret);
        (*ret).bytecode_offset_ = bytecode_offset;
        core::mem::forget(_frame);
    }

    pub unsafe fn WasmInlinedIntoJSFrame(
        ret: *mut Self,
        bytecode_offset: BytecodeOffset,
        shared_info: internal_Tagged_c3d49<SharedFunctionInfo>,
        height: u32,
    ) {
        Self::ctor_Kind(
            ret,
            Self::kWasmInlinedIntoJS,
            shared_info,
            <internal_Tagged_c3d49<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
        let _frame = rt::guard(ret);
        (*ret).bytecode_offset_ = bytecode_offset;
        core::mem::forget(_frame);
    }

    pub unsafe fn JSToWasmBuiltinContinuationFrame(
        ret: *mut Self,
        bytecode_offset: BytecodeOffset,
        shared_info: internal_Tagged_c3d49<SharedFunctionInfo>,
        height: u32,
        return_kind: __Cr_optional_15d95<u8>,
    ) {
        Self::ctor_Kind(
            ret,
            Self::kJSToWasmBuiltinContinuation,
            shared_info,
            <internal_Tagged_c3d49<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
        let _frame = rt::guard(ret);
        (*ret).bytecode_offset_ = bytecode_offset;
        (*ret).return_kind_ = return_kind;
        core::mem::forget(_frame);
    }

    pub unsafe fn LiftoffFrame(ret: *mut Self, bytecode_offset: BytecodeOffset, height: u32, function_index: u32) {
        // WebAssembly functions do not have a SharedFunctionInfo on the stack.
        // The deoptimizer has to recover the function-specific data based on the PC.
        let shared_info = <internal_Tagged_c3d49<SharedFunctionInfo>>::new();
        Self::ctor_Kind(
            ret,
            Self::kLiftoffFunction,
            shared_info,
            <internal_Tagged_c3d49<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
        let _frame = rt::guard(ret);
        (*ret).bytecode_offset_ = bytecode_offset;
        (*ret).wasm_function_index_ = function_index as i32;
        core::mem::forget(_frame);
    }

    pub unsafe fn JavaScriptBuiltinContinuationFrame(
        ret: *mut Self,
        bytecode_offset: BytecodeOffset,
        shared_info: internal_Tagged_c3d49<SharedFunctionInfo>,
        height: u32,
    ) {
        Self::ctor_Kind(
            ret,
            Self::kJavaScriptBuiltinContinuation,
            shared_info,
            <internal_Tagged_c3d49<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
        let _frame = rt::guard(ret);
        (*ret).bytecode_offset_ = bytecode_offset;
        core::mem::forget(_frame);
    }

    pub unsafe fn JavaScriptBuiltinContinuationWithCatchFrame(
        ret: *mut Self,
        bytecode_offset: BytecodeOffset,
        shared_info: internal_Tagged_c3d49<SharedFunctionInfo>,
        height: u32,
    ) {
        Self::ctor_Kind(
            ret,
            Self::kJavaScriptBuiltinContinuationWithCatch,
            shared_info,
            <internal_Tagged_c3d49<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
        let _frame = rt::guard(ret);
        (*ret).bytecode_offset_ = bytecode_offset;
        core::mem::forget(_frame);
    }

    pub unsafe fn GetValueCount(this: *const Self) -> i32 {
        // The function is added to all frame state descriptors in
        // InstructionSelector::AddInputsToFrameStateDescriptor.
        match Self::kind(this) {
            Self::kUnoptimizedFunction => {
                let parameter_count = BytecodeArray::parameter_count((*this).raw_bytecode_array_.op_arrow()) as i32;
                return (Self::height(this) as i32)
                    .wrapping_add(parameter_count)
                    .wrapping_add(TranslatedFrame_GetValueCount_kTheContext_963)
                    .wrapping_add(TranslatedFrame_GetValueCount_kTheFunction)
                    .wrapping_add(TranslatedFrame_GetValueCount_kTheAccumulator);
            }
            Self::kInlinedExtraArguments => {
                return (Self::height(this) as i32).wrapping_add(TranslatedFrame_GetValueCount_kTheFunction);
            }
            Self::kConstructCreateStub
            | Self::kConstructInvokeStub
            | Self::kBuiltinContinuation
            | Self::kJSToWasmBuiltinContinuation
            | Self::kJavaScriptBuiltinContinuation
            | Self::kJavaScriptBuiltinContinuationWithCatch => {
                return (Self::height(this) as i32)
                    .wrapping_add(TranslatedFrame_GetValueCount_kTheContext_980)
                    .wrapping_add(TranslatedFrame_GetValueCount_kTheFunction);
            }
            Self::kWasmInlinedIntoJS => {
                return (Self::height(this) as i32)
                    .wrapping_add(TranslatedFrame_GetValueCount_kTheContext_985)
                    .wrapping_add(TranslatedFrame_GetValueCount_kTheFunction);
            }
            Self::kLiftoffFunction => return Self::height(this) as i32,
            Self::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

/// The function is added to all frame state descriptors in
/// InstructionSelector::AddInputsToFrameStateDescriptor.
pub const TranslatedFrame_GetValueCount_kTheFunction: i32 = 1;

pub const TranslatedFrame_GetValueCount_kTheContext_963: i32 = 1;

pub const TranslatedFrame_GetValueCount_kTheAccumulator: i32 = 1;

pub const TranslatedFrame_GetValueCount_kTheContext_980: i32 = 1;

pub const TranslatedFrame_GetValueCount_kTheContext_985: i32 = 1;

impl TranslatedFrame {
    pub unsafe fn Handlify(this: *mut Self, isolate: *mut Isolate) {
        let _cmp = base_CmpEQImpl_T_T_424_cba87((*this).handle_state_, Self::kRawPointers);
        rt::check!(_cmp, V8_Fatal, c"handle_state_ == kRawPointers");
        if !(*this).raw_shared_info_.base.is_null() {
            *(*this).shared_info_() =
                internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>((*this).raw_shared_info_, isolate);
        }
        if !(*this).raw_bytecode_array_.base.is_null() {
            *(*this).bytecode_array_() =
                internal_handle_T_Isolate_ptr_72_3c72b::<BytecodeArray>((*this).raw_bytecode_array_, isolate);
        }
        for value in rt::each(
            <base_SmallVector_fb147<TranslatedValue, 8>>::begin(&raw mut (*this).values_),
            <base_SmallVector_fb147<TranslatedValue, 8>>::end(&raw mut (*this).values_),
        ) {
            TranslatedValue::Handlify(value);
        }
        (*this).handle_state_ = Self::kHandles;
    }

    /// Returns the active (potentially debug) BytecodeArray associated with this
    /// frame's SharedFunctionInfo after verifying that the frame's original
    /// BytecodeArray is consistent with it.
    pub unsafe fn GetActiveBytecodeArray(
        this: *const Self,
        isolate: *mut Isolate,
    ) -> internal_Tagged_c3d49<BytecodeArray> {
        let mut bytecodes = SharedFunctionInfo::GetBytecodeArrays(Self::raw_shared_info(this).op_arrow(), isolate);
        let _cmp = base_CmpEQImpl_T_T_424_f7a63::<BytecodeArray, BytecodeArray>(
            bytecodes.original().read_unaligned(),
            Self::raw_bytecode_array(this),
        );
        rt::check!(_cmp, V8_Fatal, c"bytecodes.original == raw_bytecode_array()");
        bytecodes.active().read_unaligned()
    }
}

impl DeoptimizationLiteralProvider {
    pub unsafe fn ctor_Tagged_DeoptimizationLiteralArray(
        this: *mut Self,
        literal_array: internal_Tagged_c3d49<DeoptimizationLiteralArray>,
    ) {
        (*this).literals_on_heap_ = literal_array;
        (*this).literals_off_heap_ = vector_DeoptimizationLiteral::new();
    }

    pub unsafe fn ctor(this: *mut Self, literals: *mut vector_DeoptimizationLiteral) {
        (*this).literals_on_heap_ = <internal_Tagged_c3d49<DeoptimizationLiteralArray>>::new();
        (*this).literals_off_heap_ = vector_DeoptimizationLiteral::__Cr_new_T_8c437(literals);
    }

    pub unsafe fn dtor(this: *mut Self) {
        vector_DeoptimizationLiteral::__Cr_dtor_6810b(&raw mut (*this).literals_off_heap_);
    }

    pub unsafe fn Get(this: *const Self, container: *mut TranslatedState, literal_index: i32) -> TranslatedValue {
        if !(*this).literals_on_heap_.base.is_null() {
            return TranslatedValue::NewTagged(
                container,
                DeoptimizationLiteralArray::get((*this).literals_on_heap_.op_arrow(), literal_index),
            );
        }
        rt::check!((*v8_flags.p()).wasm_deopt.to_bool(), V8_Fatal, c"v8_flags.wasm_deopt");
        let _cmp = CmpLTImpl_i32_usize(
            literal_index,
            vector_DeoptimizationLiteral::size(&raw const (*this).literals_off_heap_),
        );
        rt::check!(_cmp, V8_Fatal, c"literal_index < literals_off_heap_.size()");
        let literal =
            vector_DeoptimizationLiteral::op_index_const(&raw const (*this).literals_off_heap_, literal_index as usize);
        match (*literal).kind() {
            deoptimization_literal_kind::kWasmInt32 => TranslatedValue::NewInt32(container, (*literal).GetInt32()),
            deoptimization_literal_kind::kWasmInt64 => TranslatedValue::NewInt64(container, (*literal).GetInt64()),
            deoptimization_literal_kind::kWasmFloat32 => TranslatedValue::NewFloat(container, (*literal).GetFloat32()),
            deoptimization_literal_kind::kWasmFloat64 => TranslatedValue::NewDouble(container, (*literal).GetFloat64()),
            deoptimization_literal_kind::kWasmI31Ref => {
                TranslatedValue::NewTagged(container, Tagged_Object::new_TaggedImpl_1_usize((*literal).GetSmi().base))
            }
            _ => FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!()),
        }
    }
}

impl TranslatedState {
    pub unsafe fn CreateNextTranslatedFrame(
        ret: *mut TranslatedFrame,
        this: *mut Self,
        iterator: *mut DeoptTranslationIterator,
        protected_literal_array: internal_Tagged_c3d49<ProtectedFixedArray>,
        literal_array: *const DeoptimizationLiteralProvider,
        fp: usize,
        trace_file: *mut _IO_FILE,
    ) {
        let opcode = DeoptTranslationIterator::NextOpcode(iterator);
        match opcode {
            translation_opcode::INTERPRETED_FRAME_WITH_RETURN
            | translation_opcode::INTERPRETED_FRAME_WITHOUT_RETURN => {
                let bytecode_offset = BytecodeOffset::new(DeoptTranslationIterator::NextOperand(iterator));
                let shared_info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).op_arrow(),
                        DeoptTranslationIterator::NextOperand(iterator),
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let bytecode_array = SbxCast_BytecodeArray_c460(
                    TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
                        protected_literal_array.op_arrow() as *const TaggedArrayBase_a8fc,
                        DeoptTranslationIterator::NextOperand(iterator) as u32,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let height = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                let mut return_value_offset: i32 = 0;
                let mut return_value_count: i32 = 0;
                if opcode == translation_opcode::INTERPRETED_FRAME_WITH_RETURN {
                    return_value_offset = DeoptTranslationIterator::NextOperand(iterator);
                    return_value_count = DeoptTranslationIterator::NextOperand(iterator);
                }
                if !trace_file.is_null() {
                    let mut name = SharedFunctionInfo::DebugNameCStr(shared_info.op_arrow());
                    let _name = rt::guard(&raw mut name);
                    PrintF__IO_FILE_ptr(trace_file, c"  reading input frame %s".as_ptr(), rt::va!(name.get()));
                    let arg_count = BytecodeArray::parameter_count(bytecode_array.op_arrow()) as i32;
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c" => bytecode_offset=%d, args=%d, height=%u, retval=%i(#%i); inputs:\n".as_ptr(),
                        rt::va!(bytecode_offset.ToInt(), arg_count, height, return_value_offset, return_value_count),
                    );
                }
                TranslatedFrame::UnoptimizedJSFrame(
                    ret,
                    bytecode_offset,
                    shared_info,
                    bytecode_array,
                    height,
                    return_value_offset,
                    return_value_count,
                );
                return;
            }
            translation_opcode::INLINED_EXTRA_ARGUMENTS => {
                let shared_info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).op_arrow(),
                        DeoptTranslationIterator::NextOperand(iterator),
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let height = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                let parameter_count = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                if !trace_file.is_null() {
                    let mut name = SharedFunctionInfo::DebugNameCStr(shared_info.op_arrow());
                    let _name_2 = rt::guard(&raw mut name);
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c"  reading inlined arguments frame %s".as_ptr(),
                        rt::va!(name.get()),
                    );
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c" => height=%u, parameter_count=%u; inputs:\n".as_ptr(),
                        rt::va!(height, parameter_count),
                    );
                }
                TranslatedFrame::InlinedExtraArguments(ret, shared_info, height, parameter_count);
                return;
            }
            translation_opcode::CONSTRUCT_CREATE_STUB_FRAME => {
                let shared_info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).op_arrow(),
                        DeoptTranslationIterator::NextOperand(iterator),
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let height = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                if !trace_file.is_null() {
                    let mut name = SharedFunctionInfo::DebugNameCStr(shared_info.op_arrow());
                    let _name_3 = rt::guard(&raw mut name);
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c"  reading construct create stub frame %s => height = %d; inputs:\n".as_ptr(),
                        rt::va!(name.get(), height),
                    );
                }
                TranslatedFrame::ConstructCreateStubFrame(ret, shared_info, height);
                return;
            }
            translation_opcode::CONSTRUCT_INVOKE_STUB_FRAME => {
                let shared_info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).op_arrow(),
                        DeoptTranslationIterator::NextOperand(iterator),
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                if !trace_file.is_null() {
                    let mut name = SharedFunctionInfo::DebugNameCStr(shared_info.op_arrow());
                    let _name_4 = rt::guard(&raw mut name);
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c"  reading construct invoke stub frame %s, inputs:\n".as_ptr(),
                        rt::va!(name.get()),
                    );
                }
                TranslatedFrame::ConstructInvokeStubFrame(ret, shared_info);
                return;
            }
            translation_opcode::BUILTIN_CONTINUATION_FRAME => {
                let bytecode_offset = BytecodeOffset::new(DeoptTranslationIterator::NextOperand(iterator));
                let shared_info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).op_arrow(),
                        DeoptTranslationIterator::NextOperand(iterator),
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let height = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                if !trace_file.is_null() {
                    let mut name = SharedFunctionInfo::DebugNameCStr(shared_info.op_arrow());
                    let _name_5 = rt::guard(&raw mut name);
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c"  reading builtin continuation frame %s".as_ptr(),
                        rt::va!(name.get()),
                    );
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c" => bytecode_offset=%d, height=%u; inputs:\n".as_ptr(),
                        rt::va!(bytecode_offset.ToInt(), height),
                    );
                }
                TranslatedFrame::BuiltinContinuationFrame(ret, bytecode_offset, shared_info, height);
                return;
            }
            translation_opcode::WASM_INLINED_INTO_JS_FRAME => {
                let bailout_id = BytecodeOffset::new(DeoptTranslationIterator::NextOperand(iterator));
                let shared_info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).op_arrow(),
                        DeoptTranslationIterator::NextOperand(iterator),
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let height = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                if !trace_file.is_null() {
                    let mut name = SharedFunctionInfo::DebugNameCStr(shared_info.op_arrow());
                    let _name_6 = rt::guard(&raw mut name);
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c"  reading Wasm inlined into JS frame %s".as_ptr(),
                        rt::va!(name.get()),
                    );
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c" => bailout_id=%d, height=%u ; inputs:\n".as_ptr(),
                        rt::va!(bailout_id.ToInt(), height),
                    );
                }
                TranslatedFrame::WasmInlinedIntoJSFrame(ret, bailout_id, shared_info, height);
                return;
            }
            translation_opcode::JS_TO_WASM_BUILTIN_CONTINUATION_FRAME => {
                let bailout_id = BytecodeOffset::new(DeoptTranslationIterator::NextOperand(iterator));
                let shared_info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).op_arrow(),
                        DeoptTranslationIterator::NextOperand(iterator),
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let height = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                let return_kind_code = DeoptTranslationIterator::NextOperand(iterator);
                let mut return_kind = __Cr_optional_15d95::<u8>::__Cr_new_7944d();
                if return_kind_code != kNoWasmReturnKind {
                    return_kind = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(return_kind_code as ValueKind);
                }
                if !trace_file.is_null() {
                    let mut name = SharedFunctionInfo::DebugNameCStr(shared_info.op_arrow());
                    let _name_7 = rt::guard(&raw mut name);
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c"  reading JS to Wasm builtin continuation frame %s".as_ptr(),
                        rt::va!(name.get()),
                    );
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c" => bailout_id=%d, height=%u return_type=%d; inputs:\n".as_ptr(),
                        rt::va!(
                            bailout_id.ToInt(),
                            height,
                            if return_kind.base.base.base.base.base.__Cr_has_value_const_bef97() {
                                *__Cr_optional_15d95::<u8>::__Cr_value_f7c19(&raw mut return_kind) as i32
                            } else {
                                -1i32
                            }
                        ),
                    );
                }
                TranslatedFrame::JSToWasmBuiltinContinuationFrame(ret, bailout_id, shared_info, height, return_kind);
                return;
            }
            translation_opcode::LIFTOFF_FRAME => {
                let bailout_id = BytecodeOffset::new(DeoptTranslationIterator::NextOperand(iterator));
                let height = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                let function_id = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                if !trace_file.is_null() {
                    PrintF__IO_FILE_ptr(trace_file, c"  reading input for liftoff frame".as_ptr(), rt::va!());
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c" => bailout_id=%d, height=%u, function_id=%u ; inputs:\n".as_ptr(),
                        rt::va!(bailout_id.ToInt(), height, function_id),
                    );
                }
                TranslatedFrame::LiftoffFrame(ret, bailout_id, height, function_id);
                return;
            }
            translation_opcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME => {
                let bytecode_offset = BytecodeOffset::new(DeoptTranslationIterator::NextOperand(iterator));
                let shared_info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).op_arrow(),
                        DeoptTranslationIterator::NextOperand(iterator),
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let height = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                if !trace_file.is_null() {
                    let mut name = SharedFunctionInfo::DebugNameCStr(shared_info.op_arrow());
                    let _name_8 = rt::guard(&raw mut name);
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c"  reading JavaScript builtin continuation frame %s".as_ptr(),
                        rt::va!(name.get()),
                    );
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c" => bytecode_offset=%d, height=%u; inputs:\n".as_ptr(),
                        rt::va!(bytecode_offset.ToInt(), height),
                    );
                }
                TranslatedFrame::JavaScriptBuiltinContinuationFrame(ret, bytecode_offset, shared_info, height);
                return;
            }
            translation_opcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME => {
                let bytecode_offset = BytecodeOffset::new(DeoptTranslationIterator::NextOperand(iterator));
                let shared_info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).op_arrow(),
                        DeoptTranslationIterator::NextOperand(iterator),
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let height = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                if !trace_file.is_null() {
                    let mut name = SharedFunctionInfo::DebugNameCStr(shared_info.op_arrow());
                    let _name_9 = rt::guard(&raw mut name);
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c"  reading JavaScript builtin continuation frame with catch %s".as_ptr(),
                        rt::va!(name.get()),
                    );
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c" => bytecode_offset=%d, height=%u; inputs:\n".as_ptr(),
                        rt::va!(bytecode_offset.ToInt(), height),
                    );
                }
                TranslatedFrame::JavaScriptBuiltinContinuationWithCatchFrame(ret, bytecode_offset, shared_info, height);
                return;
            }
            translation_opcode::UPDATE_FEEDBACK
            | translation_opcode::BEGIN_WITH_FEEDBACK
            | translation_opcode::BEGIN_WITHOUT_FEEDBACK
            | translation_opcode::DUPLICATED_OBJECT
            | translation_opcode::ARGUMENTS_ELEMENTS
            | translation_opcode::ARGUMENTS_LENGTH
            | translation_opcode::REST_LENGTH
            | translation_opcode::CAPTURED_OBJECT
            | translation_opcode::STRING_CONCAT
            | translation_opcode::REGISTER
            | translation_opcode::INT32_REGISTER
            | translation_opcode::INT64_REGISTER
            | translation_opcode::SIGNED_BIGINT64_REGISTER
            | translation_opcode::UNSIGNED_BIGINT64_REGISTER
            | translation_opcode::UINT32_REGISTER
            | translation_opcode::BOOL_REGISTER
            | translation_opcode::FLOAT_REGISTER
            | translation_opcode::DOUBLE_REGISTER
            | translation_opcode::HOLEY_DOUBLE_REGISTER
            | translation_opcode::SIMD128_REGISTER
            | translation_opcode::TAGGED_STACK_SLOT
            | translation_opcode::INT32_STACK_SLOT
            | translation_opcode::INT64_STACK_SLOT
            | translation_opcode::SIGNED_BIGINT64_STACK_SLOT
            | translation_opcode::UNSIGNED_BIGINT64_STACK_SLOT
            | translation_opcode::UINT32_STACK_SLOT
            | translation_opcode::BOOL_STACK_SLOT
            | translation_opcode::FLOAT_STACK_SLOT
            | translation_opcode::DOUBLE_STACK_SLOT
            | translation_opcode::SIMD128_STACK_SLOT
            | translation_opcode::HOLEY_DOUBLE_STACK_SLOT
            | translation_opcode::LITERAL
            | translation_opcode::DOUBLE_LITERAL
            | translation_opcode::HOLEY_DOUBLE_LITERAL
            | translation_opcode::OPTIMIZED_OUT
            | translation_opcode::MATCH_PREVIOUS_TRANSLATION => {}
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl TranslatedFrame {
    pub unsafe fn AdvanceIterator(iter: *mut *mut TranslatedValue) {
        let mut values_to_skip: i32 = 1;
        while values_to_skip > 0 {
            // Consume the current element.
            values_to_skip -= 1;
            // Add all the children.
            values_to_skip = values_to_skip.wrapping_add(TranslatedValue::GetChildrenCount(*iter));
            *iter = (*iter).add(1);
        }
    }
}

impl TranslatedState {
    /// Creates translated values for an arguments backing store, or the backing
    /// store for rest parameters depending on the given {type}. The TranslatedValue
    /// objects for the fields are not read from the
    /// DeoptimizationFrameTranslation::Iterator, but instead created on-the-fly
    /// based on dynamic information in the optimized frame.
    pub unsafe fn CreateArgumentsElementsTranslatedValues(
        this: *mut Self,
        frame_index: i32,
        input_frame_pointer: usize,
        type_: CreateArgumentsType,
        trace_file: *mut _IO_FILE,
    ) {
        let frame =
            <base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(&raw mut (*this).frames_, frame_index as usize);
        let length: u32 = if type_ == create_arguments_type::kRestParameter {
            if (*this).actual_argument_count_ > (*this).formal_parameter_count_ {
                (*this).actual_argument_count_.wrapping_sub((*this).formal_parameter_count_)
            } else {
                0
            }
        } else {
            (*this).actual_argument_count_
        };
        let object_index = vector_ObjectPosition::size(&raw const (*this).object_positions_) as i32;
        let value_index = <base_SmallVector_fb147<TranslatedValue, 8>>::size(&raw const (*frame).values_) as i32;
        if !trace_file.is_null() {
            PrintF__IO_FILE_ptr(
                trace_file,
                c"arguments elements object #%d (type = %d, length = %d)".as_ptr(),
                rt::va!(object_index, type_ as i32, length),
            );
        }
        vector_ObjectPosition::__Cr_push_back_T_780bf(
            &raw mut (*this).object_positions_,
            TranslatedState_ObjectPosition { frame_index_: frame_index, value_index_: value_index },
        );
        TranslatedFrame::Add(
            frame,
            &TranslatedValue::NewDeferredObject(
                this,
                (length as i32).wrapping_add(FixedArray::OffsetOfDataStart_FixedArray() / kTaggedSize),
                object_index,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
        TranslatedFrame::Add(
            frame,
            &TranslatedValue::NewTagged(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(roots.fixed_array_map().base.base.base),
            ),
        );
        TranslatedFrame::Add(frame, &TranslatedValue::NewUint32(this, length));
        let mut number_of_holes: u32 = 0;
        if type_ == create_arguments_type::kMappedArguments {
            // If the actual number of arguments is less than the number of formal
            // parameters, we have fewer holes to fill to not overshoot the length.
            number_of_holes = (*this).formal_parameter_count_.min(length);
        }
        for _ in 0..number_of_holes {
            TranslatedFrame::Add(
                frame,
                &TranslatedValue::NewTagged(
                    this,
                    Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
                ),
            );
        }
        let argc = length.wrapping_sub(number_of_holes);
        let mut start_index = number_of_holes;
        if type_ == create_arguments_type::kRestParameter {
            start_index = (*this).formal_parameter_count_;
        }
        for i in 0..argc {
            // Skip the receiver.
            let offset = i.wrapping_add(start_index).wrapping_add(1);
            let arguments_frame: usize = if offset > (*this).formal_parameter_count_ {
                (*this).stack_frame_pointer_
            } else {
                input_frame_pointer
            };
            let argument_slot = arguments_frame
                .wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp as usize)
                .wrapping_add(offset.wrapping_mul(kSystemPointerSize as u32) as usize);
            TranslatedFrame::Add(
                frame,
                &TranslatedValue::NewTagged(this, FullObjectSlot::new_usize(argument_slot).op_deref()),
            );
        }
    }

    /// We can't intermix stack decoding and allocations because the deoptimization
    /// infrastructure is not GC safe.
    /// Thus we build a temporary structure in malloced space.
    /// The TranslatedValue objects created correspond to the static translation
    /// instructions from the DeoptTranslationIterator, except for
    /// TranslationOpcode::ARGUMENTS_ELEMENTS, where the number and values of the
    /// FixedArray elements depend on dynamic information from the optimized frame.
    /// Returns the number of expected nested translations from the
    /// DeoptTranslationIterator.
    pub unsafe fn CreateNextTranslatedValue_0(
        this: *mut Self,
        frame_index: i32,
        iterator: *mut DeoptTranslationIterator,
        literal_array: *const DeoptimizationLiteralProvider,
        fp: usize,
        registers: *mut RegisterValues,
        trace_file: *mut _IO_FILE,
    ) -> i32 {
        rt::local!(converter, NameConverter);
        NameConverter::ctor(converter);
        let frame =
            <base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(&raw mut (*this).frames_, frame_index as usize);
        let value_index = <base_SmallVector_fb147<TranslatedValue, 8>>::size(&raw const (*frame).values_) as i32;
        let opcode = DeoptTranslationIterator::NextOpcode(iterator);
        match opcode {
            translation_opcode::BEGIN_WITH_FEEDBACK
            | translation_opcode::BEGIN_WITHOUT_FEEDBACK
            | translation_opcode::INTERPRETED_FRAME_WITH_RETURN
            | translation_opcode::INTERPRETED_FRAME_WITHOUT_RETURN
            | translation_opcode::INLINED_EXTRA_ARGUMENTS
            | translation_opcode::CONSTRUCT_CREATE_STUB_FRAME
            | translation_opcode::CONSTRUCT_INVOKE_STUB_FRAME
            | translation_opcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME
            | translation_opcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME
            | translation_opcode::BUILTIN_CONTINUATION_FRAME
            | translation_opcode::WASM_INLINED_INTO_JS_FRAME
            | translation_opcode::JS_TO_WASM_BUILTIN_CONTINUATION_FRAME
            | translation_opcode::LIFTOFF_FRAME
            | translation_opcode::UPDATE_FEEDBACK
            | translation_opcode::MATCH_PREVIOUS_TRANSLATION => {
                // Peeled off before getting here.
            }
            translation_opcode::DUPLICATED_OBJECT => {
                let object_id = DeoptTranslationIterator::NextOperand(iterator);
                vector_ObjectPosition::__Cr_push_back_T_7444b(
                    &raw mut (*this).object_positions_,
                    *vector_ObjectPosition::op_index(&raw mut (*this).object_positions_, object_id as usize),
                );
                let translated_value = TranslatedValue::NewDuplicateObject(this, object_id);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::ARGUMENTS_ELEMENTS => {
                let arguments_type = DeoptTranslationIterator::NextOperand(iterator) as CreateArgumentsType;
                Self::CreateArgumentsElementsTranslatedValues(this, frame_index, fp, arguments_type, trace_file);
                return 0;
            }
            translation_opcode::ARGUMENTS_LENGTH => {
                TranslatedFrame::Add(frame, &TranslatedValue::NewUint32(this, (*this).actual_argument_count_));
                return 0;
            }
            translation_opcode::REST_LENGTH => {
                let rest_length: u32 = if (*this).actual_argument_count_ > (*this).formal_parameter_count_ {
                    (*this).actual_argument_count_.wrapping_sub((*this).formal_parameter_count_)
                } else {
                    0
                };
                TranslatedFrame::Add(frame, &TranslatedValue::NewUint32(this, rest_length));
                return 0;
            }
            translation_opcode::CAPTURED_OBJECT => {
                let field_count = DeoptTranslationIterator::NextOperand(iterator);
                let object_index = vector_ObjectPosition::size(&raw const (*this).object_positions_) as i32;
                vector_ObjectPosition::__Cr_push_back_T_780bf(
                    &raw mut (*this).object_positions_,
                    TranslatedState_ObjectPosition { frame_index_: frame_index, value_index_: value_index },
                );
                let translated_value = TranslatedValue::NewDeferredObject(this, field_count, object_index);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::STRING_CONCAT => {
                let object_index = vector_ObjectPosition::size(&raw const (*this).object_positions_) as i32;
                vector_ObjectPosition::__Cr_push_back_T_780bf(
                    &raw mut (*this).object_positions_,
                    TranslatedState_ObjectPosition { frame_index_: frame_index, value_index_: value_index },
                );
                let translated_value = TranslatedValue::NewStringConcat(this, object_index);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetRegister(registers, input_reg as u32);
                let uncompressed_value = Self::DecompressIfNeeded(value);
                let translated_value = TranslatedValue::NewTagged(this, Tagged_Object::new_usize(uncompressed_value));
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::INT32_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetRegister(registers, input_reg as u32);
                let translated_value = TranslatedValue::NewInt32(this, value as i32);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::INT64_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetRegister(registers, input_reg as u32);
                let translated_value = TranslatedValue::NewInt64(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::SIGNED_BIGINT64_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetRegister(registers, input_reg as u32);
                let translated_value = TranslatedValue::NewInt64ToBigInt(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::UNSIGNED_BIGINT64_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetRegister(registers, input_reg as u32);
                let translated_value = TranslatedValue::NewUint64ToBigInt(this, value as usize);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::UINT32_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetRegister(registers, input_reg as u32);
                let translated_value = TranslatedValue::NewUint32(this, value as u32);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::BOOL_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetRegister(registers, input_reg as u32);
                let translated_value = TranslatedValue::NewBool(this, value as u32);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::FLOAT_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetFloatRegister(registers, input_reg as u32);
                let translated_value = TranslatedValue::NewFloat(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::DOUBLE_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetDoubleRegister(registers, input_reg as u32);
                let translated_value = TranslatedValue::NewDouble(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::HOLEY_DOUBLE_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetDoubleRegister(registers, input_reg as u32);
                let translated_value = TranslatedValue::NewHoleyDouble(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::SIMD128_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetSimd128Register(registers, input_reg as u32);
                let translated_value = TranslatedValue::NewSimd128(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::TAGGED_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = *(fp.wrapping_add(slot_offset as usize) as *mut isize);
                let uncompressed_value = Self::DecompressIfNeeded(value);
                let translated_value = TranslatedValue::NewTagged(this, Tagged_Object::new_usize(uncompressed_value));
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::INT32_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetUInt32Slot(fp, slot_offset);
                let translated_value = TranslatedValue::NewInt32(this, value as i32);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::INT64_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetUInt64Slot(fp, slot_offset);
                let translated_value = TranslatedValue::NewInt64(this, value as isize);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::SIGNED_BIGINT64_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetUInt64Slot(fp, slot_offset);
                let translated_value = TranslatedValue::NewInt64ToBigInt(this, value as isize);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::UNSIGNED_BIGINT64_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetUInt64Slot(fp, slot_offset);
                let translated_value = TranslatedValue::NewUint64ToBigInt(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::UINT32_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetUInt32Slot(fp, slot_offset);
                let translated_value = TranslatedValue::NewUint32(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::BOOL_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetUInt32Slot(fp, slot_offset);
                let translated_value = TranslatedValue::NewBool(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::FLOAT_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetFloatSlot(fp, slot_offset);
                let translated_value = TranslatedValue::NewFloat(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::DOUBLE_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetDoubleSlot(fp, slot_offset);
                let translated_value = TranslatedValue::NewDouble(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::SIMD128_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::getSimd128Slot(fp, slot_offset);
                let translated_value = TranslatedValue::NewSimd128(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::HOLEY_DOUBLE_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetDoubleSlot(fp, slot_offset);
                let translated_value = TranslatedValue::NewHoleyDouble(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::DOUBLE_LITERAL => {
                let low = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                let high = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                let value = Float64::FromBits(((high as usize) << 32) | low as usize);
                let translated_value = TranslatedValue::NewDouble(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::HOLEY_DOUBLE_LITERAL => {
                let low = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                let high = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                let value = Float64::FromBits(((high as usize) << 32) | low as usize);
                let translated_value = TranslatedValue::NewHoleyDouble(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::LITERAL => {
                let literal_index = DeoptTranslationIterator::NextOperand(iterator);
                let translated_value = DeoptimizationLiteralProvider::Get(literal_array, this, literal_index);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::OPTIMIZED_OUT => {
                let translated_value = TranslatedValue::NewTagged(
                    this,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).optimized_out().base.base.base,
                    ),
                );
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"We should never get here - unexpected deopt info.")
    }

    pub unsafe fn CreateNextTranslatedValue_1(
        this: *mut Self,
        frame_index: i32,
        iterator: *mut DeoptTranslationIterator,
        literal_array: *const DeoptimizationLiteralProvider,
        fp: usize,
        registers: *mut RegisterValues,
        trace_file: *mut _IO_FILE,
    ) -> i32 {
        rt::local!(converter, NameConverter);
        NameConverter::ctor(converter);
        let frame =
            <base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(&raw mut (*this).frames_, frame_index as usize);
        let value_index = <base_SmallVector_fb147<TranslatedValue, 8>>::size(&raw const (*frame).values_) as i32;
        let opcode = DeoptTranslationIterator::NextOpcode(iterator);
        match opcode {
            translation_opcode::BEGIN_WITH_FEEDBACK
            | translation_opcode::BEGIN_WITHOUT_FEEDBACK
            | translation_opcode::INTERPRETED_FRAME_WITH_RETURN
            | translation_opcode::INTERPRETED_FRAME_WITHOUT_RETURN
            | translation_opcode::INLINED_EXTRA_ARGUMENTS
            | translation_opcode::CONSTRUCT_CREATE_STUB_FRAME
            | translation_opcode::CONSTRUCT_INVOKE_STUB_FRAME
            | translation_opcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME
            | translation_opcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME
            | translation_opcode::BUILTIN_CONTINUATION_FRAME
            | translation_opcode::WASM_INLINED_INTO_JS_FRAME
            | translation_opcode::JS_TO_WASM_BUILTIN_CONTINUATION_FRAME
            | translation_opcode::LIFTOFF_FRAME
            | translation_opcode::UPDATE_FEEDBACK
            | translation_opcode::MATCH_PREVIOUS_TRANSLATION => {
                // Peeled off before getting here.
            }
            translation_opcode::DUPLICATED_OBJECT => {
                let object_id = DeoptTranslationIterator::NextOperand(iterator);
                PrintF__IO_FILE_ptr(trace_file, c"duplicated object #%d".as_ptr(), rt::va!(object_id));
                vector_ObjectPosition::__Cr_push_back_T_7444b(
                    &raw mut (*this).object_positions_,
                    *vector_ObjectPosition::op_index(&raw mut (*this).object_positions_, object_id as usize),
                );
                let translated_value = TranslatedValue::NewDuplicateObject(this, object_id);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::ARGUMENTS_ELEMENTS => {
                let arguments_type = DeoptTranslationIterator::NextOperand(iterator) as CreateArgumentsType;
                Self::CreateArgumentsElementsTranslatedValues(this, frame_index, fp, arguments_type, trace_file);
                return 0;
            }
            translation_opcode::ARGUMENTS_LENGTH => {
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"arguments length field (length = %d)".as_ptr(),
                    rt::va!((*this).actual_argument_count_),
                );
                TranslatedFrame::Add(frame, &TranslatedValue::NewUint32(this, (*this).actual_argument_count_));
                return 0;
            }
            translation_opcode::REST_LENGTH => {
                let rest_length: u32 = if (*this).actual_argument_count_ > (*this).formal_parameter_count_ {
                    (*this).actual_argument_count_.wrapping_sub((*this).formal_parameter_count_)
                } else {
                    0
                };
                PrintF__IO_FILE_ptr(trace_file, c"rest length field (length = %d)".as_ptr(), rt::va!(rest_length));
                TranslatedFrame::Add(frame, &TranslatedValue::NewUint32(this, rest_length));
                return 0;
            }
            translation_opcode::CAPTURED_OBJECT => {
                let field_count = DeoptTranslationIterator::NextOperand(iterator);
                let object_index = vector_ObjectPosition::size(&raw const (*this).object_positions_) as i32;
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"captured object #%d (length = %d)".as_ptr(),
                    rt::va!(object_index, field_count),
                );
                vector_ObjectPosition::__Cr_push_back_T_780bf(
                    &raw mut (*this).object_positions_,
                    TranslatedState_ObjectPosition { frame_index_: frame_index, value_index_: value_index },
                );
                let translated_value = TranslatedValue::NewDeferredObject(this, field_count, object_index);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::STRING_CONCAT => {
                let object_index = vector_ObjectPosition::size(&raw const (*this).object_positions_) as i32;
                PrintF__IO_FILE_ptr(trace_file, c"string concatenation #%d".as_ptr(), rt::va!(object_index));
                vector_ObjectPosition::__Cr_push_back_T_780bf(
                    &raw mut (*this).object_positions_,
                    TranslatedState_ObjectPosition { frame_index_: frame_index, value_index_: value_index },
                );
                let translated_value = TranslatedValue::NewStringConcat(this, object_index);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetRegister(registers, input_reg as u32);
                let uncompressed_value = Self::DecompressIfNeeded(value);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"0x%012lx ; %s ".as_ptr(),
                    rt::va!(uncompressed_value, NameConverter::NameOfCPURegister(converter, input_reg)),
                );
                ShortPrint__IO_FILE_ptr(Tagged_Object::new_usize(uncompressed_value), trace_file);
                let translated_value = TranslatedValue::NewTagged(this, Tagged_Object::new_usize(uncompressed_value));
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::INT32_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetRegister(registers, input_reg as u32);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%ld ; %s (int32)".as_ptr(),
                    rt::va!(value, NameConverter::NameOfCPURegister(converter, input_reg)),
                );
                let translated_value = TranslatedValue::NewInt32(this, value as i32);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::INT64_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetRegister(registers, input_reg as u32);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%ld ; %s (int64)".as_ptr(),
                    rt::va!(value, NameConverter::NameOfCPURegister(converter, input_reg)),
                );
                let translated_value = TranslatedValue::NewInt64(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::SIGNED_BIGINT64_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetRegister(registers, input_reg as u32);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%ld ; %s (signed bigint64)".as_ptr(),
                    rt::va!(value, NameConverter::NameOfCPURegister(converter, input_reg)),
                );
                let translated_value = TranslatedValue::NewInt64ToBigInt(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::UNSIGNED_BIGINT64_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetRegister(registers, input_reg as u32);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%ld ; %s (unsigned bigint64)".as_ptr(),
                    rt::va!(value, NameConverter::NameOfCPURegister(converter, input_reg)),
                );
                let translated_value = TranslatedValue::NewUint64ToBigInt(this, value as usize);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::UINT32_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetRegister(registers, input_reg as u32);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%lu ; %s (uint32)".as_ptr(),
                    rt::va!(value, NameConverter::NameOfCPURegister(converter, input_reg)),
                );
                let translated_value = TranslatedValue::NewUint32(this, value as u32);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::BOOL_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetRegister(registers, input_reg as u32);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%ld ; %s (bool)".as_ptr(),
                    rt::va!(value, NameConverter::NameOfCPURegister(converter, input_reg)),
                );
                let translated_value = TranslatedValue::NewBool(this, value as u32);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::FLOAT_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetFloatRegister(registers, input_reg as u32);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%e ; %s (float)".as_ptr(),
                    rt::va!(
                        Float32::get_scalar(&raw const value) as f64,
                        RegisterName_XMMRegister(RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(
                            input_reg as i8
                        ))
                    ),
                );
                let translated_value = TranslatedValue::NewFloat(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::DOUBLE_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetDoubleRegister(registers, input_reg as u32);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%e ; %s (double)".as_ptr(),
                    rt::va!(
                        Float64::get_scalar(&raw const value),
                        RegisterName_XMMRegister(RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(
                            input_reg as i8
                        ))
                    ),
                );
                let translated_value = TranslatedValue::NewDouble(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::HOLEY_DOUBLE_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetDoubleRegister(registers, input_reg as u32);
                if value.is_hole_nan() {
                    PrintF__IO_FILE_ptr(trace_file, c"the hole".as_ptr(), rt::va!());
                } else {
                    PrintF__IO_FILE_ptr(trace_file, c"%e".as_ptr(), rt::va!(Float64::get_scalar(&raw const value)));
                }
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c" ; %s (holey double)".as_ptr(),
                    rt::va!(RegisterName_XMMRegister(RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(
                        input_reg as i8
                    ))),
                );
                let translated_value = TranslatedValue::NewHoleyDouble(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::SIMD128_REGISTER => {
                let input_reg = DeoptTranslationIterator::NextOperandUnsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::NewInvalid(this);
                    TranslatedFrame::Add(frame, &raw const translated_value);
                    return TranslatedValue::GetChildrenCount(&raw const translated_value);
                }
                let value = RegisterValues::GetSimd128Register(registers, input_reg as u32);
                let mut val = Simd128::to_i8x16(&raw const value);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x ; %s (Simd128)"
                        .as_ptr(),
                    rt::va!(
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 0) as i32,
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 1) as i32,
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 2) as i32,
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 3) as i32,
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 4) as i32,
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 5) as i32,
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 6) as i32,
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 7) as i32,
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 8) as i32,
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 9) as i32,
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 10) as i32,
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 11) as i32,
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 12) as i32,
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 13) as i32,
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 14) as i32,
                        *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 15) as i32,
                        RegisterName_XMMRegister(RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(
                            input_reg as i8
                        ))
                    ),
                );
                let translated_value = TranslatedValue::NewSimd128(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::TAGGED_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = *(fp.wrapping_add(slot_offset as usize) as *mut isize);
                let uncompressed_value = Self::DecompressIfNeeded(value);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"0x%012lx ;  [fp %c %3d]  ".as_ptr(),
                    rt::va!(
                        uncompressed_value,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                ShortPrint__IO_FILE_ptr(Tagged_Object::new_usize(uncompressed_value), trace_file);
                let translated_value = TranslatedValue::NewTagged(this, Tagged_Object::new_usize(uncompressed_value));
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::INT32_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetUInt32Slot(fp, slot_offset);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%d ; (int32) [fp %c %3d] ".as_ptr(),
                    rt::va!(
                        value as i32,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::NewInt32(this, value as i32);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::INT64_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetUInt64Slot(fp, slot_offset);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%ld ; (int64) [fp %c %3d] ".as_ptr(),
                    rt::va!(
                        value as isize,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::NewInt64(this, value as isize);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::SIGNED_BIGINT64_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetUInt64Slot(fp, slot_offset);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%ld ; (signed bigint64) [fp %c %3d] ".as_ptr(),
                    rt::va!(
                        value as isize,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::NewInt64ToBigInt(this, value as isize);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::UNSIGNED_BIGINT64_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetUInt64Slot(fp, slot_offset);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%ld ; (unsigned bigint64) [fp %c %3d] ".as_ptr(),
                    rt::va!(
                        value as isize,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::NewUint64ToBigInt(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::UINT32_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetUInt32Slot(fp, slot_offset);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%u ; (uint32) [fp %c %3d] ".as_ptr(),
                    rt::va!(
                        value,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::NewUint32(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::BOOL_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetUInt32Slot(fp, slot_offset);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%u ; (bool) [fp %c %3d] ".as_ptr(),
                    rt::va!(
                        value,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::NewBool(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::FLOAT_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetFloatSlot(fp, slot_offset);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%e ; (float) [fp %c %3d] ".as_ptr(),
                    rt::va!(
                        Float32::get_scalar(&raw const value) as f64,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::NewFloat(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::DOUBLE_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetDoubleSlot(fp, slot_offset);
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c"%e ; (double) [fp %c %d] ".as_ptr(),
                    rt::va!(
                        Float64::get_scalar(&raw const value),
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::NewDouble(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::SIMD128_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::getSimd128Slot(fp, slot_offset);
                let mut val = Simd128::to_i8x16(&raw const value);
                PrintF__IO_FILE_ptr(trace_file, c"%02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x ; (Simd128) [fp %c %d]".as_ptr(), rt::va!(*__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 0) as i32, *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 1) as i32, *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 2) as i32, *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 3) as i32, *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 4) as i32, *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 5) as i32, *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 6) as i32, *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 7) as i32, *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 8) as i32, *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 9) as i32, *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 10) as i32, *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 11) as i32, *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 12) as i32, *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 13) as i32, *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 14) as i32, *__Cr_array_b7f31::<i8, 16>::op_index(&raw mut val, 15) as i32, if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32, slot_offset.wrapping_abs()));
                let translated_value = TranslatedValue::NewSimd128(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::HOLEY_DOUBLE_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(iterator));
                let value = Self::GetDoubleSlot(fp, slot_offset);
                if value.is_hole_nan() {
                    PrintF__IO_FILE_ptr(trace_file, c"the hole".as_ptr(), rt::va!());
                } else {
                    PrintF__IO_FILE_ptr(trace_file, c"%e".as_ptr(), rt::va!(Float64::get_scalar(&raw const value)));
                }
                PrintF__IO_FILE_ptr(
                    trace_file,
                    c" ; (holey double) [fp %c %d] ".as_ptr(),
                    rt::va!(if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32, slot_offset.wrapping_abs()),
                );
                let translated_value = TranslatedValue::NewHoleyDouble(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::DOUBLE_LITERAL => {
                let low = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                let high = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                let value = Float64::FromBits(((high as usize) << 32) | low as usize);
                if Float64::is_nan(&raw const value) {
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c"(double literal %e 0x%lx)".as_ptr(),
                        rt::va!(Float64::get_scalar(&raw const value), value.get_bits()),
                    );
                } else {
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c"(double literal %e)".as_ptr(),
                        rt::va!(Float64::get_scalar(&raw const value)),
                    );
                }
                let translated_value = TranslatedValue::NewDouble(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::HOLEY_DOUBLE_LITERAL => {
                let low = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                let high = DeoptTranslationIterator::NextOperandUnsigned(iterator);
                let value = Float64::FromBits(((high as usize) << 32) | low as usize);
                if value.is_hole_nan() {
                    PrintF__IO_FILE_ptr(trace_file, c"(holey double literal hole nan)".as_ptr(), rt::va!());
                } else if value.is_undefined_nan() {
                    PrintF__IO_FILE_ptr(trace_file, c"(holey double literal undefined nan)".as_ptr(), rt::va!());
                } else if Float64::is_nan(&raw const value) {
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c"(holey double literal %e 0x%lx)".as_ptr(),
                        rt::va!(Float64::get_scalar(&raw const value), value.get_bits()),
                    );
                } else {
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c"(holey double literal %e)".as_ptr(),
                        rt::va!(Float64::get_scalar(&raw const value)),
                    );
                }
                let translated_value = TranslatedValue::NewHoleyDouble(this, value);
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::LITERAL => {
                let literal_index = DeoptTranslationIterator::NextOperand(iterator);
                let translated_value = DeoptimizationLiteralProvider::Get(literal_array, this, literal_index);
                if TranslatedValue::kind(&raw const translated_value) == TranslatedValue::kTagged {
                    PrintF__IO_FILE_ptr(
                        trace_file,
                        c"0x%012lx ; (literal %2d) ".as_ptr(),
                        rt::va!(TranslatedValue::raw_literal(&raw const translated_value).base.ptr(), literal_index),
                    );
                    ShortPrint__IO_FILE_ptr(TranslatedValue::raw_literal(&raw const translated_value), trace_file);
                } else {
                    match TranslatedValue::kind(&raw const translated_value) {
                        TranslatedValue::kDouble => {
                            if Float64::is_nan(&TranslatedValue::double_value(&raw const translated_value)) {
                                PrintF__IO_FILE_ptr(
                                    trace_file,
                                    c"(wasm double literal %f 0x%lx)".as_ptr(),
                                    rt::va!(
                                        Float64::get_scalar(&TranslatedValue::double_value(
                                            &raw const translated_value
                                        )),
                                        TranslatedValue::double_value(&raw const translated_value).get_bits()
                                    ),
                                );
                            } else {
                                PrintF__IO_FILE_ptr(
                                    trace_file,
                                    c"(wasm double literal %f)".as_ptr(),
                                    rt::va!(Float64::get_scalar(&TranslatedValue::double_value(
                                        &raw const translated_value
                                    ))),
                                );
                            }
                        }
                        TranslatedValue::kFloat => {
                            if Float32::is_nan(&TranslatedValue::float_value(&raw const translated_value)) {
                                PrintF__IO_FILE_ptr(
                                    trace_file,
                                    c"(wasm float literal %f 0x%x)".as_ptr(),
                                    rt::va!(
                                        Float32::get_scalar(&TranslatedValue::float_value(&raw const translated_value))
                                            as f64,
                                        TranslatedValue::float_value(&raw const translated_value).get_bits()
                                    ),
                                );
                            } else {
                                PrintF__IO_FILE_ptr(
                                    trace_file,
                                    c"(wasm float literal %f)".as_ptr(),
                                    rt::va!(Float32::get_scalar(&TranslatedValue::float_value(
                                        &raw const translated_value
                                    )) as f64),
                                );
                            }
                        }
                        TranslatedValue::kInt64 => {
                            PrintF__IO_FILE_ptr(
                                trace_file,
                                c"(wasm int64 literal %ld)".as_ptr(),
                                rt::va!(TranslatedValue::int64_value(&raw const translated_value)),
                            );
                        }
                        TranslatedValue::kInt32 => {
                            PrintF__IO_FILE_ptr(
                                trace_file,
                                c"(wasm int32 literal %d)".as_ptr(),
                                rt::va!(TranslatedValue::int32_value(&raw const translated_value)),
                            );
                        }
                        _ => {
                            PrintF__IO_FILE_ptr(trace_file, c" (wasm literal) ".as_ptr(), rt::va!());
                        }
                    }
                }
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            translation_opcode::OPTIMIZED_OUT => {
                PrintF__IO_FILE_ptr(trace_file, c"(optimized out)".as_ptr(), rt::va!());
                let translated_value = TranslatedValue::NewTagged(
                    this,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).optimized_out().base.base.base,
                    ),
                );
                TranslatedFrame::Add(frame, &raw const translated_value);
                return TranslatedValue::GetChildrenCount(&raw const translated_value);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"We should never get here - unexpected deopt info.")
    }

    pub unsafe fn DecompressIfNeeded(value: isize) -> usize {
        // The 32-bit compressed values are supposed to be sign-extended on
        // loongarch64.
        // Retain the validation logic to handle potentially zero-extended
        // compressed values.
        if value as usize <= u32::MAX as usize {
            V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(value as u32)
        } else {
            value as usize
        }
    }

    /// Resolves one deopt translation value opcode to a raw Tagged<Object>,
    /// reading from the live frame if needed.  Only LITERAL and
    /// TAGGED_STACK_SLOT can be resolved cheaply; for any other opcode the
    /// iterator is left positioned just past the opcode and std::nullopt is
    /// returned so the caller can fall back to the full materialization path.
    pub unsafe fn TryResolveTaggedValue(
        it: *mut DeoptTranslationIterator,
        fp: usize,
        literals: internal_Tagged_c3d49<DeoptimizationLiteralArray>,
    ) -> __Cr_optional_15d95<Tagged_Object> {
        let opcode = DeoptTranslationIterator::NextOpcode(it);
        match opcode {
            translation_opcode::LITERAL => {
                let literal_index = DeoptTranslationIterator::NextOperand(it);
                __Cr_optional_15d95::<Tagged_Object>::__Cr_new_T_389_124fd(DeoptimizationLiteralArray::get(
                    literals.op_arrow(),
                    literal_index,
                ))
            }
            translation_opcode::TAGGED_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::StackSlotOffsetRelativeToFp(DeoptTranslationIterator::NextOperand(it));
                let value = *(fp.wrapping_add(slot_offset as usize) as *mut isize);
                __Cr_optional_15d95::<Tagged_Object>::__Cr_new_T_389_124fd(Tagged_Object::new_usize(
                    Self::DecompressIfNeeded(value),
                ))
            }
            _ => {
                // Any other encoding (unboxed numerics, register-resident values,
                // captured objects, etc.) requires the full TranslatedState path to
                // materialize. Caller should fall back.
                DeoptTranslationIterator::SkipOperands(it, TranslationOpcodeOperandCount(opcode));
                __Cr_optional_15d95::<Tagged_Object>::__Cr_new_nullopt_t_7c9c5(nullopt)
            }
        }
    }

    /// This constructor is for the purpose of merely inspecting an optimized
    /// frame. It is used by stack trace generation and various debugging features.
    pub unsafe fn ctor_JavaScriptFrame_ptr(this: *mut Self, frame: *const JavaScriptFrame) {
        (*this).purpose_ = Self::kFrameInspection;
        <base_SmallVector_fb147<TranslatedFrame, 3>>::ctor::<{ base_kInlineSize_c63ae }>(&raw mut (*this).frames_);
        (*this).isolate_ = std::ptr::null_mut::<Isolate>();
        (*this).stack_frame_pointer_ = kNullAddress;
        (*this).object_positions_ = vector_ObjectPosition::new();
        (*this).feedback_vector_handle_ = Handle::<FeedbackVector>::new();
        (*this).feedback_vector_ = <internal_Tagged_c3d49<FeedbackVector>>::new();
        (*this).feedback_slot_ = FeedbackSlot::new();
        let mut deopt_index = SafepointEntryBase::kNoDeoptIndex;
        let code = StackFrame::LookupCode(frame as *const StackFrame);
        let data =
            OptimizedJSFrame::GetDeoptimizationData(frame as *const OptimizedJSFrame, code, &raw mut deopt_index);
        rt::local!(it, DeoptimizationFrameTranslation_Iterator_);
        DeoptimizationFrameTranslation_Iterator_::ctor(
            it,
            DeoptimizationData::FrameTranslation(data.op_arrow()),
            DeoptimizationData::TranslationIndex(data.op_arrow(), deopt_index).value(),
        );
        let actual_argc: u32 = JavaScriptFrame::GetActualArgumentCount(frame);
        rt::local!(literals, DeoptimizationLiteralProvider);
        DeoptimizationLiteralProvider::ctor_Tagged_DeoptimizationLiteralArray(
            literals,
            DeoptimizationData::LiteralArray(data.op_arrow()),
        );
        let _literals = rt::guard(literals);
        // registers
        // trace file
        Self::Init(
            this,
            StackFrame::isolate(frame as *const StackFrame),
            StackFrame::fp(frame as *const StackFrame),
            StackFrame::fp(frame as *const StackFrame),
            it as *mut DeoptTranslationIterator,
            DeoptimizationData::ProtectedLiteralArray(data.op_arrow()),
            literals,
            std::ptr::null_mut::<RegisterValues>(),
            std::ptr::null_mut::<_IO_FILE>(),
            Code::parameter_count_without_receiver(code.op_arrow()) as u32,
            actual_argc,
        );
    }

    pub unsafe fn Init(
        this: *mut Self,
        isolate: *mut Isolate,
        input_frame_pointer: usize,
        stack_frame_pointer: usize,
        iterator: *mut DeoptTranslationIterator,
        protected_literal_array: internal_Tagged_c3d49<ProtectedFixedArray>,
        literal_array: *const DeoptimizationLiteralProvider,
        registers: *mut RegisterValues,
        trace_file: *mut _IO_FILE,
        formal_parameter_count: u32,
        actual_argument_count: u32,
    ) {
        (*this).stack_frame_pointer_ = stack_frame_pointer;
        (*this).formal_parameter_count_ = formal_parameter_count;
        (*this).actual_argument_count_ = actual_argument_count;
        (*this).isolate_ = isolate;
        // Read out the 'header' translation.
        let opcode = DeoptTranslationIterator::NextOpcode(iterator);
        rt::check!(TranslationOpcodeIsBegin(opcode), V8_Fatal, c"TranslationOpcodeIsBegin(opcode)");
        DeoptTranslationIterator::NextOperand(iterator); // Skip the lookback distance.
        let count = DeoptTranslationIterator::NextOperand(iterator);
        <base_SmallVector_fb147<TranslatedFrame, 3>>::base_reserve_usize_ea7f2(
            &raw mut (*this).frames_,
            count as usize,
        );
        DeoptTranslationIterator::NextOperand(iterator); // Drop JS frames count.
        if opcode == translation_opcode::BEGIN_WITH_FEEDBACK {
            Self::ReadUpdateFeedback(
                this,
                iterator,
                DeoptimizationLiteralProvider::get_on_heap_literals(literal_array),
                trace_file,
            );
        }
        let mut nested_counts = stack_i32::new();
        let _nested_counts = rt::guard(&raw mut nested_counts);
        // Read the frames
        for frame_index in 0..count {
            // Read the frame descriptor.
            {
                rt::temp!(t_1, TranslatedFrame);
                Self::CreateNextTranslatedFrame(
                    t_1.p(),
                    this,
                    iterator,
                    protected_literal_array,
                    literal_array,
                    input_frame_pointer,
                    trace_file,
                );
                <base_SmallVector_fb147<TranslatedFrame, 3>>::push_back_TranslatedFrame(
                    &raw mut (*this).frames_,
                    t_1.live(),
                );
            }
            let frame = <base_SmallVector_fb147<TranslatedFrame, 3>>::back(&raw mut (*this).frames_);
            // Read the values.
            let mut values_to_process = TranslatedFrame::GetValueCount(frame);
            while values_to_process > 0 || !stack_i32::__Cr_empty_const_a3607(&raw const nested_counts) {
                if !trace_file.is_null() {
                    if stack_i32::__Cr_empty_const_a3607(&raw const nested_counts) {
                        // For top level values, print the value number.
                        PrintF__IO_FILE_ptr(
                            trace_file,
                            c"    %3i: ".as_ptr(),
                            rt::va!(TranslatedFrame::GetValueCount(frame).wrapping_sub(values_to_process)),
                        );
                    } else {
                        // Take care of indenting for nested values.
                        PrintF__IO_FILE_ptr(trace_file, c"         ".as_ptr(), rt::va!());
                        let mut j: usize = 0;
                        while j < stack_i32::__Cr_size_const_63596(&raw const nested_counts) {
                            PrintF__IO_FILE_ptr(trace_file, c"  ".as_ptr(), rt::va!());
                            j += 1;
                        }
                    }
                }
                let nested_count: i32 = if !trace_file.is_null() {
                    Self::CreateNextTranslatedValue_1(
                        this,
                        frame_index,
                        iterator,
                        literal_array,
                        input_frame_pointer,
                        registers,
                        trace_file,
                    )
                } else {
                    Self::CreateNextTranslatedValue_0(
                        this,
                        frame_index,
                        iterator,
                        literal_array,
                        input_frame_pointer,
                        registers,
                        trace_file,
                    )
                };
                if !trace_file.is_null() {
                    PrintF__IO_FILE_ptr(trace_file, c"\n".as_ptr(), rt::va!());
                }
                // Update the value count and resolve the nesting.
                values_to_process = values_to_process.wrapping_sub(1);
                if nested_count > 0 {
                    stack_i32::__Cr_push_T_a53f5::<128>(&raw mut nested_counts, &raw const values_to_process);
                    values_to_process = nested_count;
                } else {
                    while values_to_process == 0 && !stack_i32::__Cr_empty_const_a3607(&raw const nested_counts) {
                        values_to_process = *stack_i32::__Cr_top_f4e57::<128>(&raw mut nested_counts);
                        stack_i32::__Cr_pop_60571::<128>(&raw mut nested_counts);
                    }
                }
            }
        }
        rt::check!(
            !DeoptTranslationIterator::HasNextOpcode(iterator)
                || TranslationOpcodeIsBegin(DeoptTranslationIterator::NextOpcode(iterator)),
            V8_Fatal,
            c"!iterator->HasNextOpcode() || TranslationOpcodeIsBegin(iterator->NextOpcode())"
        );
    }

    pub unsafe fn Prepare(this: *mut Self, stack_frame_pointer: usize) {
        for frame in rt::each(
            <base_SmallVector_fb147<TranslatedFrame, 3>>::begin(&raw mut (*this).frames_),
            <base_SmallVector_fb147<TranslatedFrame, 3>>::end(&raw mut (*this).frames_),
        ) {
            TranslatedFrame::Handlify(frame, Self::isolate(this));
        }
        if !(*this).feedback_vector_.base.is_null() {
            (*this).feedback_vector_handle_ =
                internal_handle_T_Isolate_ptr_72_3c72b::<FeedbackVector>((*this).feedback_vector_, Self::isolate(this));
            (*this).feedback_vector_ = <internal_Tagged_c3d49<FeedbackVector>>::new();
        }
        (*this).stack_frame_pointer_ = stack_frame_pointer;
        Self::UpdateFromPreviouslyMaterializedObjects(this);
    }

    pub unsafe fn GetValueByObjectIndex(this: *mut Self, object_index: i32) -> *mut TranslatedValue {
        let _cmp = CmpLTImpl_usize_usize(
            object_index as usize,
            vector_ObjectPosition::size(&raw const (*this).object_positions_),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<size_t>(object_index) < object_positions_.size()");
        let pos = *vector_ObjectPosition::op_index(&raw mut (*this).object_positions_, object_index as usize);
        <base_SmallVector_fb147<TranslatedValue, 8>>::op_index(
            &raw mut (*<base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(
                &raw mut (*this).frames_,
                pos.frame_index_ as usize,
            ))
            .values_,
            pos.value_index_ as usize,
        )
    }

    pub unsafe fn ResolveStringConcat(this: *mut Self, slot: *mut TranslatedValue) -> Handle<HeapObject> {
        if TranslatedValue::materialization_state(slot) == TranslatedValue::kFinished {
            return TranslatedValue::storage(slot);
        }
        let _cmp =
            base_CmpEQImpl_T_T_424_3247d(TranslatedValue::kUninitialized, TranslatedValue::materialization_state(slot));
        rt::check!(_cmp, V8_Fatal, c"TranslatedValue::kUninitialized == slot->materialization_state()");
        let index = TranslatedValue::object_index(slot);
        let pos = *vector_ObjectPosition::op_index(&raw mut (*this).object_positions_, index as usize);
        let mut value_index = pos.value_index_;
        let frame =
            <base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(&raw mut (*this).frames_, pos.frame_index_ as usize);
        let _cmp = base_CmpEQImpl_T_T_424_ff5e1::<TranslatedValue>(
            slot,
            <base_SmallVector_fb147<TranslatedValue, 8>>::op_index(&raw mut (*frame).values_, value_index as usize),
        );
        rt::check!(_cmp, V8_Fatal, c"slot == &(frame->values_[value_index])");
        // TODO(dmercadier): try to avoid the recursive GetValue call.
        value_index = value_index.wrapping_add(1);
        let left_slot =
            <base_SmallVector_fb147<TranslatedValue, 8>>::op_index(&raw mut (*frame).values_, value_index as usize);
        let left = TranslatedValue::GetValue(left_slot);
        // Skipping the left input that we've just processed. Note that we can't just
        // do `value_index++`, because the left input could itself be a dematerialized
        // string concatenation, in which case it will occupy multiple slots.
        Self::SkipSlots(this, 1, frame, &raw mut value_index);
        let right_slot =
            <base_SmallVector_fb147<TranslatedValue, 8>>::op_index(&raw mut (*frame).values_, value_index as usize);
        let right = TranslatedValue::GetValue(right_slot);
        let result = FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>, internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(left, SourceLocation::CurrentIfDebug()), internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(right, SourceLocation::CurrentIfDebug()), allocation_type::kYoung).ToHandleChecked();
        TranslatedValue::set_initialized_storage(slot, Handle::<HeapObject>::new_T_172::<String_>(result));
        Handle::<HeapObject>::new_T_172::<String_>(result)
    }

    pub unsafe fn InitializeObjectAt(this: *mut Self, mut slot: *mut TranslatedValue) -> Handle<HeapObject> {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        slot = Self::ResolveCapturedObject(this, slot);
        if TranslatedValue::materialization_state(slot) != TranslatedValue::kFinished {
            let mut worklist = stack_i32::new();
            let _worklist = rt::guard(&raw mut worklist);
            stack_i32::__Cr_push_T_13e19::<128>(&raw mut worklist, &mut TranslatedValue::object_index(slot));
            TranslatedValue::mark_finished(slot);
            while !stack_i32::__Cr_empty_const_a3607(&raw const worklist) {
                let index = *stack_i32::__Cr_top_f4e57::<128>(&raw mut worklist);
                stack_i32::__Cr_pop_60571::<128>(&raw mut worklist);
                Self::InitializeCapturedObjectAt(this, index, &raw mut worklist, &raw const no_gc);
            }
        }
        TranslatedValue::storage(slot)
    }

    pub unsafe fn InitializeCapturedObjectAt(
        this: *mut Self,
        object_index: i32,
        worklist: *mut stack_i32,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        let _cmp = CmpLTImpl_usize_usize(
            object_index as usize,
            vector_ObjectPosition::size(&raw const (*this).object_positions_),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<size_t>(object_index) < object_positions_.size()");
        let pos = *vector_ObjectPosition::op_index(&raw mut (*this).object_positions_, object_index as usize);
        let mut value_index = pos.value_index_;
        let frame =
            <base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(&raw mut (*this).frames_, pos.frame_index_ as usize);
        let slot =
            <base_SmallVector_fb147<TranslatedValue, 8>>::op_index(&raw mut (*frame).values_, value_index as usize);
        value_index = value_index.wrapping_add(1);
        // Note that we cannot reach this point with kCapturedStringConcats slots,
        // since they have been already finalized in EnsureObjectAllocatedAt and
        // EnsureCapturedObjectAllocatedAt.
        let _cmp =
            base_CmpEQImpl_T_T_424_3247d(TranslatedValue::kFinished, TranslatedValue::materialization_state(slot));
        rt::check!(_cmp, V8_Fatal, c"TranslatedValue::kFinished == slot->materialization_state()");
        rt::check!(TranslatedValue::IsCapturedObject(slot), V8_Fatal, c"slot->IsCapturedObject()");
        // Ensure all fields are initialized.
        let mut children_init_index = value_index;
        let mut i: i32 = 0;
        while i < TranslatedValue::GetChildrenCount(slot) {
            // If the field is an object that has not been initialized yet, queue it
            // for initialization (and mark it as such).
            let mut child_slot = TranslatedFrame::ValueAt(frame, children_init_index);
            if TranslatedValue::IsCapturedObject(child_slot)
                || TranslatedValue::kind(child_slot) == TranslatedValue::kDuplicatedObject
            {
                child_slot = Self::ResolveCapturedObject(this, child_slot);
                if TranslatedValue::materialization_state(child_slot) != TranslatedValue::kFinished {
                    let _cmp = base_CmpEQImpl_T_T_424_3247d(
                        TranslatedValue::kAllocated,
                        TranslatedValue::materialization_state(child_slot),
                    );
                    rt::check!(_cmp, V8_Fatal, c"TranslatedValue::kAllocated == child_slot->materialization_state()");
                    stack_i32::__Cr_push_T_13e19::<128>(worklist, &mut TranslatedValue::object_index(child_slot));
                    TranslatedValue::mark_finished(child_slot);
                }
            }
            Self::SkipSlots(this, 1, frame, &raw mut children_init_index);
            i += 1;
        }
        // Read the map.
        // The map should never be materialized, so let us check we already have
        // an existing object here.
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            TranslatedValue::kind(<base_SmallVector_fb147<TranslatedValue, 8>>::op_index(
                &raw mut (*frame).values_,
                value_index as usize,
            )),
            TranslatedValue::kTagged,
        );
        rt::check!(_cmp, V8_Fatal, c"frame->values_[value_index].kind() == TranslatedValue::kTagged");
        let map = internal_Cast_T_SourceLocation_520_d4b93::<Object, Map>(
            TranslatedValue::GetValue(<base_SmallVector_fb147<TranslatedValue, 8>>::op_index(
                &raw mut (*frame).values_,
                value_index as usize,
            )),
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(IsMap_Tagged_HeapObject(map.internal_op_deref_const_a21ff().base), V8_Fatal, c"IsMap(*map)");
        value_index = value_index.wrapping_add(1);
        // Handle the special cases.
        match Map::instance_type(map.internal_op_arrow_const_e867b().op_arrow()) {
            instance_types::HEAP_NUMBER_TYPE
            | instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE
            | instance_types::FIXED_DOUBLE_ARRAY_TYPE => return,
            instance_types::AWAIT_CONTEXT_TYPE
            | instance_types::BLOCK_CONTEXT_TYPE
            | instance_types::CATCH_CONTEXT_TYPE
            | instance_types::DEBUG_EVALUATE_CONTEXT_TYPE
            | instance_types::EVAL_CONTEXT_TYPE
            | instance_types::FUNCTION_CONTEXT_TYPE
            | instance_types::MODULE_CONTEXT_TYPE
            | instance_types::NATIVE_CONTEXT_TYPE
            | instance_types::SCRIPT_CONTEXT_TYPE
            | instance_types::WITH_CONTEXT_TYPE
            | instance_types::PROPERTY_ARRAY_TYPE => {
                let kAlreadyInitializedSlots: i32 = 2;
                Self::InitializeFirstHeaderField(this, frame, &raw mut value_index, slot, false, no_gc);
                Self::InitializeObjectWithTaggedFieldsAt(
                    this,
                    frame,
                    &raw mut value_index,
                    slot,
                    DirectHandle::<Map>::internal_new_T_674_f08ef(map),
                    no_gc,
                    kAlreadyInitializedSlots,
                );
            }
            instance_types::FIXED_ARRAY_TYPE
            | instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE
            | instance_types::HASH_TABLE_TYPE
            | instance_types::ORDERED_HASH_MAP_TYPE
            | instance_types::ORDERED_HASH_SET_TYPE
            | instance_types::NAME_DICTIONARY_TYPE
            | instance_types::GLOBAL_DICTIONARY_TYPE
            | instance_types::NUMBER_DICTIONARY_TYPE
            | instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE
            | instance_types::SCRIPT_CONTEXT_TABLE_TYPE
            | instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE => {
                let kFixedArrayHeaderFields: i32 = 2;
                const { assert!(FixedArrayBase::kHeaderSize == (2 * kTaggedSize) as u32) };
                Self::InitializeFirstHeaderField(this, frame, &raw mut value_index, slot, true, no_gc);
                Self::InitializeObjectWithTaggedFieldsAt(
                    this,
                    frame,
                    &raw mut value_index,
                    slot,
                    DirectHandle::<Map>::internal_new_T_674_f08ef(map),
                    no_gc,
                    kFixedArrayHeaderFields,
                );
            }
            _ => {
                rt::check!(IsJSObjectMap(map.internal_op_deref_const_a21ff()), V8_Fatal, c"IsJSObjectMap(*map)");
                Self::InitializeJSObjectAt(
                    this,
                    frame,
                    &raw mut value_index,
                    slot,
                    DirectHandle::<Map>::internal_new_T_674_f08ef(map),
                    no_gc,
                );
            }
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(value_index, children_init_index);
        rt::check!(_cmp, V8_Fatal, c"value_index == children_init_index");
    }

    pub unsafe fn EnsureObjectAllocatedAt(this: *mut Self, mut slot: *mut TranslatedValue) {
        slot = Self::ResolveCapturedObject(this, slot);
        if TranslatedValue::kind(slot) == TranslatedValue::kCapturedStringConcat {
            Self::ResolveStringConcat(this, slot);
            return;
        }
        if TranslatedValue::materialization_state(slot) == TranslatedValue::kUninitialized {
            let mut worklist = stack_i32::new();
            let _worklist = rt::guard(&raw mut worklist);
            stack_i32::__Cr_push_T_13e19::<128>(&raw mut worklist, &mut TranslatedValue::object_index(slot));
            TranslatedValue::mark_allocated(slot);
            while !stack_i32::__Cr_empty_const_a3607(&raw const worklist) {
                let index = *stack_i32::__Cr_top_f4e57::<128>(&raw mut worklist);
                stack_i32::__Cr_pop_60571::<128>(&raw mut worklist);
                Self::EnsureCapturedObjectAllocatedAt(this, index, &raw mut worklist);
            }
        }
    }
}

impl TranslatedValue {
    /// Convenience wrapper around GetRawValue (checked).
    pub unsafe fn GetSmiValue(this: *const Self) -> i32 {
        let value = Self::GetRawValue(this);
        rt::check!(IsSmi_Tagged_Object(value), V8_Fatal, c"IsSmi(value)");
        Cast_Smi_Object_Tagged(value, SourceLocation::CurrentIfDebug()).value()
    }
}

impl TranslatedState {
    pub unsafe fn MaterializeFixedDoubleArray(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
        slot: *mut TranslatedValue,
        map: DirectHandle<Map>,
    ) {
        let _cmp = CmpGEImpl_i32_i32(TranslatedValue::GetChildrenCount(slot), 2);
        rt::check!(_cmp, V8_Fatal, c"slot->GetChildrenCount() >= 2");
        let length = checked_cast_u32_CheckOnFailure_i32(TranslatedValue::GetSmiValue(<base_SmallVector_fb147<
            TranslatedValue,
            8,
        >>::op_index(
            &raw mut (*frame).values_,
            *value_index as usize,
        )));
        let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(length, TranslatedValue::GetChildrenCount(slot).wrapping_sub(2));
        rt::check!(_cmp, V8_Fatal, c"length == slot->GetChildrenCount() - 2");
        *value_index = (*value_index).wrapping_add(1);
        let array = internal_Cast_T_SourceLocation_520_d4b93::<FixedArrayBase, FixedDoubleArray>(
            FactoryBase::<Factory>::internal_NewFixedDoubleArray_u32_AllocationType_461a8(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                length,
                allocation_type::kYoung,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let _cmp = CmpGTImpl_u32_i32(length, 0);
        rt::check!(_cmp, V8_Fatal, c"length > 0");
        for i in 0..length {
            rt::check!(
                !TranslatedValue::IsCapturedObject(<base_SmallVector_fb147<TranslatedValue, 8>>::op_index(
                    &raw mut (*frame).values_,
                    *value_index as usize
                )),
                V8_Fatal,
                c"!frame->values_[*value_index].IsCapturedObject()"
            );
            let value = TranslatedValue::GetDoubleValue(<base_SmallVector_fb147<TranslatedValue, 8>>::op_index(
                &raw mut (*frame).values_,
                *value_index as usize,
            ));
            FixedDoubleArray::set_raw(array.internal_op_arrow_const_e867b().op_arrow(), i, value);
            *value_index = (*value_index).wrapping_add(1);
        }
        TranslatedValue::set_storage(slot, Handle::<HeapObject>::new_T_172::<FixedDoubleArray>(array));
    }

    pub unsafe fn MaterializeHeapNumber(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
        slot: *mut TranslatedValue,
    ) {
        rt::check!(
            !TranslatedValue::IsCapturedObject(<base_SmallVector_fb147<TranslatedValue, 8>>::op_index(
                &raw mut (*frame).values_,
                *value_index as usize
            )),
            V8_Fatal,
            c"!frame->values_[*value_index].IsCapturedObject()"
        );
        let mut value = TranslatedValue::GetDoubleValue(<base_SmallVector_fb147<TranslatedValue, 8>>::op_index(
            &raw mut (*frame).values_,
            *value_index as usize,
        ));
        if Float64::is_nan(&raw const value) {
            value = Float64::quiet_nan();
        }
        let box_ = FactoryBase::<Factory>::NewHeapNumber::<0>(
            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            Float64::get_scalar(&raw const value),
        );
        *value_index = (*value_index).wrapping_add(1);
        TranslatedValue::set_storage(slot, Handle::<HeapObject>::new_T_172::<HeapNumber>(box_));
    }

    pub unsafe fn MaterializeUninitializedHeapNumber(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
        slot: *mut TranslatedValue,
    ) {
        rt::check!(
            !TranslatedValue::IsCapturedObject(<base_SmallVector_fb147<TranslatedValue, 8>>::op_index(
                &raw mut (*frame).values_,
                *value_index as usize
            )),
            V8_Fatal,
            c"!frame->values_[*value_index].IsCapturedObject()"
        );
        DirectHandle::<Object>::internal_new_T_674_f08ef(TranslatedValue::GetValue(<base_SmallVector_fb147<
            TranslatedValue,
            8,
        >>::op_index(
            &raw mut (*frame).values_,
            *value_index as usize,
        )));
        let box_ = Handle::<HeapObject>::new_T_172::<UninitializedHeapNumber>(
            FactoryBase::<Factory>::NewUninitializedHeapNumber_0(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        );
        *value_index = (*value_index).wrapping_add(1);
        TranslatedValue::set_storage(slot, box_);
    }
}

pub type StorageKind = u8;
pub const kStoreTagged: StorageKind = 0;
pub const kStoreHeapObject: StorageKind = 1;

impl TranslatedState {
    pub unsafe fn SkipSlots(
        this: *mut Self,
        mut slots_to_skip: i32,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
    ) {
        while slots_to_skip > 0 {
            let slot = <base_SmallVector_fb147<TranslatedValue, 8>>::op_index(
                &raw mut (*frame).values_,
                *value_index as usize,
            );
            *value_index = (*value_index).wrapping_add(1);
            slots_to_skip -= 1;
            if TranslatedValue::IsCapturedObject(slot)
                || TranslatedValue::kind(slot) == TranslatedValue::kCapturedStringConcat
            {
                slots_to_skip = slots_to_skip.wrapping_add(TranslatedValue::GetChildrenCount(slot));
            }
        }
    }

    pub unsafe fn EnsureCapturedObjectAllocatedAt(this: *mut Self, object_index: i32, worklist: *mut stack_i32) {
        let _cmp = CmpLTImpl_usize_usize(
            object_index as usize,
            vector_ObjectPosition::size(&raw const (*this).object_positions_),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<size_t>(object_index) < object_positions_.size()");
        let pos = *vector_ObjectPosition::op_index(&raw mut (*this).object_positions_, object_index as usize);
        let mut value_index = pos.value_index_;
        let frame =
            <base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(&raw mut (*this).frames_, pos.frame_index_ as usize);
        let slot =
            <base_SmallVector_fb147<TranslatedValue, 8>>::op_index(&raw mut (*frame).values_, value_index as usize);
        value_index = value_index.wrapping_add(1);
        let _cmp =
            base_CmpEQImpl_T_T_424_3247d(TranslatedValue::kAllocated, TranslatedValue::materialization_state(slot));
        rt::check!(_cmp, V8_Fatal, c"TranslatedValue::kAllocated == slot->materialization_state()");
        rt::check!(TranslatedValue::IsCapturedObject(slot), V8_Fatal, c"slot->IsCapturedObject()");
        // Read the map.
        // The map should never be materialized, so let us check we already have
        // an existing object here.
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            TranslatedValue::kind(<base_SmallVector_fb147<TranslatedValue, 8>>::op_index(
                &raw mut (*frame).values_,
                value_index as usize,
            )),
            TranslatedValue::kTagged,
        );
        rt::check!(_cmp, V8_Fatal, c"frame->values_[value_index].kind() == TranslatedValue::kTagged");
        let map = internal_Cast_T_SourceLocation_520_d4b93::<Object, Map>(
            TranslatedValue::GetValue(<base_SmallVector_fb147<TranslatedValue, 8>>::op_index(
                &raw mut (*frame).values_,
                value_index as usize,
            )),
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(IsMap_Tagged_HeapObject(map.internal_op_deref_const_a21ff().base), V8_Fatal, c"IsMap(*map)");
        value_index = value_index.wrapping_add(1);
        // Handle the special cases.
        match Map::instance_type(map.internal_op_arrow_const_e867b().op_arrow()) {
            instance_types::FIXED_DOUBLE_ARRAY_TYPE => {
                // Materialize (i.e. allocate&initialize) the array and return since
                // there is no need to process the children.
                Self::MaterializeFixedDoubleArray(
                    this,
                    frame,
                    &raw mut value_index,
                    slot,
                    DirectHandle::<Map>::internal_new_T_674_f08ef(map),
                );
            }
            instance_types::HEAP_NUMBER_TYPE => {
                // Materialize (i.e. allocate&initialize) the heap number and return.
                // There is no need to process the children.
                Self::MaterializeHeapNumber(this, frame, &raw mut value_index, slot);
            }
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => {
                // Materialize (i.e. allocate&initialize) the uninitialized heap number
                // and return.
                // There is no need to process the children.
                Self::MaterializeUninitializedHeapNumber(this, frame, &raw mut value_index, slot);
            }
            instance_types::FIXED_ARRAY_TYPE
            | instance_types::SCRIPT_CONTEXT_TABLE_TYPE
            | instance_types::AWAIT_CONTEXT_TYPE
            | instance_types::BLOCK_CONTEXT_TYPE
            | instance_types::CATCH_CONTEXT_TYPE
            | instance_types::DEBUG_EVALUATE_CONTEXT_TYPE
            | instance_types::EVAL_CONTEXT_TYPE
            | instance_types::FUNCTION_CONTEXT_TYPE
            | instance_types::MODULE_CONTEXT_TYPE
            | instance_types::NATIVE_CONTEXT_TYPE
            | instance_types::SCRIPT_CONTEXT_TYPE
            | instance_types::WITH_CONTEXT_TYPE
            | instance_types::HASH_TABLE_TYPE
            | instance_types::ORDERED_HASH_MAP_TYPE
            | instance_types::ORDERED_HASH_SET_TYPE
            | instance_types::NAME_DICTIONARY_TYPE
            | instance_types::GLOBAL_DICTIONARY_TYPE
            | instance_types::NUMBER_DICTIONARY_TYPE
            | instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => {
                // Check we have the right size.
                let array_length =
                    checked_cast_u32_CheckOnFailure_i32(TranslatedValue::GetSmiValue(<base_SmallVector_fb147<
                        TranslatedValue,
                        8,
                    >>::op_index(
                        &raw mut (*frame).values_,
                        value_index as usize,
                    )));
                let instance_size =
                    <TaggedArrayBase<FixedArray, Object>>::internal_SizeFor_i32_c090c(array_length as i32);
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    instance_size,
                    TranslatedValue::GetChildrenCount(slot).wrapping_mul(kTaggedSize),
                );
                rt::check!(_cmp, V8_Fatal, c"instance_size == slot->GetChildrenCount() * kTaggedSize");
                // Canonicalize empty fixed array.
                if map.internal_op_deref_const_a21ff().base.base.op_eq::<1>(
                    HeapObject::map(
                        ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).empty_fixed_array().base.op_arrow()
                            as *const HeapObject,
                    )
                    .base
                    .base,
                ) && array_length == 0
                {
                    TranslatedValue::set_storage(
                        slot,
                        Handle::<HeapObject>::new_T_172::<FixedArray>(
                            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(Isolate::factory(Self::isolate(
                                this,
                            ))
                                as *mut FactoryBase<Factory>),
                        ),
                    );
                } else {
                    TranslatedValue::set_storage(
                        slot,
                        Handle::<HeapObject>::new_T_172::<ByteArray>(Self::AllocateStorageFor(this, slot)),
                    );
                }
                // Make sure all the remaining children (after the map) are allocated.
                Self::EnsureChildrenAllocated(
                    this,
                    TranslatedValue::GetChildrenCount(slot).wrapping_sub(1),
                    frame,
                    &raw mut value_index,
                    worklist,
                );
            }
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE => {
                // Verify that the arguments size is correct.
                let args_length =
                    checked_cast_u32_CheckOnFailure_i32(TranslatedValue::GetSmiValue(<base_SmallVector_fb147<
                        TranslatedValue,
                        8,
                    >>::op_index(
                        &raw mut (*frame).values_,
                        value_index as usize,
                    )));
                let args_size = TaggedArrayBase_bd90::internal_SizeFor_i32_e668d(args_length as i32);
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    args_size,
                    TranslatedValue::GetChildrenCount(slot).wrapping_mul(kTaggedSize),
                );
                rt::check!(_cmp, V8_Fatal, c"args_size == slot->GetChildrenCount() * kTaggedSize");
                TranslatedValue::set_storage(
                    slot,
                    Handle::<HeapObject>::new_T_172::<ByteArray>(Self::AllocateStorageFor(this, slot)),
                );
                // Make sure all the remaining children (after the map) are allocated.
                Self::EnsureChildrenAllocated(
                    this,
                    TranslatedValue::GetChildrenCount(slot).wrapping_sub(1),
                    frame,
                    &raw mut value_index,
                    worklist,
                );
            }
            instance_types::PROPERTY_ARRAY_TYPE => {
                // Check we have the right size.
                let length_or_hash =
                    TranslatedValue::GetSmiValue(<base_SmallVector_fb147<TranslatedValue, 8>>::op_index(
                        &raw mut (*frame).values_,
                        value_index as usize,
                    ));
                let array_length = BitField_i32_0_10::base_decode_u32_94e85::<
                    { BitField_i32_0_10::base_kMask_8d526 },
                    { base_kShift_185f4 },
                >(length_or_hash as u32);
                let instance_size = PropertyArray::SizeFor(array_length);
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    instance_size,
                    TranslatedValue::GetChildrenCount(slot).wrapping_mul(kTaggedSize),
                );
                rt::check!(_cmp, V8_Fatal, c"instance_size == slot->GetChildrenCount() * kTaggedSize");
                TranslatedValue::set_storage(
                    slot,
                    Handle::<HeapObject>::new_T_172::<ByteArray>(Self::AllocateStorageFor(this, slot)),
                );
                // Make sure all the remaining children (after the map) are allocated.
                Self::EnsureChildrenAllocated(
                    this,
                    TranslatedValue::GetChildrenCount(slot).wrapping_sub(1),
                    frame,
                    &raw mut value_index,
                    worklist,
                );
            }
            _ => {
                Self::EnsureJSObjectAllocated(this, slot, DirectHandle::<Map>::internal_new_T_674_f08ef(map));
                let mut remaining_children_count = TranslatedValue::GetChildrenCount(slot).wrapping_sub(1);
                let properties_slot = TranslatedFrame::ValueAt(frame, value_index);
                value_index = value_index.wrapping_add(1);
                remaining_children_count = remaining_children_count.wrapping_sub(1);
                if TranslatedValue::kind(properties_slot) == TranslatedValue::kCapturedObject {
                    // We are materializing the property array, so make sure we put the
                    // mutable heap numbers at the right places.
                    Self::EnsurePropertiesAllocatedAndMarked(
                        this,
                        properties_slot,
                        DirectHandle::<Map>::internal_new_T_674_f08ef(map),
                    );
                    Self::EnsureChildrenAllocated(
                        this,
                        TranslatedValue::GetChildrenCount(properties_slot),
                        frame,
                        &raw mut value_index,
                        worklist,
                    );
                } else {
                    let _cmp =
                        base_CmpEQImpl_T_T_424_3247d(TranslatedValue::kind(properties_slot), TranslatedValue::kTagged);
                    rt::check!(_cmp, V8_Fatal, c"properties_slot->kind() == TranslatedValue::kTagged");
                }
                let elements_slot = TranslatedFrame::ValueAt(frame, value_index);
                value_index = value_index.wrapping_add(1);
                remaining_children_count = remaining_children_count.wrapping_sub(1);
                if !IsJSArrayMap(map.internal_op_deref_const_a21ff()) {
                    // Handle this case with the other remaining children below.
                    value_index = value_index.wrapping_sub(1);
                    remaining_children_count = remaining_children_count.wrapping_add(1);
                } else if TranslatedValue::kind(elements_slot) == TranslatedValue::kCapturedObject {
                    // Mark JSArray elements backing stores as unique so they are not stored
                    // in MaterializedObjectStore, as left-trimming requires the owning
                    // JSArray to be the only on-heap reference to its elements store.
                    TranslatedValue::mark_unique_captured_object(elements_slot);
                    // Handle this case with the other remaining children below.
                    value_index = value_index.wrapping_sub(1);
                    remaining_children_count = remaining_children_count.wrapping_add(1);
                } else {
                    let _cmp =
                        base_CmpEQImpl_T_T_424_3247d(TranslatedValue::kind(elements_slot), TranslatedValue::kTagged);
                    rt::check!(_cmp, V8_Fatal, c"elements_slot->kind() == TranslatedValue::kTagged");
                    TranslatedValue::GetValue(elements_slot);
                    if (*this).purpose_ == Self::kFrameInspection {
                        // We are materializing a JSArray for the purpose of frame inspection.
                        // If we were to construct it with the above elements value then an
                        // actual deopt later on might create another JSArray instance with
                        // the same elements store. That would violate the key assumption
                        // behind left-trimming.
                        TranslatedValue::ReplaceElementsArrayWithCopy(elements_slot);
                    }
                }
                // Make sure all the remaining children (after the map, properties store,
                // and possibly elements store) are allocated.
                Self::EnsureChildrenAllocated(this, remaining_children_count, frame, &raw mut value_index, worklist);
            }
        }
    }
}

impl TranslatedValue {
    pub unsafe fn ReplaceElementsArrayWithCopy(this: *mut Self) {
        let elements = internal_Cast_T_SourceLocation_520_d4b93::<Object, FixedArrayBase>(
            Self::GetValue(this),
            SourceLocation::CurrentIfDebug(),
        );
        if IsFixedDoubleArray_Tagged_HeapObject(elements.internal_op_deref_const_a21ff().base) {
            Self::set_storage(
                this,
                Handle::<HeapObject>::new_T_172::<FixedDoubleArray>(Factory::CopyFixedDoubleArray(
                    Isolate::factory(Self::isolate(this)),
                    internal_Cast_T_SourceLocation_520_d4b93::<FixedArrayBase, FixedDoubleArray>(
                        elements,
                        SourceLocation::CurrentIfDebug(),
                    ),
                )),
            );
        } else if !FixedArrayBase::IsCowArray(elements.internal_op_arrow_const_e867b().op_arrow()) {
            Self::set_storage(
                this,
                Handle::<HeapObject>::new_T_172::<FixedArray>(Factory::CopyFixedArray(
                    Isolate::factory(Self::isolate(this)),
                    internal_Cast_T_SourceLocation_520_d4b93::<FixedArrayBase, FixedArray>(
                        elements,
                        SourceLocation::CurrentIfDebug(),
                    ),
                )),
            );
        }
    }
}

impl TranslatedState {
    pub unsafe fn EnsureChildrenAllocated(
        this: *mut Self,
        count: i32,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
        worklist: *mut stack_i32,
    ) {
        // Ensure all children are allocated.
        for _ in 0..count {
            // If the field is an object that has not been allocated yet, queue it
            // for initialization (and mark it as such).
            let mut child_slot = TranslatedFrame::ValueAt(frame, *value_index);
            if TranslatedValue::IsCapturedObject(child_slot)
                || TranslatedValue::kind(child_slot) == TranslatedValue::kDuplicatedObject
            {
                child_slot = Self::ResolveCapturedObject(this, child_slot);
                if TranslatedValue::kind(child_slot) == TranslatedValue::kCapturedStringConcat {
                    Self::ResolveStringConcat(this, child_slot);
                } else if TranslatedValue::materialization_state(child_slot) == TranslatedValue::kUninitialized {
                    stack_i32::__Cr_push_T_13e19::<128>(worklist, &mut TranslatedValue::object_index(child_slot));
                    TranslatedValue::mark_allocated(child_slot);
                }
            } else {
                // Make sure the simple values (heap numbers, etc.) are properly
                // initialized.
                TranslatedValue::GetValue(child_slot);
            }
            Self::SkipSlots(this, 1, frame, value_index);
        }
    }

    pub unsafe fn EnsurePropertiesAllocatedAndMarked(
        this: *mut Self,
        properties_slot: *mut TranslatedValue,
        map: DirectHandle<Map>,
    ) {
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            TranslatedValue::kUninitialized,
            TranslatedValue::materialization_state(properties_slot),
        );
        rt::check!(_cmp, V8_Fatal, c"TranslatedValue::kUninitialized == properties_slot->materialization_state()");
        let object_storage = Self::AllocateStorageFor(this, properties_slot);
        TranslatedValue::mark_allocated(properties_slot);
        TranslatedValue::set_storage(properties_slot, Handle::<HeapObject>::new_T_172::<ByteArray>(object_storage));
        let raw_map = map.internal_op_deref_const_6bcd5();
        let raw_object_storage = object_storage.internal_op_deref_const_a21ff();
        // Set markers for out-of-object properties.
        let descriptors = Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let index = FieldIndex::ForDescriptor(raw_map, i);
            let representation = DescriptorArray::GetDetails(descriptors.op_arrow(), i).representation();
            if !index.is_inobject() && (representation.IsDouble() || representation.IsHeapObject()) {
                let outobject_index = index.outobject_array_index();
                let array_index = outobject_index.wrapping_mul(kTaggedSize);
                <PrimitiveArrayBase<ByteArray, u8>>::set(
                    raw_object_storage.op_arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
                    array_index,
                    kStoreHeapObject,
                );
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn AllocateStorageFor(this: *mut Self, slot: *mut TranslatedValue) -> Handle<ByteArray> {
        let allocate_size = ByteArray::LengthFor(TranslatedValue::GetChildrenCount(slot).wrapping_mul(kTaggedSize));
        // It is important to allocate all the objects tenured so that the marker
        // does not visit them.
        let object_storage = FactoryBase::<Factory>::internal_NewByteArray_u32_AllocationType_AllocationAlignment_c0cd6(
            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            allocate_size,
            allocation_type::kOld,
            kTaggedAligned,
        );
        let raw_object_storage = object_storage.internal_op_deref_const_a21ff();
        let object_storage_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                object_storage.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        for i in 0..object_storage_len {
            <PrimitiveArrayBase<ByteArray, u8>>::set(
                raw_object_storage.op_arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
                i as i32,
                kStoreTagged,
            );
        }
        object_storage
    }

    pub unsafe fn EnsureJSObjectAllocated(this: *mut Self, slot: *mut TranslatedValue, map: DirectHandle<Map>) {
        rt::check!(IsJSObjectMap(map.internal_op_deref_const_6bcd5()), V8_Fatal, c"IsJSObjectMap(*map)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::instance_size(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            TranslatedValue::GetChildrenCount(slot).wrapping_mul(kTaggedSize),
        );
        rt::check!(_cmp, V8_Fatal, c"map->instance_size() == slot->GetChildrenCount() * kTaggedSize");
        let object_storage = Self::AllocateStorageFor(this, slot);
        // Now we handle the interesting (JSObject) case.
        let raw_map = map.internal_op_deref_const_6bcd5();
        let raw_object_storage = object_storage.internal_op_deref_const_a21ff();
        let descriptors = Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        // Set markers for in-object properties.
        let mut range_1 = Map::IterateOwnDescriptors(raw_map.op_arrow());
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let index = FieldIndex::ForDescriptor(raw_map, i);
            let representation = DescriptorArray::GetDetails(descriptors.op_arrow(), i).representation();
            if index.is_inobject() && (representation.IsDouble() || representation.IsHeapObject()) {
                let _cmp = CmpGEImpl_i32_i32(
                    index.offset_in_words(),
                    FixedArray::OffsetOfDataStart_FixedArray() / kTaggedSize,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"index.offset_in_words() >= FixedArray::template OffsetOfDataStart<FixedArray>() / kTaggedSize"
                );
                let array_index = index
                    .offset_in_words()
                    .wrapping_mul(kTaggedSize)
                    .wrapping_sub(FixedArray::OffsetOfDataStart_FixedArray());
                <PrimitiveArrayBase<ByteArray, u8>>::set(
                    raw_object_storage.op_arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
                    array_index,
                    kStoreHeapObject,
                );
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        TranslatedValue::set_storage(slot, Handle::<HeapObject>::new_T_172::<ByteArray>(object_storage));
    }

    pub unsafe fn GetResolvedSlot(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: i32,
    ) -> *mut TranslatedValue {
        let mut slot = TranslatedFrame::ValueAt(frame, value_index);
        if TranslatedValue::kind(slot) == TranslatedValue::kDuplicatedObject {
            slot = Self::ResolveCapturedObject(this, slot);
        }
        let _cmp =
            base_CmpNEImpl_T_T_425_e82cf(TranslatedValue::materialization_state(slot), TranslatedValue::kUninitialized);
        rt::check!(_cmp, V8_Fatal, c"slot->materialization_state() != TranslatedValue::kUninitialized");
        slot
    }

    pub unsafe fn GetResolvedSlotAndAdvance(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
    ) -> *mut TranslatedValue {
        let slot = Self::GetResolvedSlot(this, frame, *value_index);
        Self::SkipSlots(this, 1, frame, value_index);
        slot
    }

    pub unsafe fn GetValueAndAdvance(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
    ) -> DirectHandle<Object> {
        let slot = Self::GetResolvedSlot(this, frame, *value_index);
        Self::SkipSlots(this, 1, frame, value_index);
        DirectHandle::<Object>::internal_new_T_674_f08ef(TranslatedValue::GetValue(slot))
    }

    pub unsafe fn PrepareObjectForLayoutChange(
        this: *mut Self,
        object_storage: Handle<HeapObject>,
        children_count: i32,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        // Notify the concurrent marker about the layout change.
        Heap::NotifyObjectLayoutChange(
            Isolate::heap(Self::isolate(this)),
            object_storage.internal_op_deref_const_34859(),
            no_gc,
            StrongAlias::<InvalidateRecordedSlotsTag, bool>::base_new_T_68e01(false),
            StrongAlias::<InvalidateExternalPointerSlotsTag, bool>::base_new_T_68e01(false),
            0,
        );
        // Finish any sweeping so that it becomes safe to overwrite the ByteArray
        // headers. See chromium:1228036.
        Heap::EnsureSweepingCompletedForObject(
            Isolate::heap(Self::isolate(this)),
            object_storage.internal_op_deref_const_34859(),
        );
    }

    pub unsafe fn InitializeJSObjectAt(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
        mut slot: *mut TranslatedValue,
        map: DirectHandle<Map>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        let object_storage = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, HeapObject>(
            (*slot).storage_,
            SourceLocation::CurrentIfDebug(),
        );
        let children_count = TranslatedValue::GetChildrenCount(slot);
        // The object should have at least a map and some payload.
        let _cmp = CmpGEImpl_i32_i32(children_count, 2);
        rt::check!(_cmp, V8_Fatal, c"children_count >= 2");
        Self::PrepareObjectForLayoutChange(this, object_storage, children_count, no_gc);
        // Fill the property array field.
        let properties = Self::GetValueAndAdvance(this, frame, value_index);
        <TaggedField<Object>>::store_Tagged_HeapObject_i32_Tagged_Object(
            object_storage.internal_op_deref_const_34859(),
            offset_of!(JSObject, base.properties_or_hash_) as i32,
            properties.internal_op_deref_const_1a7e3(),
        );
        WriteBarrier::ForValue_Object_Tagged_HeapObject(
            object_storage.internal_op_deref_const_34859(),
            HeapObject::RawMaybeWeakField(
                object_storage.internal_op_deref_const_34859().op_arrow(),
                offset_of!(JSObject, base.properties_or_hash_) as i32,
            ),
            properties.internal_op_deref_const_1a7e3(),
            UPDATE_WRITE_BARRIER,
        );
        // For all the other fields we first look at the fixed array and check the
        // marker to see if we store an unboxed double.
        for i in 2..children_count {
            slot = Self::GetResolvedSlotAndAdvance(this, frame, value_index);
            // Read out the marker and ensure the field is consistent with
            // what the markers in the storage say (note that all heap numbers
            // should be fully initialized by now).
            let offset = i.wrapping_mul(kTaggedSize);
            let marker =
                HeapObject::ReadField::<u8>(object_storage.internal_op_arrow_const_3ce6b().op_arrow(), offset as usize);
            let instance_type = Map::instance_type(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            if IsJSFunction_InstanceType(instance_type) && offset as usize == offset_of!(JSFunction, dispatch_handle_) {
                // The JSDispatchHandle will be materialized as a number, but we need
                // the raw value here. TODO(saelo): can we implement "proper" support
                // for JSDispatchHandles in the deoptimizer?
                let field_value = DirectHandle::<Object>::internal_new_T_674_f08ef(TranslatedValue::GetValue(slot));
                {
                    rt::check!(
                        IsNumber(field_value.internal_op_deref_const_1a7e3()),
                        V8_Fatal,
                        c"IsNumber(*field_value)"
                    );
                }
                let mut handle = StrongAlias::<JSDispatchHandleAliasTag, u32>::base_new_T_68e01(rt::f64_to_u32(
                    Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
                        internal_Union_e13b5<Smi, HeapNumber>,
                    >(
                        field_value.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    )),
                ));
                HeapObject::WriteField::<u32>(
                    object_storage.internal_op_arrow_const_3ce6b().op_arrow(),
                    offset_of!(JSFunction, dispatch_handle_),
                    *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut handle),
                );
                continue;
            }
            if IsJSRegExp_InstanceType(instance_type) && offset as usize == offset_of!(JSRegExp, data_) {
                let field_value = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(TranslatedValue::storage(slot));
                // If the value comes from the DeoptimizationLiteralArray, it is a
                // RegExpDataWrapper as we can't store TrustedSpace values in a FixedArray
                // directly.
                let value: internal_Tagged_c3d49<RegExpData> =
                    if Is_RegExpDataWrapper_HeapObject(field_value.internal_op_deref_const_e170f()) {
                        RegExpDataWrapper::data(
                            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<RegExpDataWrapper>(
                                field_value.internal_op_deref_const_e170f(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                            IsolateForSandbox::new_Isolate(Self::isolate(this)),
                        )
                    } else {
                        CheckedCast_RegExpData_HeapObject_Tagged(
                            field_value.internal_op_deref_const_e170f(),
                            SourceLocation::CurrentIfDebug(),
                        )
                    };
                HeapObject::RawTrustedPointerField(
                    object_storage.internal_op_arrow_const_3ce6b().op_arrow(),
                    offset,
                    TagRange::new(kRegExpDataTrustedPointerTag),
                )
                .Release_Store(
                    <internal_Tagged_c3d49<ExposedTrustedObject>>::internal_new_T_768_2b277::<RegExpData>(value),
                );
                WriteBarrier::ForTrustedPointer(
                    object_storage.internal_op_deref_const_34859(),
                    HeapObject::RawTrustedPointerField(
                        object_storage.internal_op_deref_const_34859().op_arrow(),
                        offset,
                        TagRange::new(kRegExpDataTrustedPointerTag),
                    ),
                    value.base,
                    UPDATE_WRITE_BARRIER,
                );
                continue;
            }
            if marker == kStoreHeapObject {
                let field_value = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(TranslatedValue::storage(slot));
                <TaggedField<Object>>::store_Tagged_HeapObject_i32_Tagged_Object(
                    object_storage.internal_op_deref_const_34859(),
                    offset,
                    Tagged_Object::new_TaggedImpl_1_usize(field_value.internal_op_deref_const_e170f().base),
                );
                WriteBarrier::ForValue_HeapObject_Tagged_HeapObject(
                    object_storage.internal_op_deref_const_34859(),
                    HeapObject::RawMaybeWeakField(object_storage.internal_op_deref_const_34859().op_arrow(), offset),
                    field_value.internal_op_deref_const_e170f(),
                    UPDATE_WRITE_BARRIER,
                );
                continue;
            }
            let _cmp = base_CmpEQImpl_T_T_424_3247d(kStoreTagged, marker);
            rt::check!(_cmp, V8_Fatal, c"kStoreTagged == marker");
            let field_value = DirectHandle::<Object>::internal_new_T_674_f08ef(TranslatedValue::GetValue(slot));
            <TaggedField<Object>>::store_Tagged_HeapObject_i32_Tagged_Object(
                object_storage.internal_op_deref_const_34859(),
                offset,
                field_value.internal_op_deref_const_1a7e3(),
            );
            WriteBarrier::ForValue_Object_Tagged_HeapObject(
                object_storage.internal_op_deref_const_34859(),
                HeapObject::RawMaybeWeakField(object_storage.internal_op_deref_const_34859().op_arrow(), offset),
                field_value.internal_op_deref_const_1a7e3(),
                UPDATE_WRITE_BARRIER,
            );
        }
        HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
            object_storage.internal_op_arrow_const_3ce6b().op_arrow(),
            Self::isolate(this),
            map.internal_op_deref_const_6bcd5(),
            kReleaseStore,
        );
    }

    pub unsafe fn InitializeFirstHeaderField(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
        slot: *mut TranslatedValue,
        is_fixed_array: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        let object_storage = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, HeapObject>(
            (*slot).storage_,
            SourceLocation::CurrentIfDebug(),
        );
        let children_count = TranslatedValue::GetChildrenCount(slot);
        // Skip the writes if we already have the canonical empty fixed array.
        if object_storage
            .internal_op_deref_const_34859()
            .base
            .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).empty_fixed_array().base.base.base)
        {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(2, children_count);
            rt::check!(_cmp, V8_Fatal, c"2 == children_count");
            let length_value = Self::GetValueAndAdvance(this, frame, value_index);
            let _cmp = CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(
                length_value.internal_op_deref_const_1a7e3(),
                Smi::FromInt(0),
            );
            rt::check!(_cmp, V8_Fatal, c"*length_value == Smi::FromInt(0)");
            return;
        }
        Self::PrepareObjectForLayoutChange(this, object_storage, children_count, no_gc);
        let resolved_slot = Self::GetResolvedSlotAndAdvance(this, frame, value_index);
        let offset = kTaggedSize;
        if is_fixed_array {
            Relaxed_Store_i32(
                HeapObject::ptr(object_storage.internal_op_deref_const_34859().op_arrow())
                    .wrapping_add(offset as usize)
                    .wrapping_sub(kHeapObjectTag as usize) as *mut i32,
                checked_cast_u32_CheckOnFailure_i32(TranslatedValue::GetSmiValue(resolved_slot)) as i32,
            );
        } else {
            let field_value =
                DirectHandle::<Object>::internal_new_T_674_f08ef(TranslatedValue::GetValue(resolved_slot));
            <TaggedField<Object>>::store_Tagged_HeapObject_i32_Tagged_Object(
                object_storage.internal_op_deref_const_34859(),
                offset,
                field_value.internal_op_deref_const_1a7e3(),
            );
            WriteBarrier::ForValue_Object_Tagged_HeapObject(
                object_storage.internal_op_deref_const_34859(),
                HeapObject::RawMaybeWeakField(object_storage.internal_op_deref_const_34859().op_arrow(), offset),
                field_value.internal_op_deref_const_1a7e3(),
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn InitializeObjectWithTaggedFieldsAt(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
        mut slot: *mut TranslatedValue,
        map: DirectHandle<Map>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        consumed_slots: i32,
    ) {
        let object_storage = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, HeapObject>(
            (*slot).storage_,
            SourceLocation::CurrentIfDebug(),
        );
        let children_count = TranslatedValue::GetChildrenCount(slot);
        if consumed_slots == children_count {
            return;
        }
        // Write the fields to the object.
        for i in consumed_slots..children_count {
            slot = Self::GetResolvedSlotAndAdvance(this, frame, value_index);
            let offset = i.wrapping_mul(kTaggedSize);
            let marker =
                HeapObject::ReadField::<u8>(object_storage.internal_op_arrow_const_3ce6b().op_arrow(), offset as usize);
            let field_value: DirectHandle<Object> = if i > 1 && marker == kStoreHeapObject {
                DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapObject>(TranslatedValue::storage(slot))
            } else {
                rt::check!(marker == kStoreTagged || i == 1, V8_Fatal, c"marker == kStoreTagged || i == 1");
                DirectHandle::<Object>::internal_new_T_674_f08ef(TranslatedValue::GetValue(slot))
            };
            <TaggedField<Object>>::store_Tagged_HeapObject_i32_Tagged_Object(
                object_storage.internal_op_deref_const_34859(),
                offset,
                field_value.internal_op_deref_const_1a7e3(),
            );
            WriteBarrier::ForValue_Object_Tagged_HeapObject(
                object_storage.internal_op_deref_const_34859(),
                HeapObject::RawMaybeWeakField(object_storage.internal_op_deref_const_34859().op_arrow(), offset),
                field_value.internal_op_deref_const_1a7e3(),
                UPDATE_WRITE_BARRIER,
            );
        }
        HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
            object_storage.internal_op_arrow_const_3ce6b().op_arrow(),
            Self::isolate(this),
            map.internal_op_deref_const_6bcd5(),
            kReleaseStore,
        );
    }

    pub unsafe fn ResolveCapturedObject(this: *mut Self, mut slot: *mut TranslatedValue) -> *mut TranslatedValue {
        if TranslatedValue::kind(slot) == TranslatedValue::kUniqueCapturedObject {
            return slot;
        }
        while TranslatedValue::kind(slot) == TranslatedValue::kDuplicatedObject {
            slot = Self::GetValueByObjectIndex(this, TranslatedValue::object_index(slot));
        }
        rt::check!(TranslatedValue::kind(slot) == TranslatedValue::kCapturedObject || TranslatedValue::kind(slot) == TranslatedValue::kCapturedStringConcat, V8_Fatal, c"slot->kind() == TranslatedValue::kCapturedObject || slot->kind() == TranslatedValue::kCapturedStringConcat");
        slot
    }

    pub unsafe fn GetFrameFromJSFrameIndex(this: *mut Self, mut jsframe_index: i32) -> *mut TranslatedFrame {
        for i in 0..<base_SmallVector_fb147<TranslatedFrame, 3>>::size(&raw const (*this).frames_) {
            if TranslatedFrame::IsJavaScriptFrame(TranslatedFrame::kind(
                <base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(&raw mut (*this).frames_, i),
            )) {
                if jsframe_index > 0 {
                    jsframe_index -= 1;
                } else {
                    return <base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(&raw mut (*this).frames_, i);
                }
            }
        }
        std::ptr::null_mut::<TranslatedFrame>()
    }

    pub unsafe fn GetArgumentsInfoFromJSFrameIndex(
        this: *mut Self,
        mut jsframe_index: i32,
        args_count: *mut i32,
    ) -> *mut TranslatedFrame {
        let mut i: usize = 0;
        while i < <base_SmallVector_fb147<TranslatedFrame, 3>>::size(&raw const (*this).frames_) {
            if TranslatedFrame::IsJavaScriptFrame(TranslatedFrame::kind(
                <base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(&raw mut (*this).frames_, i),
            )) {
                if jsframe_index > 0 {
                    jsframe_index -= 1;
                } else {
                    let _cmp = base_CmpEQImpl_T_T_424_cba87(
                        TranslatedFrame::kind(<base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(
                            &raw mut (*this).frames_,
                            i,
                        )),
                        TranslatedFrame::kUnoptimizedFunction,
                    );
                    rt::check!(_cmp, V8_Fatal, c"frames_[i].kind() == TranslatedFrame::kUnoptimizedFunction");
                    // We have the JS function frame, now check if it has arguments
                    // adaptor.
                    if i > 0
                        && TranslatedFrame::kind(<base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(
                            &raw mut (*this).frames_,
                            i - 1,
                        )) == TranslatedFrame::kInlinedExtraArguments
                    {
                        *args_count = TranslatedFrame::height(<base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(
                            &raw mut (*this).frames_,
                            i - 1,
                        )) as i32;
                        return <base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(&raw mut (*this).frames_, i - 1);
                    }
                    *args_count = BytecodeArray::parameter_count(
                        TranslatedFrame::bytecode_array(<base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(
                            &raw mut (*this).frames_,
                            i,
                        ))
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                    ) as i32;
                    return <base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(&raw mut (*this).frames_, i);
                }
            }
            i += 1;
        }
        std::ptr::null_mut::<TranslatedFrame>()
    }

    /// Store newly materialized values into the isolate.
    pub unsafe fn StoreMaterializedValuesAndDeopt(this: *mut Self, frame: *mut JavaScriptFrame) {
        let materialized_store = Isolate::materialized_object_store((*this).isolate_);
        let mut previously_materialized_objects =
            MaterializedObjectStore::Get(materialized_store, (*this).stack_frame_pointer_);
        let marker =
            Handle::<Object>::new_T_172::<ArgumentsMarker>(FactoryBase::<Factory>::internal_arguments_marker_9d954(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
            ));
        let length =
            checked_cast_u32_CheckOnFailure_usize(vector_ObjectPosition::size(&raw const (*this).object_positions_));
        let mut new_store = false;
        if previously_materialized_objects.is_null() {
            previously_materialized_objects = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                    length,
                    allocation_type::kOld,
                    AllocationHint::new(),
                ),
            );
            for i in 0..length {
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    previously_materialized_objects.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    marker.internal_op_deref_const_2e33d(),
                    kDefaultMode,
                );
            }
            new_store = true;
        }
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            length,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                previously_materialized_objects.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const FixedArrayBase,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"length == previously_materialized_objects->ulength().value()");
        let mut value_changed = false;
        for i in 0..length {
            let pos = *vector_ObjectPosition::op_index(&raw mut (*this).object_positions_, i as usize);
            let value_info = <base_SmallVector_fb147<TranslatedValue, 8>>::op_index(
                &raw mut (*<base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(
                    &raw mut (*this).frames_,
                    pos.frame_index_ as usize,
                ))
                .values_,
                pos.value_index_ as usize,
            );
            rt::check!(
                TranslatedValue::IsMaterializedObject(value_info),
                V8_Fatal,
                c"value_info->IsMaterializedObject()"
            );
            // Skip duplicate objects (i.e., those that point to some other object id).
            if TranslatedValue::object_index(value_info) as u32 != i {
                continue;
            }
            let previous_value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    previously_materialized_objects.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                (*this).isolate_,
            );
            let mut value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                TranslatedValue::GetRawValue(value_info),
                (*this).isolate_,
            );
            if !(value.is_identical_to::<Object>(marker)
                || TranslatedValue::kind(value_info) == TranslatedValue::kUniqueCapturedObject)
            {
                if previous_value
                    .internal_op_deref_const_1a7e3()
                    .base
                    .op_eq::<1>(marker.internal_op_deref_const_2e33d().base)
                {
                    if IsSmi_Tagged_Object(value.internal_op_deref_const_1a7e3()) {
                        value = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
                            FactoryBase::<Factory>::NewHeapNumber::<0>(
                                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                                Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3()),
                            ),
                        );
                    }
                    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        previously_materialized_objects.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        value.internal_op_deref_const_1a7e3(),
                        kDefaultMode,
                    );
                    value_changed = true;
                } else {
                    rt::check!(previous_value.internal_op_deref_const_1a7e3().base.op_eq::<1>(value.internal_op_deref_const_1a7e3().base) || (IsHeapNumber(previous_value.internal_op_deref_const_1a7e3()) && IsSmi_Tagged_Object(value.internal_op_deref_const_1a7e3()) && Object::NumberValue_Tagged_Object(previous_value.internal_op_deref_const_1a7e3()) == Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3())), V8_Fatal, c"*previous_value == *value || (IsHeapNumber(*previous_value) && IsSmi(*value) && Object::NumberValue(*previous_value) == Object::NumberValue(*value))");
                }
            }
        }
        if new_store && value_changed {
            MaterializedObjectStore::Set(
                materialized_store,
                (*this).stack_frame_pointer_,
                previously_materialized_objects,
            );
            let _cmp = base_CmpEQImpl_T_T_424_cba87(
                TranslatedFrame::kind(<base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(
                    &raw mut (*this).frames_,
                    0,
                )),
                TranslatedFrame::kUnoptimizedFunction,
            );
            rt::check!(_cmp, V8_Fatal, c"frames_[0].kind() == TranslatedFrame::kUnoptimizedFunction");
            let _cmp = CmpEQImpl_8300(
                JavaScriptFrame::function(frame),
                TranslatedValue::GetRawValue(TranslatedFrame::front(
                    <base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(&raw mut (*this).frames_, 0),
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"frame->function() == frames_[0].front().GetRawValue()");
            Deoptimizer::DeoptimizeFunction(
                JavaScriptFrame::function(frame),
                lazy_deoptimize_reason::kFrameValueMaterialized,
                StackFrame::LookupCode(frame as *const StackFrame),
            );
        }
    }

    pub unsafe fn UpdateFromPreviouslyMaterializedObjects(this: *mut Self) {
        let materialized_store = Isolate::materialized_object_store((*this).isolate_);
        let previously_materialized_objects =
            MaterializedObjectStore::Get(materialized_store, (*this).stack_frame_pointer_);
        // If we have no previously materialized objects, there is nothing to do.
        if previously_materialized_objects.is_null() {
            return;
        }
        let marker = DirectHandle::<Object>::internal_new_T_674_84c5b::<ArgumentsMarker>(
            FactoryBase::<Factory>::internal_arguments_marker_9d954(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
            ),
        );
        let length =
            checked_cast_u32_CheckOnFailure_usize(vector_ObjectPosition::size(&raw const (*this).object_positions_));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            length,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                previously_materialized_objects.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const FixedArrayBase,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"length == previously_materialized_objects->ulength().value()");
        for i in 0..length {
            // For a previously materialized objects, inject their value into the
            // translated values.
            if <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                previously_materialized_objects.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )
            .base
            .op_ne::<1>(marker.internal_op_deref_const_1a7e3().base)
            {
                let pos = *vector_ObjectPosition::op_index(&raw mut (*this).object_positions_, i as usize);
                let value_info = <base_SmallVector_fb147<TranslatedValue, 8>>::op_index(
                    &raw mut (*<base_SmallVector_fb147<TranslatedFrame, 3>>::op_index(
                        &raw mut (*this).frames_,
                        pos.frame_index_ as usize,
                    ))
                    .values_,
                    pos.value_index_ as usize,
                );
                rt::check!(
                    TranslatedValue::IsMaterializedObject(value_info),
                    V8_Fatal,
                    c"value_info->IsMaterializedObject()"
                );
                if TranslatedValue::kind(value_info) == TranslatedValue::kCapturedObject
                    || TranslatedValue::kind(value_info) == TranslatedValue::kCapturedStringConcat
                {
                    let object = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                        <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                            previously_materialized_objects.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase<FixedArray, Object>,
                            i,
                        ),
                        (*this).isolate_,
                    );
                    rt::check!(
                        IsHeapObject(object.internal_op_deref_const_2e33d()),
                        V8_Fatal,
                        c"IsHeapObject(*object)"
                    );
                    TranslatedValue::set_initialized_storage(
                        value_info,
                        internal_Cast_T_SourceLocation_520_d4b93::<Object, HeapObject>(
                            object,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                }
            }
        }
    }

    pub unsafe fn VerifyMaterializedObjects(this: *mut Self) {}

    pub unsafe fn DoUpdateFeedback(this: *mut Self, reason: DeoptimizeReason) -> bool {
        if !(*this).feedback_vector_handle_.base.is_null() {
            rt::check!(!(*this).feedback_slot_.IsInvalid(), V8_Fatal, c"!feedback_slot_.IsInvalid()");
            Isolate::CountUsage(
                Self::isolate(this),
                crate::include::v8_isolate::Isolate::kDeoptimizerDisableSpeculation,
            );
            rt::local!(nexus, FeedbackNexus);
            FeedbackNexus::ctor(nexus, Self::isolate(this), (*this).feedback_vector_handle_, (*this).feedback_slot_);
            match reason {
                deoptimize_reason::kOutOfBounds => {
                    FeedbackNexus::NextSpeculationMode(nexus, speculation_mode::kDisallowBoundsCheckSpeculation);
                }
                _ => {
                    FeedbackNexus::SetSpeculationMode(nexus, speculation_mode::kDisallowSpeculation);
                }
            }
            return true;
        }
        false
    }

    pub unsafe fn ReadUpdateFeedback(
        this: *mut Self,
        iterator: *mut DeoptTranslationIterator,
        literal_array: internal_Tagged_c3d49<DeoptimizationLiteralArray>,
        trace_file: *mut _IO_FILE,
    ) {
        let _cmp = base_CmpEQImpl_T_T_424_a50cb(
            translation_opcode::UPDATE_FEEDBACK,
            DeoptTranslationIterator::NextOpcode(iterator),
        );
        rt::check!(_cmp, V8_Fatal, c"TranslationOpcode::UPDATE_FEEDBACK == iterator->NextOpcode()");
        (*this).feedback_vector_ = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FeedbackVector>(
            DeoptimizationLiteralArray::get(literal_array.op_arrow(), DeoptTranslationIterator::NextOperand(iterator)),
            SourceLocation::CurrentIfDebug(),
        );
        (*this).feedback_slot_ = FeedbackSlot::new_i32(DeoptTranslationIterator::NextOperand(iterator));
        if !trace_file.is_null() {
            PrintF__IO_FILE_ptr(
                trace_file,
                c"  reading FeedbackVector (slot %d)\n".as_ptr(),
                rt::va!((*this).feedback_slot_.ToInt()),
            );
        }
    }
}

// The Translated{Value,Frame,State} class hierarchy are a set of utility
// functions to work with the combination of translations (built from a
// DeoptimizationFrameTranslation) and the actual current CPU state (represented
// by RegisterValues).
//
// TranslatedState: describes the entire stack state of the current optimized
// frame, contains:
//
// TranslatedFrame: describes a single unoptimized frame, contains:
//
// TranslatedValue: the actual value of some location.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedValue {
    pub kind_: TranslatedValue_Kind,
    pub materialization_state_: TranslatedValue_MaterializationState,
    /// This is only needed for materialization of
    /// objects and constructing handles (to get
    /// to the isolate).
    pub container_: *mut TranslatedState,
    /// Contains the materialized value or the
    /// byte-array that will be later morphed into
    /// the materialized object.
    pub storage_: Handle<HeapObject>,
    /// kind is kSimd128.
    pub simd128_value_: Simd128,
}

impl TranslatedValue {
    /// kind kTagged. After handlification it is always nullptr.
    #[inline(always)]
    pub unsafe fn raw_literal_(&self) -> *mut Tagged_Object { &raw const self.simd128_value_ as *mut Tagged_Object }

    /// kind is kUInt32 or kBoolBit.
    #[inline(always)]
    pub unsafe fn uint32_value_(&self) -> *mut u32 { &raw const self.simd128_value_ as *mut u32 }

    /// kind is kInt32.
    #[inline(always)]
    pub unsafe fn int32_value_(&self) -> *mut i32 { &raw const self.simd128_value_ as *mut i32 }

    /// kind is kUint64ToBigInt.
    #[inline(always)]
    pub unsafe fn uint64_value_(&self) -> *mut usize { &raw const self.simd128_value_ as *mut usize }

    /// kind is kInt64 or kInt64ToBigInt.
    #[inline(always)]
    pub unsafe fn int64_value_(&self) -> *mut isize { &raw const self.simd128_value_ as *mut isize }

    /// kind is kFloat
    #[inline(always)]
    pub unsafe fn float_value_(&self) -> *mut Float32 { &raw const self.simd128_value_ as *mut Float32 }

    /// kind is kDouble or kHoleyDouble
    #[inline(always)]
    pub unsafe fn double_value_(&self) -> *mut Float64 { &raw const self.simd128_value_ as *mut Float64 }

    /// kind is kDuplicatedObject or IsCapturedObject().
    #[inline(always)]
    pub unsafe fn materialization_info_(&self) -> *mut TranslatedValue_MaterializedObjectInfo {
        &raw const self.simd128_value_ as *mut TranslatedValue_MaterializedObjectInfo
    }
}

pub type TranslatedValue_Kind = u8;
impl TranslatedValue {
    pub const kInvalid: TranslatedValue_Kind = 0;
    pub const kTagged: TranslatedValue_Kind = 1;
    pub const kInt32: TranslatedValue_Kind = 2;
    pub const kInt64: TranslatedValue_Kind = 3;
    pub const kInt64ToBigInt: TranslatedValue_Kind = 4;
    pub const kUint64ToBigInt: TranslatedValue_Kind = 5;
    pub const kUint32: TranslatedValue_Kind = 6;
    pub const kUint64: TranslatedValue_Kind = 7;
    pub const kBoolBit: TranslatedValue_Kind = 8;
    pub const kFloat: TranslatedValue_Kind = 9;
    pub const kDouble: TranslatedValue_Kind = 10;
    pub const kHoleyDouble: TranslatedValue_Kind = 11;
    pub const kSimd128: TranslatedValue_Kind = 12;
    /// Object captured by the escape analysis.
    /// The number of nested objects can be obtained
    /// with the DeferredObjectLength() method
    /// (the values of the nested objects follow
    /// this value in the depth-first order.)
    pub const kCapturedObject: TranslatedValue_Kind = 13;
    /// Captured object with a single owner that cannot
    /// be a kDuplicatedObject target or stored in
    /// MaterializedObjectStore.
    pub const kUniqueCapturedObject: TranslatedValue_Kind = 14;
    /// Duplicated object of a deferred object.
    pub const kDuplicatedObject: TranslatedValue_Kind = 15;
    pub const kCapturedStringConcat: TranslatedValue_Kind = 16;
}

pub type TranslatedValue_MaterializationState = u8;
impl TranslatedValue {
    pub const kUninitialized: TranslatedValue_MaterializationState = 0;
    /// Storage for the object has been allocated (or
    /// enqueued for allocation).
    pub const kAllocated: TranslatedValue_MaterializationState = 1;
    /// The object has been initialized (or enqueued for
    /// initialization).
    pub const kFinished: TranslatedValue_MaterializationState = 2;

    #[inline]
    pub unsafe fn new(container: *mut TranslatedState, kind: TranslatedValue_Kind) -> Self {
        Self {
            kind_: kind,
            materialization_state_: Self::kUninitialized,
            container_: container,
            storage_: Handle::<HeapObject>::new(),
            simd128_value_: rt::room!(Simd128),
        }
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> TranslatedValue_Kind { (*this).kind_ }

    #[inline]
    pub unsafe fn IsCapturedObject(this: *const Self) -> bool {
        Self::kind(this) == Self::kCapturedObject || Self::kind(this) == Self::kUniqueCapturedObject
    }

    #[inline]
    pub unsafe fn materialization_state(this: *const Self) -> TranslatedValue_MaterializationState {
        (*this).materialization_state_
    }

    #[inline]
    pub unsafe fn set_storage(this: *mut Self, storage: Handle<HeapObject>) { (*this).storage_ = storage; }

    #[inline]
    pub unsafe fn mark_finished(this: *mut Self) { (*this).materialization_state_ = Self::kFinished; }

    #[inline]
    pub unsafe fn mark_allocated(this: *mut Self) { (*this).materialization_state_ = Self::kAllocated; }

    #[inline]
    pub unsafe fn mark_unique_captured_object(this: *mut Self) { (*this).kind_ = Self::kUniqueCapturedObject; }

    #[inline]
    pub unsafe fn storage(this: *mut Self) -> Handle<HeapObject> { (*this).storage_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedValue_MaterializedObjectInfo {
    pub id_: i32,
    /// Applies only to IsCapturedObject() kinds.
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedFrame {
    pub kind_: TranslatedFrame_Kind,
    pub bytecode_offset_: BytecodeOffset,
    pub raw_shared_info_: internal_Tagged_c3d49<SharedFunctionInfo>,
    pub raw_bytecode_array_: internal_Tagged_c3d49<BytecodeArray>,
    pub height_: u32,
    pub return_value_offset_: i32,
    pub return_value_count_: i32,
    pub formal_parameter_count_: i32,
    pub handle_state_: TranslatedFrame_HandleState,
    pub values_: base_SmallVector_fb147<TranslatedValue, 8>,
    /// Only for Kind == kJSToWasmBuiltinContinuation
    pub return_kind_: __Cr_optional_15d95<u8>,
    /// Only for Kind == kLiftOffFunction
    pub wasm_function_index_: i32,
}

impl TranslatedFrame {
    #[inline(always)]
    pub unsafe fn shared_info_(&self) -> *mut Handle<SharedFunctionInfo> {
        &raw const self.raw_shared_info_ as *mut Handle<SharedFunctionInfo>
    }

    #[inline(always)]
    pub unsafe fn bytecode_array_(&self) -> *mut Handle<BytecodeArray> {
        &raw const self.raw_bytecode_array_ as *mut Handle<BytecodeArray>
    }
}

impl rt::Destroy for TranslatedFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut TranslatedFrame) { TranslatedFrame::dtor(this) }
}

impl TranslatedFrame {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).kind_ = (*p1).kind_;
        (*this).bytecode_offset_ = (*p1).bytecode_offset_;
        *(&raw mut (*this).raw_shared_info_ as *mut TranslatedFrame_Union_422) =
            *(&raw mut (*p1).raw_shared_info_ as *mut TranslatedFrame_Union_422);
        *(&raw mut (*this).raw_bytecode_array_ as *mut TranslatedFrame_Union_426) =
            *(&raw mut (*p1).raw_bytecode_array_ as *mut TranslatedFrame_Union_426);
        (*this).height_ = (*p1).height_;
        (*this).return_value_offset_ = (*p1).return_value_offset_;
        (*this).return_value_count_ = (*p1).return_value_count_;
        (*this).formal_parameter_count_ = (*p1).formal_parameter_count_;
        (*this).handle_state_ = (*p1).handle_state_;
        <base_SmallVector_fb147<TranslatedValue, 8>>::base_ctor_T_7725f::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).values_,
            &raw mut (*p1).values_,
        );
        (*this).return_kind_ = (*p1).return_kind_;
        (*this).wasm_function_index_ = (*p1).wasm_function_index_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <base_SmallVector_fb147<TranslatedValue, 8>>::base_dtor_3888b(&raw mut (*this).values_);
    }
}

pub type TranslatedFrame_Kind = u32;
impl TranslatedFrame {
    pub const kUnoptimizedFunction: TranslatedFrame_Kind = 0;
    pub const kInlinedExtraArguments: TranslatedFrame_Kind = 1;
    pub const kConstructCreateStub: TranslatedFrame_Kind = 2;
    pub const kConstructInvokeStub: TranslatedFrame_Kind = 3;
    pub const kBuiltinContinuation: TranslatedFrame_Kind = 4;
    pub const kWasmInlinedIntoJS: TranslatedFrame_Kind = 5;
    pub const kJSToWasmBuiltinContinuation: TranslatedFrame_Kind = 6;
    pub const kLiftoffFunction: TranslatedFrame_Kind = 7;
    pub const kJavaScriptBuiltinContinuation: TranslatedFrame_Kind = 8;
    pub const kJavaScriptBuiltinContinuationWithCatch: TranslatedFrame_Kind = 9;
    pub const kInvalid: TranslatedFrame_Kind = 10;

    #[inline]
    pub unsafe fn IsJavaScriptFrame(kind: TranslatedFrame_Kind) -> bool {
        kind == Self::kUnoptimizedFunction || Self::IsJavaScriptBuiltinContinuationFrame(kind)
    }

    #[inline]
    pub unsafe fn IsJavaScriptBuiltinContinuationFrame(kind: TranslatedFrame_Kind) -> bool {
        kind == Self::kJavaScriptBuiltinContinuation || kind == Self::kJavaScriptBuiltinContinuationWithCatch
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> TranslatedFrame_Kind { (*this).kind_ }

    #[inline]
    pub unsafe fn bytecode_offset(this: *const Self) -> BytecodeOffset { (*this).bytecode_offset_ }

    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> DirectHandle<SharedFunctionInfo> {
        let _cmp = base_CmpEQImpl_T_T_424_cba87((*this).handle_state_, Self::kHandles);
        rt::check!(_cmp, V8_Fatal, c"handle_state_ == kHandles");
        DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(*(*this).shared_info_())
    }

    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> DirectHandle<BytecodeArray> {
        let _cmp = base_CmpEQImpl_T_T_424_cba87((*this).handle_state_, Self::kHandles);
        rt::check!(_cmp, V8_Fatal, c"handle_state_ == kHandles");
        DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef(*(*this).bytecode_array_())
    }

    /// TODO(jgruber): Simplify/clarify the semantics of this field. The name
    /// `height` is slightly misleading. Yes, this value is related to stack frame
    /// height, but must undergo additional mutations to arrive at the real stack
    /// frame height (e.g.: addition/subtraction of context, accumulator, fixed
    /// frame sizes, padding).
    #[inline]
    pub unsafe fn height(this: *const Self) -> u32 { (*this).height_ }

    #[inline]
    pub unsafe fn return_value_offset(this: *const Self) -> i32 { (*this).return_value_offset_ }

    #[inline]
    pub unsafe fn return_value_count(this: *const Self) -> i32 { (*this).return_value_count_ }

    #[inline]
    pub unsafe fn formal_parameter_count(this: *const Self) -> i32 { (*this).formal_parameter_count_ }

    #[inline]
    pub unsafe fn raw_shared_info(this: *const Self) -> internal_Tagged_c3d49<SharedFunctionInfo> {
        let _cmp = base_CmpEQImpl_T_T_424_cba87((*this).handle_state_, Self::kRawPointers);
        rt::check!(_cmp, V8_Fatal, c"handle_state_ == kRawPointers");
        rt::check!(!(*this).raw_shared_info_.base.is_null(), V8_Fatal, c"!raw_shared_info_.is_null()");
        (*this).raw_shared_info_
    }

    #[inline]
    pub unsafe fn raw_bytecode_array(this: *const Self) -> internal_Tagged_c3d49<BytecodeArray> {
        let _cmp = base_CmpEQImpl_T_T_424_cba87((*this).handle_state_, Self::kRawPointers);
        rt::check!(_cmp, V8_Fatal, c"handle_state_ == kRawPointers");
        rt::check!(!(*this).raw_bytecode_array_.base.is_null(), V8_Fatal, c"!raw_bytecode_array_.is_null()");
        (*this).raw_bytecode_array_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedFrame_iterator {
    pub position_: *mut TranslatedValue,
    pub input_index_: i32,
}

impl TranslatedFrame_iterator {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).position_ = (*p1).position_;
        (*this).input_index_ = (*p1).input_index_;
        this
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).input_index_ = (*this).input_index_.wrapping_add(1);
        TranslatedFrame::AdvanceIterator(&raw mut (*this).position_);
        this
    }

    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let original = Self::new((*this).position_, (*this).input_index_);
        (*this).input_index_ = (*this).input_index_.wrapping_add(1);
        TranslatedFrame::AdvanceIterator(&raw mut (*this).position_);
        original
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        // Ignore {input_index_} for equality.
        self.position_ == other.position_
    }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TranslatedValue { (*this).position_ }

    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut TranslatedValue { (*this).position_ }

    #[inline]
    pub unsafe fn op_arrow_const(self) -> *const TranslatedValue { self.position_ }

    #[inline]
    pub unsafe fn input_index(self) -> i32 { self.input_index_ }

    #[inline]
    pub unsafe fn new(position: *mut TranslatedValue, input_index: i32) -> Self {
        Self { position_: position, input_index_: input_index }
    }
}

impl TranslatedFrame {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> TranslatedFrame_iterator {
        TranslatedFrame_iterator::new(<base_SmallVector_fb147<TranslatedValue, 8>>::begin(&raw mut (*this).values_), 0)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> TranslatedFrame_iterator {
        TranslatedFrame_iterator::new(<base_SmallVector_fb147<TranslatedValue, 8>>::end(&raw mut (*this).values_), 0)
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut TranslatedValue {
        <base_SmallVector_fb147<TranslatedValue, 8>>::front(&raw mut (*this).values_)
    }

    /// Only for Kind == kJSToWasmBuiltinContinuation
    #[inline]
    pub unsafe fn wasm_call_return_kind(this: *const Self) -> __Cr_optional_15d95<u8> { (*this).return_kind_ }

    #[inline]
    pub unsafe fn wasm_function_index(this: *const Self) -> i32 { (*this).wasm_function_index_ }

    #[inline]
    pub unsafe fn ctor_Kind(
        this: *mut Self,
        kind: TranslatedFrame_Kind,
        raw_shared_info: internal_Tagged_c3d49<SharedFunctionInfo>,
        raw_bytecode_array: internal_Tagged_c3d49<BytecodeArray>,
        height: u32,
        return_value_offset: i32,
        return_value_count: i32,
    ) {
        (*this).kind_ = kind;
        (*this).bytecode_offset_ = BytecodeOffset::None_();
        (*this).raw_shared_info_ = raw_shared_info;
        (*this).raw_bytecode_array_ = raw_bytecode_array;
        (*this).height_ = height;
        (*this).return_value_offset_ = return_value_offset;
        (*this).return_value_count_ = return_value_count;
        (*this).formal_parameter_count_ = -1;
        (*this).handle_state_ = Self::kRawPointers;
        <base_SmallVector_fb147<TranslatedValue, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).values_);
        (*this).return_kind_ = __Cr_optional_15d95::<u8>::__Cr_new_7944d();
        (*this).wasm_function_index_ = -1;
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, value: *const TranslatedValue) {
        <base_SmallVector_fb147<TranslatedValue, 8>>::base_push_back_T_935c9(&raw mut (*this).values_, *value);
    }

    #[inline]
    pub unsafe fn ValueAt(this: *mut Self, index: i32) -> *mut TranslatedValue {
        <base_SmallVector_fb147<TranslatedValue, 8>>::op_index(&raw mut (*this).values_, index as usize)
    }
}

/// Object references are stored as either raw pointers (before Handlify is
/// called) or handles (afterward).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedFrame_Union_422 {
    pub raw_shared_info_: internal_Tagged_c3d49<SharedFunctionInfo>,
}

impl TranslatedFrame_Union_422 {
    #[inline(always)]
    pub unsafe fn shared_info_(&self) -> *mut Handle<SharedFunctionInfo> {
        &raw const self.raw_shared_info_ as *mut Handle<SharedFunctionInfo>
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedFrame_Union_426 {
    pub raw_bytecode_array_: internal_Tagged_c3d49<BytecodeArray>,
}

impl TranslatedFrame_Union_426 {
    #[inline(always)]
    pub unsafe fn bytecode_array_(&self) -> *mut Handle<BytecodeArray> {
        &raw const self.raw_bytecode_array_ as *mut Handle<BytecodeArray>
    }
}

pub type TranslatedFrame_HandleState = u32;
impl TranslatedFrame {
    pub const kRawPointers: TranslatedFrame_HandleState = 0;
    pub const kHandles: TranslatedFrame_HandleState = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationLiteralProvider {
    pub literals_on_heap_: internal_Tagged_c3d49<DeoptimizationLiteralArray>,
    pub literals_off_heap_: vector_DeoptimizationLiteral,
}

impl rt::Destroy for DeoptimizationLiteralProvider {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeoptimizationLiteralProvider) { DeoptimizationLiteralProvider::dtor(this) }
}

impl DeoptimizationLiteralProvider {
    #[inline]
    pub unsafe fn get_on_heap_literals(this: *const Self) -> internal_Tagged_c3d49<DeoptimizationLiteralArray> {
        (*this).literals_on_heap_
    }
}

// Auxiliary class for translating deoptimization values.
// Typical usage sequence:
//
// 1. Construct the instance. This will involve reading out the translations
//    and resolving them to values using the supplied frame pointer and
//    machine state (registers). This phase is guaranteed not to allocate
//    and not to use any HandleScope. Any object pointers will be stored raw.
//
// 2. Handlify pointers. This will convert all the raw pointers to handles.
//
// 3. Reading out the frame values.
//
// Note: After the instance is constructed, it is possible to iterate over
// the values eagerly.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedState {
    pub purpose_: TranslatedState_Purpose,
    pub frames_: base_SmallVector_fb147<TranslatedFrame, 3>,
    pub isolate_: *mut Isolate,
    pub stack_frame_pointer_: usize,
    pub formal_parameter_count_: u32,
    pub actual_argument_count_: u32,
    pub object_positions_: vector_ObjectPosition,
    pub feedback_vector_handle_: Handle<FeedbackVector>,
    pub feedback_vector_: internal_Tagged_c3d49<FeedbackVector>,
    pub feedback_slot_: FeedbackSlot,
}

impl rt::Destroy for TranslatedState {
    #[inline(always)]
    unsafe fn destroy(this: *mut TranslatedState) { TranslatedState::dtor(this) }
}

impl TranslatedState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ObjectPosition::__Cr_dtor_6810b(&raw mut (*this).object_positions_);
        <base_SmallVector_fb147<TranslatedFrame, 3>>::base_dtor_be05c(&raw mut (*this).frames_);
    }

    // There are two constructors, each for a different purpose:

    /// The default constructor is for the purpose of deoptimizing an optimized
    /// frame (replacing it with one or several unoptimized frames). It is used by
    /// the Deoptimizer.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).purpose_ = Self::kDeoptimization;
        <base_SmallVector_fb147<TranslatedFrame, 3>>::ctor::<{ base_kInlineSize_c63ae }>(&raw mut (*this).frames_);
        (*this).isolate_ = std::ptr::null_mut::<Isolate>();
        (*this).stack_frame_pointer_ = kNullAddress;
        (*this).object_positions_ = vector_ObjectPosition::new();
        (*this).feedback_vector_handle_ = Handle::<FeedbackVector>::new();
        (*this).feedback_vector_ = <internal_Tagged_c3d49<FeedbackVector>>::new();
        (*this).feedback_slot_ = FeedbackSlot::new();
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut TranslatedFrame {
        <base_SmallVector_fb147<TranslatedFrame, 3>>::begin(&raw mut (*this).frames_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut TranslatedFrame {
        <base_SmallVector_fb147<TranslatedFrame, 3>>::end(&raw mut (*this).frames_)
    }

    #[inline]
    pub unsafe fn frames(this: *mut Self) -> *mut base_SmallVector_fb147<TranslatedFrame, 3> {
        &raw mut (*this).frames_
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }
}

/// See the description of the constructors for an explanation of the two
/// purposes. The only actual difference is that in the kFrameInspection case
/// extra work is needed to not violate assumptions made by left-trimming.  For
/// details, see the code around ReplaceElementsArrayWithCopy.
pub type TranslatedState_Purpose = u32;
impl TranslatedState {
    pub const kDeoptimization: TranslatedState_Purpose = 0;
    pub const kFrameInspection: TranslatedState_Purpose = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedState_ObjectPosition {
    pub frame_index_: i32,
    pub value_index_: i32,
}

/// Return kind encoding for a Wasm function returning void.
pub const kNoWasmReturnKind: i32 = -1;
