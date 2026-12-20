// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter-generator-tsa.cc

use crate::include::v8_internal::{SmiValuesAre32Bits, kHeapObjectTag};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::logging::{FatalNoSecurityImpact, kUnimplementedCodeMessage};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::VectorOf_265;
use crate::src::builtins::copies::lib::source_location::__Cr_source_location___impl_value_f4da0;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::Assembler_e670;
use crate::src::builtins::number_builtins_reducer::NumberBuiltinsReducer_5626;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{CallInterfaceDescriptor, InterpreterDispatchDescriptor};
use crate::src::codegen::turboshaft_builtins_assembler::{BuiltinsReducer_3ab1, FeedbackCollectorReducer_35d3};
use crate::src::common::globals::{kSystemPointerSize, kUnaryEmbeddedFeedbackOperandIndex};
use crate::src::compiler::code_assembler::CodeAssembler_MessageWithSourceLocation;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, CatchScopeImpl, GraphEmitter_b11c, ReducerBase, Var, Var_Word64_4820,
};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    CallTarget, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, OptionalOpIndex, V, WordWithBits, op_eq,
};
use crate::src::compiler::turboshaft::operations::{LoadOp_Kind, TSCallDescriptor};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::execution::isolate::Isolate;
use crate::src::interpreter::bytecode_operands::{
    ImplicitRegisterUse, OperandScale, implicit_register_use, op_or, operand_scale,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::interpreter::interpreter::BytecodeHandlerData;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeHandlerReducer_57de {
    pub base: BuiltinsReducer_3ab1,
    pub isolate_: *mut Isolate,
    pub graph_zone_: *mut ZoneWithName,
    pub data_: *mut BytecodeHandlerData,
    /// TODO(nicohartmann): Replace with Var<T>s.
    pub bytecode_offset_parameter_: OpIndex,
    pub dispatch_table_parameter_: OpIndex,
    pub accumulator_: Var<Object, Assembler_e670>,
    pub interpreted_frame_pointer_: Var_Word64_4820,
    pub bytecode_offset_: Var_Word64_4820,
    pub bytecode_array_: Var<Object, Assembler_e670>,
    pub dispatch_table_: Var_Word64_4820,
}

impl BytecodeHandlerReducer_57de {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BuiltinsReducer_3ab1::ctor(this as *mut BuiltinsReducer_3ab1);
        (*this).isolate_ = PipelineData::isolate(Assembler_e670::data(Self::Asm(this)));
        (*this).graph_zone_ = PipelineData::graph_zone(Assembler_e670::data(Self::Asm(this)));
        (*this).data_ = __Cr_optional_15d95::<BytecodeHandlerData>::__Cr_op_deref_67575(
            PipelineData::bytecode_handler_data(Assembler_e670::data(Self::Asm(this))),
        );
        (*this).bytecode_offset_parameter_ = OpIndex::new();
        (*this).dispatch_table_parameter_ = OpIndex::new();
        (*this).accumulator_ = Var::<Object, Assembler_e670>::new_c550(this);
        (*this).interpreted_frame_pointer_ = Var_Word64_4820::new_d7c2(this);
        (*this).bytecode_offset_ = Var_Word64_4820::new_d7c2(this);
        (*this).bytecode_array_ = Var::<Object, Assembler_e670>::new_c550(this);
        (*this).dispatch_table_ = Var_Word64_4820::new_d7c2(this);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_e670 {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut Assembler_e670
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // If the following check fails the handler does not use the
        // accumulator in the way described in the bytecode definitions in
        // bytecodes.h.
        BuiltinsReducer_3ab1::dtor(this as *mut BuiltinsReducer_3ab1);
    }

    #[inline]
    pub unsafe fn InitializeParameters(
        this: *mut Self,
        accumulator: V<Object>,
        bytecode_array: V<BytecodeArray>,
        bytecode_offset: V<WordWithBits<64>>,
        dispatch_table: V<WordWithBits<64>>,
    ) {
        Var::<Object, Assembler_e670>::turboshaft_op_assign_T_906ed(&raw mut (*this).accumulator_, accumulator);
        Var::<Object, Assembler_e670>::turboshaft_op_assign_T_906ed(
            &raw mut (*this).bytecode_array_,
            V::<Object>::new_T::<BytecodeArray>(bytecode_array),
        );
        Var_Word64_4820::turboshaft_op_assign_ConstOrV_Word64_usize_1664f(
            &raw mut (*this).bytecode_offset_,
            ConstOrV_Word64_usize::new_Word64(bytecode_offset),
        );
        Var_Word64_4820::turboshaft_op_assign_ConstOrV_Word64_usize_1664f(
            &raw mut (*this).dispatch_table_,
            ConstOrV_Word64_usize::new_Word64(dispatch_table),
        );
    }

    #[inline]
    pub unsafe fn GetAccumulator(this: *mut Self) -> V<Object> {
        Self::TrackRegisterUse(this, implicit_register_use::kReadAccumulator);
        Var::<Object, Assembler_e670>::turboshaft_to_V_Object_Object_const_1055_56a4e(&raw const (*this).accumulator_)
    }

    #[inline]
    pub unsafe fn SetAccumulator(this: *mut Self, value: V<Object>) {
        Self::TrackRegisterUse(this, implicit_register_use::kWriteAccumulator);
        Var::<Object, Assembler_e670>::turboshaft_op_assign_T_906ed(&raw mut (*this).accumulator_, value);
    }

    #[inline]
    pub unsafe fn GetContext(this: *mut Self) -> V<Context> {
        V::<Context>::Cast_T::<Object>(Self::LoadRegister(this, Register::current_context()))
    }

    #[inline]
    pub unsafe fn Dispatch(this: *mut Self) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_CodeComment_MessageWithSourceLocation_4759_8b060(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, CodeAssembler_MessageWithSourceLocation::new(c"========= Dispatch".as_ptr(), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f4da0.p() })));
        let target_offset = Self::Advance(this, ConstOrV_Word64_usize::new(Self::CurrentBytecodeSize(this) as usize));
        let target_bytecode = Self::LoadBytecode(this, target_offset);
        Self::DispatchToBytecodeWithOptionalStarLookahead(this, target_bytecode);
    }

    #[inline]
    pub unsafe fn DispatchToBytecodeWithOptionalStarLookahead(this: *mut Self, target_bytecode: V<WordWithBits<64>>) {
        if Bytecodes::IsStarLookahead((*(*this).data_).bytecode, Self::operand_scale(this)) {
            Self::StarDispatchLookahead(this, target_bytecode);
        }
        Self::DispatchToBytecode(this, target_bytecode, Self::BytecodeOffset(this));
    }

    #[inline]
    pub unsafe fn DispatchToBytecode(
        this: *mut Self,
        target_bytecode: V<WordWithBits<64>>,
        new_bytecode_offset: V<WordWithBits<64>>,
    ) {
        let target_code_entry = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_LoadOffHeap_OpIndex_OptionalOpIndex_i32_MemoryRepresentatio_579e6(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, Self::DispatchTablePointer(this).base, OptionalOpIndex::new_OpIndex(target_bytecode.base), 0, MemoryRepresentation::UintPtr()));
        Self::DispatchToBytecodeHandlerEntry(this, target_code_entry, new_bytecode_offset);
    }

    #[inline]
    pub unsafe fn DispatchToBytecodeHandlerEntry(
        this: *mut Self,
        handler_entry: V<WordWithBits<64>>,
        bytecode_offset: V<WordWithBits<64>>,
    ) {
        Self::TailCallBytecodeDispatch_V_Object_b058(
            this,
            &InterpreterDispatchDescriptor::new().base.base,
            handler_entry,
            Var::<Object, Assembler_e670>::turboshaft_Get_const_5ddd3(&raw const (*this).accumulator_),
            bytecode_offset,
            Self::BytecodeArrayTaggedPointer(this),
            Self::DispatchTablePointer(this),
        );
    }

    #[inline]
    pub unsafe fn StarDispatchLookahead(this: *mut Self, target_bytecode: V<WordWithBits<64>>) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    #[inline]
    pub unsafe fn TailCallBytecodeDispatch_V_Object_b058(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: V<WordWithBits<64>>,
        args: V<Object>,
        args_4: V<WordWithBits<64>>,
        args_5: V<BytecodeArray>,
        args_6: V<WordWithBits<64>>,
    ) {
        let call_descriptor = Linkage::GetBytecodeDispatchCallDescriptor(
            ZoneWithName::to_Zone_ptr((*this).graph_zone_),
            descriptor,
            (*descriptor).GetStackParameterCount(),
        );
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            ZoneWithName::to_Zone_ptr((*this).graph_zone_),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let mut t_1 = rt::room!([OpIndex; 4]);
        *(&raw mut t_1 as *mut OpIndex) = args.base;
        *(&raw mut t_1 as *mut OpIndex).add(1) = args_4.base;
        *(&raw mut t_1 as *mut OpIndex).add(2) = args_5.base;
        *(&raw mut t_1 as *mut OpIndex).add(3) = args_6.base;
        let arguments = initializer_list::<OpIndex> { __begin_: &raw mut t_1 as *const OpIndex, __size_: 4 };
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_TailCall_V_CallTarget_Vector_const_OpIndex_TSCallDescrip_c1352(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(target), VectorOf_265::<OpIndex>(arguments), ts_call_descriptor);
    }

    #[inline]
    pub unsafe fn Advance(this: *mut Self, delta: ConstOrV_Word64_usize) -> V<WordWithBits<64>> {
        let next_offset = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0c751(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(Self::BytecodeOffset(this)), delta);
        Var_Word64_4820::turboshaft_op_assign_ConstOrV_Word64_usize_1664f(
            &raw mut (*this).bytecode_offset_,
            ConstOrV_Word64_usize::new_Word64(next_offset),
        );
        next_offset
    }

    #[inline]
    pub unsafe fn LoadRegister(this: *mut Self, reg: Register) -> V<Object> {
        let offset = reg.ToOperand().wrapping_mul(kSystemPointerSize);
        V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_LoadOffHeap_OpIndex_i32_MemoryRepresentation_18ea0(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, Self::GetInterpretedFramePointer(this).base, offset, MemoryRepresentation::AnyTagged()))
    }

    #[inline]
    pub unsafe fn GetInterpretedFramePointer(this: *mut Self) -> V<WordWithBits<64>> {
        if !Var_Word64_4820::turboshaft_Get_const_5ddd3(&raw const (*this).interpreted_frame_pointer_).base.valid() {
            Var_Word64_4820::turboshaft_op_assign_ConstOrV_Word64_usize_1664f(
                &raw mut (*this).interpreted_frame_pointer_,
                ConstOrV_Word64_usize::new_Word64(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ParentFramePointer_82e0d(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                    ),
                ),
            );
        } else if Bytecodes::MakesCallAlongCriticalPath((*(*this).data_).bytecode)
            && (*(*this).data_).made_call
            && (*(*this).data_).reloaded_frame_ptr
        {
            Var_Word64_4820::turboshaft_op_assign_ConstOrV_Word64_usize_1664f(
                &raw mut (*this).interpreted_frame_pointer_,
                ConstOrV_Word64_usize::new_Word64(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ParentFramePointer_82e0d(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                    ),
                ),
            );
            (*(*this).data_).reloaded_frame_ptr = true;
        }
        Var_Word64_4820::turboshaft_to_V_Word64_Word64_const_1055_98130(&raw const (*this).interpreted_frame_pointer_)
    }

    #[inline]
    pub unsafe fn BytecodeOffset(this: *mut Self) -> V<WordWithBits<64>> {
        if Bytecodes::MakesCallAlongCriticalPath((*(*this).data_).bytecode)
            && (*(*this).data_).made_call
            && op_eq(
                Var_Word64_4820::turboshaft_to_OptionalOpIndex_const_0e566(&raw const (*this).bytecode_offset_),
                (*this).bytecode_offset_parameter_,
            )
        {
            Var_Word64_4820::turboshaft_op_assign_ConstOrV_Word64_usize_1664f(
                &raw mut (*this).bytecode_offset_,
                ConstOrV_Word64_usize::new_Word64(Self::ReloadBytecodeOffset(this)),
            );
        }
        Var_Word64_4820::turboshaft_to_V_Word64_Word64_const_1055_98130(&raw const (*this).bytecode_offset_)
    }

    #[inline]
    pub unsafe fn ReloadBytecodeOffset(this: *mut Self) -> V<WordWithBits<64>> {
        let offset = Self::LoadAndUntagRegister(this, Register::bytecode_offset());
        if Self::operand_scale(this) == operand_scale::kSingle {
            return offset;
        }
        // Add one to the offset such that it points to the actual bytecode rather
        // than the Wide / ExtraWide prefix bytecode.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0c751(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(offset), ConstOrV_Word64_usize::new(1))
    }

    #[inline]
    pub unsafe fn LoadBytecode(this: *mut Self, bytecode_offset: V<WordWithBits<64>>) -> V<WordWithBits<64>> {
        let bytecode = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_67247(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, Self::BytecodeArrayTaggedPointer(this).base, OptionalOpIndex::new_OpIndex(bytecode_offset.base), LoadOp_Kind::TaggedBase(), MemoryRepresentation::Uint8(), kHeapObjectTag, 0));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_82d7e(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            bytecode,
        )
    }

    #[inline]
    pub unsafe fn LoadAndUntagRegister(this: *mut Self, reg: Register) -> V<WordWithBits<64>> {
        let base = Self::GetInterpretedFramePointer(this);
        let mut index = reg.ToOperand().wrapping_mul(kSystemPointerSize);
        if SmiValuesAre32Bits() {
            index = index.wrapping_add(4);
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_31c9c(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_LoadOffHeap_OpIndex_i32_MemoryRepresentation_18ea0(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base.base, index, MemoryRepresentation::Int32())))
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_31c9c(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_UntagSmi_V_Smi_7481d(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, V::<Smi>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_LoadOffHeap_OpIndex_i32_MemoryRepresentation_18ea0(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base.base, index, MemoryRepresentation::TaggedSigned())))))
        }
    }

    /// TODO(nicohartmann): Consider providing a V<ExternalReference>.
    #[inline]
    pub unsafe fn DispatchTablePointer(this: *mut Self) -> V<WordWithBits<64>> {
        if Bytecodes::MakesCallAlongCriticalPath((*(*this).data_).bytecode)
            && (*(*this).data_).made_call
            && op_eq(
                Var_Word64_4820::turboshaft_to_OptionalOpIndex_const_0e566(&raw const (*this).dispatch_table_),
                (*this).dispatch_table_parameter_,
            )
        {
            Var_Word64_4820::turboshaft_op_assign_ConstOrV_Word64_usize_1664f(&raw mut (*this).dispatch_table_, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ExternalConstant_ExternalReference_767bf(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ExternalReference::interpreter_dispatch_table_address((*this).isolate_))));
        }
        Var_Word64_4820::turboshaft_to_V_Word64_Word64_const_1055_98130(&raw const (*this).dispatch_table_)
    }

    #[inline]
    pub unsafe fn BytecodeArrayTaggedPointer(this: *mut Self) -> V<BytecodeArray> {
        // Force a re-load of the bytecode array after every call in case the
        // debugger has been activated.
        if !(*(*this).data_).bytecode_array_valid {
            Var::<Object, Assembler_e670>::turboshaft_op_assign_T_906ed(
                &raw mut (*this).bytecode_array_,
                Self::LoadRegister(this, Register::bytecode_array()),
            );
            (*(*this).data_).bytecode_array_valid = true;
        }
        V::<BytecodeArray>::Cast(Var::<Object, Assembler_e670>::turboshaft_to_OpIndex_const_02f53(
            &raw const (*this).bytecode_array_,
        ))
    }

    #[inline]
    pub unsafe fn OperandOffset(this: *const Self, operand_index: i32) -> i32 {
        Bytecodes::GetOperandOffset(Self::bytecode(this), operand_index, Self::operand_scale(this))
    }

    #[inline]
    pub unsafe fn bytecode(this: *const Self) -> Bytecode { (*(*this).data_).bytecode }

    #[inline]
    pub unsafe fn operand_scale(this: *const Self) -> OperandScale { (*(*this).data_).operand_scale }

    #[inline]
    pub unsafe fn CurrentBytecodeSize(this: *const Self) -> i32 {
        Bytecodes::Size((*(*this).data_).bytecode, (*(*this).data_).operand_scale)
    }

    #[inline]
    pub unsafe fn TrackRegisterUse(this: *mut Self, use_: ImplicitRegisterUse) {
        (*(*this).data_).implicit_register_use = op_or((*(*this).data_).implicit_register_use, use_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberBuiltinsBytecodeHandlerAssembler {
    pub base: Assembler_e670,
}

impl NumberBuiltinsBytecodeHandlerAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Assembler_e670::dtor(this as *mut Assembler_e670); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut PipelineData, graph: *mut Graph, phase_zone: *mut Zone) {
        Assembler_e670::ctor(this as *mut Assembler_e670, data, graph, graph, phase_zone);
    }

    #[inline]
    pub unsafe fn EmitBytecodeHandlerProlog(this: *mut Self) {
        // Bind an entry block.
        Assembler_e670::Bind(
            NumberBuiltinsReducer_5626::Asm(&raw mut (*this).base.base_NumberBuiltinsReducer_5626),
            Assembler_e670::NewBlock(NumberBuiltinsReducer_5626::Asm(
                &raw mut (*this).base.base_NumberBuiltinsReducer_5626,
            )),
            SourceLocation::CurrentIfDebug(),
        );
        // Initialize parameters.
        let acc = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::Parameter_Object(
            &raw mut (*NumberBuiltinsReducer_5626::Asm(&raw mut (*this).base.base_NumberBuiltinsReducer_5626))
                .base_NumberBuiltinsReducer_5626
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            InterpreterDispatchDescriptor::kAccumulator,
            std::ptr::null::<i8>(),
        );
        let bytecode_offset = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::Parameter_Word64(
            &raw mut (*NumberBuiltinsReducer_5626::Asm(&raw mut (*this).base.base_NumberBuiltinsReducer_5626))
                .base_NumberBuiltinsReducer_5626
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            InterpreterDispatchDescriptor::kBytecodeOffset,
            std::ptr::null::<i8>(),
        );
        let bytecode_array = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::Parameter_BytecodeArray(
            &raw mut (*NumberBuiltinsReducer_5626::Asm(&raw mut (*this).base.base_NumberBuiltinsReducer_5626))
                .base_NumberBuiltinsReducer_5626
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            InterpreterDispatchDescriptor::kBytecodeArray,
            std::ptr::null::<i8>(),
        );
        let dispatch_table = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::Parameter_Word64(
            &raw mut (*NumberBuiltinsReducer_5626::Asm(&raw mut (*this).base.base_NumberBuiltinsReducer_5626))
                .base_NumberBuiltinsReducer_5626
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            InterpreterDispatchDescriptor::kDispatchTable,
            std::ptr::null::<i8>(),
        );
        BytecodeHandlerReducer_57de::InitializeParameters(
            &raw mut (*NumberBuiltinsReducer_5626::Asm(&raw mut (*this).base.base_NumberBuiltinsReducer_5626))
                .base_NumberBuiltinsReducer_5626
                .base,
            acc,
            bytecode_array,
            bytecode_offset,
            dispatch_table,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotAssemblerTS {
    pub base: NumberBuiltinsBytecodeHandlerAssembler,
}

impl rt::Destroy for BitwiseNotAssemblerTS {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotAssemblerTS) { BitwiseNotAssemblerTS::dtor(this) }
}

impl BitwiseNotAssemblerTS {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        data: *mut PipelineData,
        isolate: *mut Isolate,
        graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        NumberBuiltinsBytecodeHandlerAssembler::ctor(
            this as *mut NumberBuiltinsBytecodeHandlerAssembler,
            data,
            graph,
            phase_zone,
        );
    }

    pub unsafe fn GenerateBitwiseNotImpl(this: *mut Self) {
        let value = BytecodeHandlerReducer_57de::GetAccumulator(
            &raw mut (*this).base.base.base_NumberBuiltinsReducer_5626.base,
        );
        let context =
            BytecodeHandlerReducer_57de::GetContext(&raw mut (*this).base.base.base_NumberBuiltinsReducer_5626.base);
        FeedbackCollectorReducer_35d3::SetEmbeddedFeedback(&raw mut (*this).base.base.base_NumberBuiltinsReducer_5626.base.base.base, BytecodeHandlerReducer_57de::BytecodeArrayTaggedPointer(&raw mut (*this).base.base.base_NumberBuiltinsReducer_5626.base), AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0c751(&raw mut (*NumberBuiltinsReducer_5626::Asm(&raw mut (*this).base.base.base_NumberBuiltinsReducer_5626)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(BytecodeHandlerReducer_57de::BytecodeOffset(&raw mut (*this).base.base.base_NumberBuiltinsReducer_5626.base)), ConstOrV_Word64_usize::new(BytecodeHandlerReducer_57de::OperandOffset(&raw const (*this).base.base.base_NumberBuiltinsReducer_5626.base, kUnaryEmbeddedFeedbackOperandIndex) as usize)));
        let result = NumberBuiltinsReducer_5626::BitwiseNot(
            &raw mut (*this).base.base.base_NumberBuiltinsReducer_5626,
            context,
            value,
        );
        BytecodeHandlerReducer_57de::SetAccumulator(
            &raw mut (*this).base.base.base_NumberBuiltinsReducer_5626.base,
            result,
        );
        FeedbackCollectorReducer_35d3::UpdateFeedback(
            &raw mut (*this).base.base.base_NumberBuiltinsReducer_5626.base.base.base,
        );
        BytecodeHandlerReducer_57de::Dispatch(&raw mut (*this).base.base.base_NumberBuiltinsReducer_5626.base);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        NumberBuiltinsBytecodeHandlerAssembler::dtor(this as *mut NumberBuiltinsBytecodeHandlerAssembler);
    }
}

pub unsafe fn BitwiseNotAssemblerTS_Generate(
    data: *mut PipelineData,
    isolate: *mut Isolate,
    graph: *mut Graph,
    zone: *mut Zone,
) {
    rt::local!(assembler, BitwiseNotAssemblerTS);
    BitwiseNotAssemblerTS::ctor(assembler, data, isolate, graph, zone);
    let _assembler = rt::guard(assembler);
    NumberBuiltinsBytecodeHandlerAssembler::EmitBytecodeHandlerProlog(
        assembler as *mut NumberBuiltinsBytecodeHandlerAssembler,
    );
    let catch_block = Assembler_e670::NewBlock(assembler as *mut Assembler_e670);
    let _catch_scope = rt::scoped(CatchScopeImpl::<Assembler_e670>::new_Assembler_e670_ref(
        assembler as *mut Assembler_e670,
        catch_block,
    ));
    BitwiseNotAssemblerTS::GenerateBitwiseNotImpl(assembler);
    BuiltinsReducer_3ab1::EmitEpilog(
        &raw mut (*assembler).base.base.base_NumberBuiltinsReducer_5626.base.base,
        catch_block,
    );
}
