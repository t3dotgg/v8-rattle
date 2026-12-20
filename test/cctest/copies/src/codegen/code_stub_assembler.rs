// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-stub-assembler-inl.h, src/codegen/code-stub-assembler.h

use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::copies::src::codegen::tnode::{
    MachineRepresentationOf_Int32T, MachineRepresentationOf_IntPtrT, MachineTypeOf_Uint16T, MachineTypeOf_Uint8T,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{
    TNode_Context, TNode_Int32T, TNode_IntPtrT, TNode_JSAny, TNode_Object, TNode_RawPtrT, TNode_Smi, TNode_Uint16T,
    TNode_Uint8T, TNode_UintPtrT, TNode_Word32T, TNode_WordT,
};
use crate::src::common::globals::{ConvertReceiverMode, convert_receiver_mode, kDoubleSize};
use crate::src::compiler::code_assembler::CodeAssembler;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::test_::cctest::copies::src::base::bit_field::BitField_u32_3_3;

impl CodeStubAssembler {
    #[inline]
    pub unsafe fn Call_JSAny_TNode_Smi_da48(
        this: *mut Self,
        context: TNode_Context,
        callable: TNode_JSAny,
        mode: ConvertReceiverMode,
        receiver: TNode_JSAny,
        args: TNode_Smi,
        args_6: TNode_Smi,
        args_7: TNode_Smi,
        args_8: TNode_Smi,
    ) -> TNode_JSAny {
        if CodeAssembler::IsUndefinedConstant(this as *mut CodeAssembler, TNode_Object::new_JSAny(receiver))
            || CodeAssembler::IsNullConstant(this as *mut CodeAssembler, TNode_Object::new_JSAny(receiver))
        {
            return CodeAssembler::CallJS_TNode_Smi_b81b(
                this as *mut CodeAssembler,
                Builtins::Call(convert_receiver_mode::kNullOrUndefined),
                context,
                TNode_Object::new_JSAny(callable),
                receiver,
                args,
                args_6,
                args_7,
                args_8,
            );
        }
        Self::DCheckReceiver(this, mode, receiver);
        CodeAssembler::CallJS_TNode_Smi_b81b(
            this as *mut CodeAssembler,
            Builtins::Call(mode),
            context,
            TNode_Object::new_JSAny(callable),
            receiver,
            args,
            args_6,
            args_7,
            args_8,
        )
    }

    #[inline]
    pub unsafe fn Call_JSAny_TNode_Smi_2385(
        this: *mut Self,
        context: TNode_Context,
        callable: TNode_JSAny,
        receiver: TNode_JSAny,
        args: TNode_Smi,
        args_5: TNode_Smi,
        args_6: TNode_Smi,
        args_7: TNode_Smi,
    ) -> TNode_JSAny {
        Self::Call_JSAny_TNode_Smi_da48(
            this,
            context,
            callable,
            convert_receiver_mode::kAny,
            receiver,
            args,
            args_5,
            args_6,
            args_7,
        )
    }

    #[inline]
    pub unsafe fn LoadBufferData_Uint16T(this: *mut Self, buffer: TNode_RawPtrT, offset: i32) -> TNode_Uint16T {
        CodeAssembler::UncheckedCast_Uint16T(
            this as *mut CodeAssembler,
            CodeAssembler::Load_Node_ptr(
                this as *mut CodeAssembler,
                MachineTypeOf_Uint16T::value,
                buffer.to_Node_ptr(),
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, offset as isize).to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn LoadBufferData_Uint8T(this: *mut Self, buffer: TNode_RawPtrT, offset: i32) -> TNode_Uint8T {
        CodeAssembler::UncheckedCast_Uint8T(
            this as *mut CodeAssembler,
            CodeAssembler::Load_Node_ptr(
                this as *mut CodeAssembler,
                MachineTypeOf_Uint8T::value,
                buffer.to_Node_ptr(),
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, offset as isize).to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn StoreRawArgument_Int32T(this: *mut Self, index: u32, value: TNode_Int32T) {
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            this as *mut CodeAssembler,
            MachineRepresentationOf_Int32T::value,
            CodeAssembler::IsolateField(this as *mut CodeAssembler, isolate_field_id::kRawArguments).to_Node_ptr(),
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, index.wrapping_mul(kDoubleSize as u32) as isize)
                .to_Node_ptr(),
            value.to_Node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn StoreRawArgument_IntPtrT(this: *mut Self, index: u32, value: TNode_IntPtrT) {
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            this as *mut CodeAssembler,
            MachineRepresentationOf_IntPtrT::value,
            CodeAssembler::IsolateField(this as *mut CodeAssembler, isolate_field_id::kRawArguments).to_Node_ptr(),
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, index.wrapping_mul(kDoubleSize as u32) as isize)
                .to_Node_ptr(),
            value.to_Node_ptr(),
        );
    }

    // Returns a node that contains a decoded (unsigned!) value of a bit
    // field |BitField| in |word|. Returns result as a word-size node.
    #[inline]
    pub unsafe fn DecodeWord_BitField_u32_3_3(this: *mut Self, word: TNode_WordT) -> TNode_UintPtrT {
        Self::DecodeWord(this, word, BitField_u32_3_3::kShift as u32, BitField_u32_3_3::kMask as usize)
    }

    // Returns a node that contains a decoded (unsigned!) value of a bit
    // field |BitField| in |word32|. Returns result as a word-size node.
    #[inline]
    pub unsafe fn DecodeWordFromWord32_BitField_u32_3_3(this: *mut Self, word32: TNode_Word32T) -> TNode_UintPtrT {
        Self::DecodeWord_BitField_u32_3_3(
            this,
            TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(this as *mut CodeAssembler, word32)),
        )
    }
}
