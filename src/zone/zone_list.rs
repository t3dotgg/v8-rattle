// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-list-inl.h, src/zone/zone-list.h

use crate::src::ast::ast::{
    CaseClause, ClassLiteralProperty, ClassLiteralStaticElement, Expression, ObjectLiteralProperty, Statement,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::variables::Variable;
use crate::src::base::vector::{
    Vector_CharacterRange, Vector_Instruction, Vector_bool, Vector_const_CharacterRange, Vector_const_Expression_ptr,
    Vector_const_ObjectLiteralProperty_ptr, Vector_const_Statement_ptr, Vector_const_Tree_ptr, Vector_const_u16,
    Vector_u16, Vector_u32, Vector_u8, base_Vector_const_AstRawString_ptr_20537,
    base_Vector_const_AstRawString_ptr_98f7f,
};
use crate::src::copies::lib::__algorithm::stable_sort::{
    __Cr_stable_sort_Tree_ptr_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Lambda_310_03e9d,
    __Cr_stable_sort_Tree_ptr_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Lambda_310_28c1f,
};
use crate::src::interpreter::bytecode_label::BytecodeLabels;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::parsing::parser::Parser_NamedImport;
use crate::src::regexp::experimental::experimental_bytecode::Instruction;
use crate::src::regexp::experimental::experimental_interpreter::{
    NfaInterpreter_u16_InterpreterThread, NfaInterpreter_u16_LookaroundInfo, NfaInterpreter_u8_InterpreterThread,
    NfaInterpreter_u8_LookaroundInfo,
};
use crate::src::regexp::regexp_ast::{BackReference, Capture, CharacterRange, TextElement, Tree};
use crate::src::regexp::regexp_compiler::{AlternativeGeneration, BoyerMoorePositionInfo};
use crate::src::regexp::regexp_compiler_tonode::Disjunction_SortConsecutiveAtoms_Lambda;
use crate::src::regexp::regexp_nodes::{Guard, GuardedAlternative};
use crate::src::utils::memcopy::MemCopy;
use crate::src::zone::zone::Zone;

impl ZoneList_bool {
    pub unsafe fn Add(this: *mut Self, element: bool, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_const_AstRawString_ptr {
    pub unsafe fn Add(this: *mut Self, element: *const AstRawString, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_const_NamedImport_ptr {
    pub unsafe fn Add(this: *mut Self, element: *const Parser_NamedImport, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_i32 {
    pub unsafe fn Add(this: *mut Self, element: i32, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_u32 {
    pub unsafe fn Add(this: *mut Self, element: u32, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_u16 {
    pub unsafe fn Add(this: *mut Self, element: u16, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_Vector_u8 {
    pub unsafe fn Add(this: *mut Self, element: *const Vector_u8, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            let to_2 = (*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize);
            *to_2 = *element;
        } else {
            Self::ResizeAdd(this, *element, zone);
        }
    }
}

impl ZoneList_Vector_u16 {
    pub unsafe fn Add(this: *mut Self, element: *const Vector_u16, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            let to_2 = (*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize);
            *to_2 = *element;
        } else {
            Self::ResizeAdd(this, *element, zone);
        }
    }
}

impl ZoneList_CaseClause_ptr {
    pub unsafe fn Add(this: *mut Self, element: *mut CaseClause, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_ClassLiteralProperty_ptr {
    pub unsafe fn Add(this: *mut Self, element: *mut ClassLiteralProperty, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_ClassLiteralStaticElement_ptr {
    pub unsafe fn Add(this: *mut Self, element: *mut ClassLiteralStaticElement, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_Expression_ptr {
    pub unsafe fn Add(this: *mut Self, element: *mut Expression, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_Statement_ptr {
    pub unsafe fn Add(this: *mut Self, element: *mut Statement, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_Variable_ptr {
    pub unsafe fn Add(this: *mut Self, element: *mut Variable, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_BytecodeLabels_ptr {
    pub unsafe fn Add(this: *mut Self, element: *mut BytecodeLabels, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_ValueNode_ptr {
    pub unsafe fn Add(this: *mut Self, element: *mut ValueNode, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl internal_ZoneList_InterpreterThread_1c8d5 {
    pub unsafe fn Add(this: *mut Self, element: *const NfaInterpreter_u8_InterpreterThread, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            NfaInterpreter_u8_InterpreterThread::op_assign(
                (*this).data_.offset({
                    let v_1 = (*this).length_;
                    (*this).length_ = v_1.wrapping_add(1);
                    v_1
                } as isize),
                element,
            );
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl internal_ZoneList_LookaroundInfo_19102 {
    pub unsafe fn Add(this: *mut Self, element: *const NfaInterpreter_u8_LookaroundInfo, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            let to_2 = (*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize);
            *to_2 = *element;
        } else {
            Self::ResizeAdd(this, *element, zone);
        }
    }
}

impl internal_ZoneList_InterpreterThread_de46f {
    pub unsafe fn Add(this: *mut Self, element: *const NfaInterpreter_u16_InterpreterThread, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            NfaInterpreter_u16_InterpreterThread::op_assign(
                (*this).data_.offset({
                    let v_1 = (*this).length_;
                    (*this).length_ = v_1.wrapping_add(1);
                    v_1
                } as isize),
                element,
            );
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl internal_ZoneList_LookaroundInfo_3d639 {
    pub unsafe fn Add(this: *mut Self, element: *const NfaInterpreter_u16_LookaroundInfo, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            let to_2 = (*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize);
            *to_2 = *element;
        } else {
            Self::ResizeAdd(this, *element, zone);
        }
    }
}

impl ZoneList_AlternativeGeneration_ptr {
    pub unsafe fn Add(this: *mut Self, element: *mut AlternativeGeneration, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_BackReference_ptr {
    pub unsafe fn Add(this: *mut Self, element: *mut BackReference, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_BoyerMoorePositionInfo_ptr {
    pub unsafe fn Add(this: *mut Self, element: *mut BoyerMoorePositionInfo, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_Capture_ptr {
    pub unsafe fn Add(this: *mut Self, element: *mut Capture, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_CharacterRange {
    pub unsafe fn Add(this: *mut Self, element: *const CharacterRange, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            let to_2 = (*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize);
            *to_2 = *element;
        } else {
            Self::ResizeAdd(this, *element, zone);
        }
    }
}

impl ZoneList_Guard_ptr {
    pub unsafe fn Add(this: *mut Self, element: *mut Guard, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_GuardedAlternative {
    pub unsafe fn Add(this: *mut Self, element: *const GuardedAlternative, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            let to_2 = (*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize);
            *to_2 = *element;
        } else {
            Self::ResizeAdd(this, *element, zone);
        }
    }
}

impl ZoneList_Instruction {
    pub unsafe fn Add(this: *mut Self, element: *const Instruction, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            let to_2 = (*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize);
            *to_2 = *element;
        } else {
            Self::ResizeAdd(this, *element, zone);
        }
    }
}

impl ZoneList_TextElement {
    pub unsafe fn Add(this: *mut Self, element: *const TextElement, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            let to_2 = (*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize);
            *to_2 = *element;
        } else {
            Self::ResizeAdd(this, *element, zone);
        }
    }
}

impl ZoneList_Tree_ptr {
    pub unsafe fn Add(this: *mut Self, element: *mut Tree, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }
}

impl ZoneList_const_AstRawString_ptr {
    pub unsafe fn AddAll_ZoneList_const_AstRawString_ptr_ref(this: *mut Self, other: *const Self, zone: *mut Zone) {
        Self::AddAll(this, Self::ToVector(other).to_Vector_const_AstRawString_ptr_const_AstRawString_ptr(), zone);
    }
}

impl ZoneList_CharacterRange {
    pub unsafe fn AddAll_ZoneList_CharacterRange_ref(this: *mut Self, other: *const Self, zone: *mut Zone) {
        Self::AddAll(this, Self::ToVector(other).to_Vector_const_CharacterRange_CharacterRange(), zone);
    }
}

impl ZoneList_const_AstRawString_ptr {
    pub unsafe fn AddAll(this: *mut Self, other: base_Vector_const_AstRawString_ptr_20537, zone: *mut Zone) {
        let length: i32 = other.length();
        if length == 0 {
            return;
        }
        let result_length: i32 = (*this).length_.wrapping_add(length);
        if (*this).capacity_ < result_length {
            Self::Resize(this, result_length, zone);
        }
        rt::memcpy(
            (*this).data_.offset((*this).length_ as isize) as *mut rt::c_void,
            other.begin() as *const rt::c_void,
            size_of::<*const AstRawString>().wrapping_mul(length as usize),
        );
        (*this).length_ = result_length;
    }
}

impl ZoneList_Expression_ptr {
    pub unsafe fn AddAll(this: *mut Self, other: Vector_const_Expression_ptr, zone: *mut Zone) {
        let length: i32 = other.length();
        if length == 0 {
            return;
        }
        let result_length: i32 = (*this).length_.wrapping_add(length);
        if (*this).capacity_ < result_length {
            Self::Resize(this, result_length, zone);
        }
        rt::memcpy(
            (*this).data_.offset((*this).length_ as isize) as *mut rt::c_void,
            other.begin() as *const rt::c_void,
            size_of::<*mut Expression>().wrapping_mul(length as usize),
        );
        (*this).length_ = result_length;
    }
}

impl ZoneList_ObjectLiteralProperty_ptr {
    pub unsafe fn AddAll(this: *mut Self, other: Vector_const_ObjectLiteralProperty_ptr, zone: *mut Zone) {
        let length: i32 = other.length();
        if length == 0 {
            return;
        }
        let result_length: i32 = (*this).length_.wrapping_add(length);
        if (*this).capacity_ < result_length {
            Self::Resize(this, result_length, zone);
        }
        rt::memcpy(
            (*this).data_.offset((*this).length_ as isize) as *mut rt::c_void,
            other.begin() as *const rt::c_void,
            size_of::<*mut ObjectLiteralProperty>().wrapping_mul(length as usize),
        );
        (*this).length_ = result_length;
    }
}

impl ZoneList_Statement_ptr {
    pub unsafe fn AddAll(this: *mut Self, other: Vector_const_Statement_ptr, zone: *mut Zone) {
        let length: i32 = other.length();
        if length == 0 {
            return;
        }
        let result_length: i32 = (*this).length_.wrapping_add(length);
        if (*this).capacity_ < result_length {
            Self::Resize(this, result_length, zone);
        }
        rt::memcpy(
            (*this).data_.offset((*this).length_ as isize) as *mut rt::c_void,
            other.begin() as *const rt::c_void,
            size_of::<*mut Statement>().wrapping_mul(length as usize),
        );
        (*this).length_ = result_length;
    }
}

impl ZoneList_CharacterRange {
    pub unsafe fn AddAll(this: *mut Self, other: Vector_const_CharacterRange, zone: *mut Zone) {
        let length: i32 = other.length();
        if length == 0 {
            return;
        }
        let result_length: i32 = (*this).length_.wrapping_add(length);
        if (*this).capacity_ < result_length {
            Self::Resize(this, result_length, zone);
        }
        rt::memcpy(
            (*this).data_.offset((*this).length_ as isize) as *mut rt::c_void,
            other.begin() as *const rt::c_void,
            size_of::<CharacterRange>().wrapping_mul(length as usize),
        );
        (*this).length_ = result_length;
    }
}

impl ZoneList_Tree_ptr {
    pub unsafe fn AddAll(this: *mut Self, other: Vector_const_Tree_ptr, zone: *mut Zone) {
        let length: i32 = other.length();
        if length == 0 {
            return;
        }
        let result_length: i32 = (*this).length_.wrapping_add(length);
        if (*this).capacity_ < result_length {
            Self::Resize(this, result_length, zone);
        }
        rt::memcpy(
            (*this).data_.offset((*this).length_ as isize) as *mut rt::c_void,
            other.begin() as *const rt::c_void,
            size_of::<*mut Tree>().wrapping_mul(length as usize),
        );
        (*this).length_ = result_length;
    }
}

impl ZoneList_bool {
    // Use two layers of inlining so that the non-inlined function can
    // use the same implementation as the inlined version.
    pub unsafe fn ResizeAdd(this: *mut Self, element: bool, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_const_AstRawString_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *const AstRawString, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_const_NamedImport_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *const Parser_NamedImport, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_i32 {
    pub unsafe fn ResizeAdd(this: *mut Self, element: i32, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_u32 {
    pub unsafe fn ResizeAdd(this: *mut Self, element: u32, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_u16 {
    pub unsafe fn ResizeAdd(this: *mut Self, element: u16, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_Vector_u8 {
    pub unsafe fn ResizeAdd(this: *mut Self, element: Vector_u8, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_Vector_u16 {
    pub unsafe fn ResizeAdd(this: *mut Self, element: Vector_u16, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_CaseClause_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *mut CaseClause, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_ClassLiteralProperty_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *mut ClassLiteralProperty, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_ClassLiteralStaticElement_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *mut ClassLiteralStaticElement, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_Expression_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *mut Expression, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_Statement_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *mut Statement, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_Variable_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *mut Variable, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_BytecodeLabels_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *mut BytecodeLabels, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_ValueNode_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *mut ValueNode, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl internal_ZoneList_InterpreterThread_1c8d5 {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *const NfaInterpreter_u8_InterpreterThread, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl internal_ZoneList_LookaroundInfo_19102 {
    pub unsafe fn ResizeAdd(this: *mut Self, element: NfaInterpreter_u8_LookaroundInfo, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl internal_ZoneList_InterpreterThread_de46f {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *const NfaInterpreter_u16_InterpreterThread, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl internal_ZoneList_LookaroundInfo_3d639 {
    pub unsafe fn ResizeAdd(this: *mut Self, element: NfaInterpreter_u16_LookaroundInfo, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_AlternativeGeneration_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *mut AlternativeGeneration, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_BackReference_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *mut BackReference, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_BoyerMoorePositionInfo_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *mut BoyerMoorePositionInfo, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_Capture_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *mut Capture, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_CharacterRange {
    pub unsafe fn ResizeAdd(this: *mut Self, element: CharacterRange, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_Guard_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *mut Guard, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_GuardedAlternative {
    pub unsafe fn ResizeAdd(this: *mut Self, element: GuardedAlternative, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_Instruction {
    pub unsafe fn ResizeAdd(this: *mut Self, element: Instruction, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_TextElement {
    pub unsafe fn ResizeAdd(this: *mut Self, element: TextElement, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_Tree_ptr {
    pub unsafe fn ResizeAdd(this: *mut Self, element: *mut Tree, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }
}

impl ZoneList_bool {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: bool, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_const_AstRawString_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *const AstRawString, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_const_NamedImport_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *const Parser_NamedImport, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_i32 {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: i32, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_u32 {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: u32, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_u16 {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: u16, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_Vector_u8 {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: Vector_u8, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_Vector_u16 {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: Vector_u16, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_CaseClause_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *mut CaseClause, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_ClassLiteralProperty_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *mut ClassLiteralProperty, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_ClassLiteralStaticElement_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *mut ClassLiteralStaticElement, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_Expression_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *mut Expression, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_Statement_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *mut Statement, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_Variable_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *mut Variable, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_BytecodeLabels_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *mut BytecodeLabels, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_ValueNode_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *mut ValueNode, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl internal_ZoneList_InterpreterThread_1c8d5 {
    pub unsafe fn ResizeAddInternal(
        this: *mut Self,
        element: *const NfaInterpreter_u8_InterpreterThread,
        zone: *mut Zone,
    ) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = *element;
        Self::Resize(this, new_capacity, zone);
        NfaInterpreter_u8_InterpreterThread::op_assign(
            (*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize),
            &raw const temp,
        );
    }
}

impl internal_ZoneList_LookaroundInfo_19102 {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: NfaInterpreter_u8_LookaroundInfo, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl internal_ZoneList_InterpreterThread_de46f {
    pub unsafe fn ResizeAddInternal(
        this: *mut Self,
        element: *const NfaInterpreter_u16_InterpreterThread,
        zone: *mut Zone,
    ) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = *element;
        Self::Resize(this, new_capacity, zone);
        NfaInterpreter_u16_InterpreterThread::op_assign(
            (*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize),
            &raw const temp,
        );
    }
}

impl internal_ZoneList_LookaroundInfo_3d639 {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: NfaInterpreter_u16_LookaroundInfo, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_AlternativeGeneration_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *mut AlternativeGeneration, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_BackReference_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *mut BackReference, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_BoyerMoorePositionInfo_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *mut BoyerMoorePositionInfo, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_Capture_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *mut Capture, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_CharacterRange {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: CharacterRange, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_Guard_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *mut Guard, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_GuardedAlternative {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: GuardedAlternative, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_Instruction {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: Instruction, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_TextElement {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: TextElement, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_Tree_ptr {
    pub unsafe fn ResizeAddInternal(this: *mut Self, element: *mut Tree, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::Resize(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }
}

impl ZoneList_bool {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_bool_bool_array(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<bool>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_const_AstRawString_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_d3b9(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*const AstRawString>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_const_NamedImport_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_710a(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*const Parser_NamedImport>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_i32 {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_i32_i32_array(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<i32>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_u32 {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_u32_u32_array(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<u32>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_u16 {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_u16_u16_array(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<u16>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_Vector_u8 {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_Vector_u8_Vector_u8_array(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<Vector_u8>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_Vector_u16 {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_Vector_u16_Vector_u16_array(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<Vector_u16>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_CaseClause_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_CaseClause_ptr_e3a7(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*mut CaseClause>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_ClassLiteralProperty_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_54dc(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*mut ClassLiteralProperty>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_ClassLiteralStaticElement_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_684f(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*mut ClassLiteralStaticElement>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_Expression_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_Expression_ptr_d867(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*mut Expression>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_ObjectLiteralProperty_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_5e04(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*mut ObjectLiteralProperty>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_Statement_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_Statement_ptr_41d9(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*mut Statement>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_Variable_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_Variable_ptr_Variable_ptr_array(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*mut Variable>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_BytecodeLabels_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_581d(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*mut BytecodeLabels>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_ValueNode_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_ValueNode_ptr_4166(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*mut ValueNode>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl internal_ZoneList_InterpreterThread_1c8d5 {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_5b5f(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<NfaInterpreter_u8_InterpreterThread>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl internal_ZoneList_LookaroundInfo_19102 {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_LookaroundInfo_017d(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<NfaInterpreter_u8_LookaroundInfo>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl internal_ZoneList_InterpreterThread_de46f {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_081f(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<NfaInterpreter_u16_InterpreterThread>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl internal_ZoneList_LookaroundInfo_3d639 {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_LookaroundInfo_09e1(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<NfaInterpreter_u16_LookaroundInfo>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_AlternativeGeneration_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_6ac4(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*mut AlternativeGeneration>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_BackReference_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_cad6(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*mut BackReference>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_BoyerMoorePositionInfo_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_7cd9(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*mut BoyerMoorePositionInfo>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_Capture_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_Capture_ptr_Capture_ptr_array(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*mut Capture>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_CharacterRange {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_CharacterRange_858b(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<CharacterRange>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_Guard_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_Guard_ptr_Guard_ptr_array(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*mut Guard>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_GuardedAlternative {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_c802(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<GuardedAlternative>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_Instruction {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data =
            Zone::internal_AllocateArray_Instruction_Instruction_array_usize_115_19c36(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<Instruction>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_TextElement {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_TextElement_TextElement_array(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<TextElement>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_Tree_ptr {
    pub unsafe fn Resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::AllocateArray_Tree_ptr_Tree_ptr_array(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<*mut Tree>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }
}

impl ZoneList_bool {
    pub unsafe fn AddBlock(this: *mut Self, value: bool, count: i32, zone: *mut Zone) -> Vector_bool {
        let start = (*this).length_;
        for _ in 0..count {
            Self::Add(this, value, zone);
        }
        Vector_bool::new_bool_ptr((*this).data_.offset(start as isize), count as usize)
    }

    pub unsafe fn Set(this: *mut Self, index: i32, elm: bool) { *(*this).data_.offset(index as isize) = elm; }
}

impl ZoneList_Statement_ptr {
    pub unsafe fn Set(this: *mut Self, index: i32, elm: *mut Statement) { *(*this).data_.offset(index as isize) = elm; }
}

impl internal_ZoneList_LookaroundInfo_19102 {
    pub unsafe fn Set(this: *mut Self, index: i32, elm: NfaInterpreter_u8_LookaroundInfo) {
        *(*this).data_.offset(index as isize) = elm;
    }
}

impl internal_ZoneList_LookaroundInfo_3d639 {
    pub unsafe fn Set(this: *mut Self, index: i32, elm: NfaInterpreter_u16_LookaroundInfo) {
        *(*this).data_.offset(index as isize) = elm;
    }
}

impl ZoneList_Tree_ptr {
    pub unsafe fn Set(this: *mut Self, index: i32, elm: *mut Tree) { *(*this).data_.offset(index as isize) = elm; }
}

impl ZoneList_Statement_ptr {
    pub unsafe fn InsertAt(this: *mut Self, index: i32, elm: *const *mut Statement, zone: *mut Zone) {
        Self::Add(this, *elm, zone);
        let mut i: i32 = (*this).length_.wrapping_sub(1);
        while i > index {
            *(*this).data_.offset(i as isize) = *(*this).data_.offset(i.wrapping_sub(1) as isize);
            i = i.wrapping_sub(1);
        }
        *(*this).data_.offset(index as isize) = *elm;
    }
}

impl internal_ZoneList_InterpreterThread_1c8d5 {
    pub unsafe fn Remove(this: *mut Self, mut i: i32) -> NfaInterpreter_u8_InterpreterThread {
        let element = *Self::at(this, i);
        (*this).length_ = (*this).length_.wrapping_sub(1);
        while i < (*this).length_ {
            NfaInterpreter_u8_InterpreterThread::op_assign(
                (*this).data_.offset(i as isize),
                (*this).data_.offset(i.wrapping_add(1) as isize),
            );
            i = i.wrapping_add(1);
        }
        element
    }
}

impl internal_ZoneList_InterpreterThread_de46f {
    pub unsafe fn Remove(this: *mut Self, mut i: i32) -> NfaInterpreter_u16_InterpreterThread {
        let element = *Self::at(this, i);
        (*this).length_ = (*this).length_.wrapping_sub(1);
        while i < (*this).length_ {
            NfaInterpreter_u16_InterpreterThread::op_assign(
                (*this).data_.offset(i as isize),
                (*this).data_.offset(i.wrapping_add(1) as isize),
            );
            i = i.wrapping_add(1);
        }
        element
    }
}

impl internal_ZoneList_InterpreterThread_1c8d5 {
    #[inline(always)]
    pub unsafe fn Rewind(this: *mut Self, pos: i32) { (*this).length_ = pos; }
}

impl internal_ZoneList_InterpreterThread_de46f {
    #[inline(always)]
    pub unsafe fn Rewind(this: *mut Self, pos: i32) { (*this).length_ = pos; }
}

impl ZoneList_CharacterRange {
    #[inline(always)]
    pub unsafe fn Rewind(this: *mut Self, pos: i32) { (*this).length_ = pos; }
}

impl ZoneList_Tree_ptr {
    #[inline(always)]
    pub unsafe fn Rewind(this: *mut Self, pos: i32) { (*this).length_ = pos; }

    pub unsafe fn StableSort_Lambda(this: *mut Self, cmp: Disjunction_SortConsecutiveAtoms_Lambda, s: usize, l: usize) {
        __Cr_stable_sort_Tree_ptr_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Lambda_310_03e9d(
            Self::begin(this).add(s),
            Self::begin(this).add(s).add(l),
            ZoneList_Tree_ptr_StableSort_Lambda_Lambda { cmp },
        );
    }

    pub unsafe fn StableSort_fn(
        this: *mut Self,
        cmp: Option<unsafe fn(*const *mut Tree, *const *mut Tree) -> i32>,
        s: usize,
        l: usize,
    ) {
        __Cr_stable_sort_Tree_ptr_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Lambda_310_28c1f(
            Self::begin(this).add(s),
            Self::begin(this).add(s).add(l),
            ZoneList_Tree_ptr_StableSort_fn_Lambda { cmp },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_Tree_ptr_StableSort_Lambda_Lambda {
    pub cmp: Disjunction_SortConsecutiveAtoms_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_Tree_ptr_StableSort_fn_Lambda {
    pub cmp: Option<unsafe fn(*const *mut Tree, *const *mut Tree) -> i32>,
}

impl ZoneList_Tree_ptr_StableSort_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const *mut Tree, b: *const *mut Tree) -> bool {
        Disjunction_SortConsecutiveAtoms_Lambda::call(&raw const (*this).cmp, a, b) < 0
    }
}

impl ZoneList_Tree_ptr_StableSort_fn_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const *mut Tree, b: *const *mut Tree) -> bool {
        rt::known((*this).cmp)(a, b) < 0
    }
}

// ZoneLists are growable lists with constant-time access to the elements.
// The list itself and all its elements are supposed to be allocated in zone
// memory. Unlike ZoneVector container, the ZoneList instance has minimal
// possible size which makes it a good candidate for embedding into other
// often-allocated zone objects.
//
// Note, ZoneLists' elements cannot be deleted individually and the destructor
// intentionally does not free the backing store. Because of the latter, the
// ZoneList must not be used outsize of zone memory. Consider using ZoneVector
// or other containers instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_bool {
    pub data_: *mut bool,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_const_AstRawString_ptr {
    pub data_: *mut *const AstRawString,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_const_NamedImport_ptr {
    pub data_: *mut *const Parser_NamedImport,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_i32 {
    pub data_: *mut i32,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_u32 {
    pub data_: *mut u32,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_u16 {
    pub data_: *mut u16,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_Vector_u8 {
    pub data_: *mut Vector_u8,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_Vector_u16 {
    pub data_: *mut Vector_u16,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_CaseClause_ptr {
    pub data_: *mut *mut CaseClause,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_ClassLiteralProperty_ptr {
    pub data_: *mut *mut ClassLiteralProperty,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_ClassLiteralStaticElement_ptr {
    pub data_: *mut *mut ClassLiteralStaticElement,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_Expression_ptr {
    pub data_: *mut *mut Expression,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_ObjectLiteralProperty_ptr {
    pub data_: *mut *mut ObjectLiteralProperty,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_Statement_ptr {
    pub data_: *mut *mut Statement,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_Variable_ptr {
    pub data_: *mut *mut Variable,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_BytecodeLabels_ptr {
    pub data_: *mut *mut BytecodeLabels,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_ValueNode_ptr {
    pub data_: *mut *mut ValueNode,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneList_InterpreterThread_1c8d5 {
    pub data_: *mut NfaInterpreter_u8_InterpreterThread,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneList_LookaroundInfo_19102 {
    pub data_: *mut NfaInterpreter_u8_LookaroundInfo,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneList_InterpreterThread_de46f {
    pub data_: *mut NfaInterpreter_u16_InterpreterThread,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneList_LookaroundInfo_3d639 {
    pub data_: *mut NfaInterpreter_u16_LookaroundInfo,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_AlternativeGeneration_ptr {
    pub data_: *mut *mut AlternativeGeneration,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_BackReference_ptr {
    pub data_: *mut *mut BackReference,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_BoyerMoorePositionInfo_ptr {
    pub data_: *mut *mut BoyerMoorePositionInfo,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_Capture_ptr {
    pub data_: *mut *mut Capture,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_CharacterRange {
    pub data_: *mut CharacterRange,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_Guard_ptr {
    pub data_: *mut *mut Guard,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_GuardedAlternative {
    pub data_: *mut GuardedAlternative,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_Instruction {
    pub data_: *mut Instruction,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_TextElement {
    pub data_: *mut TextElement,
    pub capacity_: i32,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_Tree_ptr {
    pub data_: *mut *mut Tree,
    pub capacity_: i32,
    pub length_: i32,
}

impl ZoneList_bool {
    // Construct a new ZoneList with the given capacity; the length is
    // always zero. The capacity must be non-negative.
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<bool>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_bool_bool_array(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<bool>();
        }
        this
    }
}

impl ZoneList_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<*const AstRawString>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_d3b9(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*const AstRawString>();
        }
        this
    }
}

impl ZoneList_const_NamedImport_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this =
            Self { data_: std::ptr::null_mut::<*const Parser_NamedImport>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_710a(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*const Parser_NamedImport>();
        }
        this
    }
}

impl ZoneList_i32 {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<i32>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_i32_i32_array(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<i32>();
        }
        this
    }
}

impl ZoneList_u32 {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<u32>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_u32_u32_array(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<u32>();
        }
        this
    }
}

impl ZoneList_u16 {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<u16>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_u16_u16_array(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<u16>();
        }
        this
    }
}

impl ZoneList_Vector_u8 {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<Vector_u8>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_Vector_u8_Vector_u8_array(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<Vector_u8>();
        }
        this
    }
}

impl ZoneList_Vector_u16 {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<Vector_u16>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_Vector_u16_Vector_u16_array(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<Vector_u16>();
        }
        this
    }
}

impl ZoneList_CaseClause_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<*mut CaseClause>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_CaseClause_ptr_e3a7(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*mut CaseClause>();
        }
        this
    }
}

impl ZoneList_ClassLiteralProperty_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this =
            Self { data_: std::ptr::null_mut::<*mut ClassLiteralProperty>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_54dc(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*mut ClassLiteralProperty>();
        }
        this
    }
}

impl ZoneList_ClassLiteralStaticElement_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this =
            Self { data_: std::ptr::null_mut::<*mut ClassLiteralStaticElement>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_684f(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*mut ClassLiteralStaticElement>();
        }
        this
    }
}

impl ZoneList_Expression_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<*mut Expression>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_Expression_ptr_d867(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*mut Expression>();
        }
        this
    }
}

impl ZoneList_ObjectLiteralProperty_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this =
            Self { data_: std::ptr::null_mut::<*mut ObjectLiteralProperty>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_5e04(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*mut ObjectLiteralProperty>();
        }
        this
    }
}

impl ZoneList_Statement_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<*mut Statement>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_Statement_ptr_41d9(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*mut Statement>();
        }
        this
    }
}

impl ZoneList_Variable_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<*mut Variable>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_Variable_ptr_Variable_ptr_array(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*mut Variable>();
        }
        this
    }
}

impl ZoneList_BytecodeLabels_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<*mut BytecodeLabels>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_581d(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*mut BytecodeLabels>();
        }
        this
    }
}

impl ZoneList_ValueNode_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<*mut ValueNode>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_ValueNode_ptr_4166(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*mut ValueNode>();
        }
        this
    }
}

impl internal_ZoneList_InterpreterThread_1c8d5 {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self {
            data_: std::ptr::null_mut::<NfaInterpreter_u8_InterpreterThread>(),
            capacity_: capacity,
            length_: 0,
        };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_5b5f(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<NfaInterpreter_u8_InterpreterThread>();
        }
        this
    }
}

impl internal_ZoneList_LookaroundInfo_19102 {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this =
            Self { data_: std::ptr::null_mut::<NfaInterpreter_u8_LookaroundInfo>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_LookaroundInfo_017d(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<NfaInterpreter_u8_LookaroundInfo>();
        }
        this
    }
}

impl internal_ZoneList_InterpreterThread_de46f {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self {
            data_: std::ptr::null_mut::<NfaInterpreter_u16_InterpreterThread>(),
            capacity_: capacity,
            length_: 0,
        };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_081f(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<NfaInterpreter_u16_InterpreterThread>();
        }
        this
    }
}

impl internal_ZoneList_LookaroundInfo_3d639 {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this =
            Self { data_: std::ptr::null_mut::<NfaInterpreter_u16_LookaroundInfo>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_LookaroundInfo_09e1(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<NfaInterpreter_u16_LookaroundInfo>();
        }
        this
    }
}

impl ZoneList_AlternativeGeneration_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this =
            Self { data_: std::ptr::null_mut::<*mut AlternativeGeneration>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_6ac4(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*mut AlternativeGeneration>();
        }
        this
    }
}

impl ZoneList_BackReference_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<*mut BackReference>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_cad6(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*mut BackReference>();
        }
        this
    }
}

impl ZoneList_BoyerMoorePositionInfo_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this =
            Self { data_: std::ptr::null_mut::<*mut BoyerMoorePositionInfo>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_7cd9(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*mut BoyerMoorePositionInfo>();
        }
        this
    }
}

impl ZoneList_Capture_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<*mut Capture>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_Capture_ptr_Capture_ptr_array(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*mut Capture>();
        }
        this
    }
}

impl ZoneList_CharacterRange {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<CharacterRange>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_CharacterRange_858b(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<CharacterRange>();
        }
        this
    }
}

impl ZoneList_Guard_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<*mut Guard>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_Guard_ptr_Guard_ptr_array(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*mut Guard>();
        }
        this
    }
}

impl ZoneList_GuardedAlternative {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<GuardedAlternative>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_c802(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<GuardedAlternative>();
        }
        this
    }
}

impl ZoneList_Instruction {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<Instruction>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ =
                Zone::internal_AllocateArray_Instruction_Instruction_array_usize_115_19c36(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<Instruction>();
        }
        this
    }
}

impl ZoneList_TextElement {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<TextElement>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_TextElement_TextElement_array(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<TextElement>();
        }
        this
    }
}

impl ZoneList_Tree_ptr {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<*mut Tree>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::AllocateArray_Tree_ptr_Tree_ptr_array(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<*mut Tree>();
        }
        this
    }
}

impl ZoneList_const_AstRawString_ptr {
    // Construct a new ZoneList by copying the elements of the given ZoneList.
    #[inline]
    pub unsafe fn new_ZoneList_const_AstRawString_ptr_ref(other: *const Self, zone: *mut Zone) -> Self {
        let mut this = Self::new(Self::length(other), zone);
        Self::AddAll_ZoneList_const_AstRawString_ptr_ref(&raw mut this, other, zone);
        this
    }
}

impl ZoneList_Expression_ptr {
    // Construct a new ZoneList by copying the elements of the given vector.
    #[inline]
    pub unsafe fn new_Vector_const_Expression_ptr(other: Vector_const_Expression_ptr, zone: *mut Zone) -> Self {
        let mut this = Self::new(other.length(), zone);
        Self::AddAll(&raw mut this, other, zone);
        this
    }
}

impl ZoneList_ObjectLiteralProperty_ptr {
    #[inline]
    pub unsafe fn new_Vector_const_ObjectLiteralProperty_ptr(
        other: Vector_const_ObjectLiteralProperty_ptr,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self::new(other.length(), zone);
        Self::AddAll(&raw mut this, other, zone);
        this
    }
}

impl ZoneList_Statement_ptr {
    #[inline]
    pub unsafe fn new_Vector_const_Statement_ptr(other: Vector_const_Statement_ptr, zone: *mut Zone) -> Self {
        let mut this = Self::new(other.length(), zone);
        Self::AddAll(&raw mut this, other, zone);
        this
    }
}

impl ZoneList_Tree_ptr {
    #[inline]
    pub unsafe fn new_Vector_const_Tree_ptr(other: Vector_const_Tree_ptr, zone: *mut Zone) -> Self {
        let mut this = Self::new(other.length(), zone);
        Self::AddAll(&raw mut this, other, zone);
        this
    }
}

impl ZoneList_ValueNode_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).data_ = std::ptr::null_mut::<*mut ValueNode>();
        (*this).capacity_ = 0;
        (*this).length_ = 0;
        Self::op_assign(this, other);
    }
}

impl ZoneList_CharacterRange {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).data_ = std::ptr::null_mut::<CharacterRange>();
        (*this).capacity_ = 0;
        (*this).length_ = 0;
        Self::op_assign(this, other);
    }
}

impl ZoneList_Instruction {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).data_ = std::ptr::null_mut::<Instruction>();
        (*this).capacity_ = 0;
        (*this).length_ = 0;
        Self::op_assign(this, other);
    }
}

impl ZoneList_Statement_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).data_ = (*other).data_;
        (*this).capacity_ = (*other).capacity_;
        (*this).length_ = (*other).length_;
        Self::DropAndClear(other);
        this
    }
}

impl ZoneList_ValueNode_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).data_ = (*other).data_;
        (*this).capacity_ = (*other).capacity_;
        (*this).length_ = (*other).length_;
        Self::DropAndClear(other);
        this
    }
}

impl ZoneList_CharacterRange {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).data_ = (*other).data_;
        (*this).capacity_ = (*other).capacity_;
        (*this).length_ = (*other).length_;
        Self::DropAndClear(other);
        this
    }
}

impl ZoneList_Instruction {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).data_ = (*other).data_;
        (*this).capacity_ = (*other).capacity_;
        (*this).length_ = (*other).length_;
        Self::DropAndClear(other);
        this
    }
}

impl ZoneList_bool {
    // Returns a reference to the element at index i. This reference is not safe
    // to use after operations that can change the list's backing store
    // (e.g. Add).
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut bool { (*this).data_.offset(i as isize) }
}

impl ZoneList_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut *const AstRawString { (*this).data_.offset(i as isize) }
}

impl ZoneList_u32 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut u32 { (*this).data_.offset(i as isize) }
}

impl ZoneList_Vector_u8 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut Vector_u8 { (*this).data_.offset(i as isize) }
}

impl ZoneList_Vector_u16 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut Vector_u16 { (*this).data_.offset(i as isize) }
}

impl ZoneList_CaseClause_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut *mut CaseClause { (*this).data_.offset(i as isize) }
}

impl ZoneList_ClassLiteralProperty_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut *mut ClassLiteralProperty {
        (*this).data_.offset(i as isize)
    }
}

impl ZoneList_ClassLiteralStaticElement_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut *mut ClassLiteralStaticElement {
        (*this).data_.offset(i as isize)
    }
}

impl ZoneList_Expression_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut *mut Expression { (*this).data_.offset(i as isize) }
}

impl ZoneList_ObjectLiteralProperty_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut *mut ObjectLiteralProperty {
        (*this).data_.offset(i as isize)
    }
}

impl ZoneList_Statement_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut *mut Statement { (*this).data_.offset(i as isize) }
}

impl ZoneList_Variable_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut *mut Variable { (*this).data_.offset(i as isize) }
}

impl ZoneList_BytecodeLabels_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut *mut BytecodeLabels { (*this).data_.offset(i as isize) }
}

impl internal_ZoneList_InterpreterThread_1c8d5 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut NfaInterpreter_u8_InterpreterThread {
        (*this).data_.offset(i as isize)
    }
}

impl internal_ZoneList_LookaroundInfo_19102 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut NfaInterpreter_u8_LookaroundInfo {
        (*this).data_.offset(i as isize)
    }
}

impl internal_ZoneList_InterpreterThread_de46f {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut NfaInterpreter_u16_InterpreterThread {
        (*this).data_.offset(i as isize)
    }
}

impl internal_ZoneList_LookaroundInfo_3d639 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut NfaInterpreter_u16_LookaroundInfo {
        (*this).data_.offset(i as isize)
    }
}

impl ZoneList_AlternativeGeneration_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut *mut AlternativeGeneration {
        (*this).data_.offset(i as isize)
    }
}

impl ZoneList_BackReference_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut *mut BackReference { (*this).data_.offset(i as isize) }
}

impl ZoneList_BoyerMoorePositionInfo_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut *mut BoyerMoorePositionInfo {
        (*this).data_.offset(i as isize)
    }
}

impl ZoneList_Capture_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut *mut Capture { (*this).data_.offset(i as isize) }
}

impl ZoneList_CharacterRange {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut CharacterRange { (*this).data_.offset(i as isize) }
}

impl ZoneList_Guard_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut *mut Guard { (*this).data_.offset(i as isize) }
}

impl ZoneList_GuardedAlternative {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut GuardedAlternative { (*this).data_.offset(i as isize) }
}

impl ZoneList_Instruction {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut Instruction { (*this).data_.offset(i as isize) }
}

impl ZoneList_TextElement {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut TextElement { (*this).data_.offset(i as isize) }
}

impl ZoneList_Tree_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut *mut Tree { (*this).data_.offset(i as isize) }
}

impl ZoneList_bool {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut bool { Self::op_index(this, i) }
}

impl ZoneList_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut *const AstRawString { Self::op_index(this, i) }
}

impl ZoneList_u32 {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut u32 { Self::op_index(this, i) }
}

impl ZoneList_Vector_u8 {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut Vector_u8 { Self::op_index(this, i) }
}

impl ZoneList_Vector_u16 {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut Vector_u16 { Self::op_index(this, i) }
}

impl ZoneList_CaseClause_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut *mut CaseClause { Self::op_index(this, i) }
}

impl ZoneList_ClassLiteralProperty_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut *mut ClassLiteralProperty { Self::op_index(this, i) }
}

impl ZoneList_ClassLiteralStaticElement_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut *mut ClassLiteralStaticElement { Self::op_index(this, i) }
}

impl ZoneList_Expression_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut *mut Expression { Self::op_index(this, i) }
}

impl ZoneList_ObjectLiteralProperty_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut *mut ObjectLiteralProperty { Self::op_index(this, i) }
}

impl ZoneList_Statement_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut *mut Statement { Self::op_index(this, i) }
}

impl internal_ZoneList_InterpreterThread_1c8d5 {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut NfaInterpreter_u8_InterpreterThread { Self::op_index(this, i) }
}

impl internal_ZoneList_LookaroundInfo_19102 {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut NfaInterpreter_u8_LookaroundInfo { Self::op_index(this, i) }
}

impl internal_ZoneList_InterpreterThread_de46f {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut NfaInterpreter_u16_InterpreterThread { Self::op_index(this, i) }
}

impl internal_ZoneList_LookaroundInfo_3d639 {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut NfaInterpreter_u16_LookaroundInfo { Self::op_index(this, i) }
}

impl ZoneList_BackReference_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut *mut BackReference { Self::op_index(this, i) }
}

impl ZoneList_BoyerMoorePositionInfo_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut *mut BoyerMoorePositionInfo { Self::op_index(this, i) }
}

impl ZoneList_Capture_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut *mut Capture { Self::op_index(this, i) }
}

impl ZoneList_CharacterRange {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut CharacterRange { Self::op_index(this, i) }
}

impl ZoneList_Guard_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut *mut Guard { Self::op_index(this, i) }
}

impl ZoneList_GuardedAlternative {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut GuardedAlternative { Self::op_index(this, i) }
}

impl ZoneList_TextElement {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut TextElement { Self::op_index(this, i) }
}

impl ZoneList_Tree_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut *mut Tree { Self::op_index(this, i) }
}

impl ZoneList_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn last(this: *const Self) -> *mut *const AstRawString {
        Self::at(this, (*this).length_.wrapping_sub(1))
    }
}

impl ZoneList_Vector_u8 {
    #[inline]
    pub unsafe fn last(this: *const Self) -> *mut Vector_u8 { Self::at(this, (*this).length_.wrapping_sub(1)) }
}

impl ZoneList_Vector_u16 {
    #[inline]
    pub unsafe fn last(this: *const Self) -> *mut Vector_u16 { Self::at(this, (*this).length_.wrapping_sub(1)) }
}

impl ZoneList_Expression_ptr {
    #[inline]
    pub unsafe fn last(this: *const Self) -> *mut *mut Expression { Self::at(this, (*this).length_.wrapping_sub(1)) }
}

impl ZoneList_Statement_ptr {
    #[inline]
    pub unsafe fn last(this: *const Self) -> *mut *mut Statement { Self::at(this, (*this).length_.wrapping_sub(1)) }
}

impl ZoneList_TextElement {
    #[inline]
    pub unsafe fn last(this: *const Self) -> *mut TextElement { Self::at(this, (*this).length_.wrapping_sub(1)) }
}

impl ZoneList_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut *const AstRawString { Self::at(this, 0) }
}

impl ZoneList_ObjectLiteralProperty_ptr {
    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut *mut ObjectLiteralProperty { Self::at(this, 0) }
}

impl ZoneList_Tree_ptr {
    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut *mut Tree { Self::at(this, 0) }
}

impl ZoneList_bool {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut bool { (*this).data_.add(0) }
}

impl ZoneList_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const AstRawString { (*this).data_.add(0) }
}

impl ZoneList_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut i32 { (*this).data_.add(0) }
}

impl ZoneList_CaseClause_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut CaseClause { (*this).data_.add(0) }
}

impl ZoneList_ObjectLiteralProperty_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut ObjectLiteralProperty { (*this).data_.add(0) }
}

impl ZoneList_ValueNode_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut ValueNode { (*this).data_.add(0) }
}

impl internal_ZoneList_InterpreterThread_1c8d5 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut NfaInterpreter_u8_InterpreterThread { (*this).data_.add(0) }
}

impl internal_ZoneList_InterpreterThread_de46f {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut NfaInterpreter_u16_InterpreterThread { (*this).data_.add(0) }
}

impl ZoneList_CharacterRange {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut CharacterRange { (*this).data_.add(0) }
}

impl ZoneList_GuardedAlternative {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut GuardedAlternative { (*this).data_.add(0) }
}

impl ZoneList_TextElement {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut TextElement { (*this).data_.add(0) }
}

impl ZoneList_Tree_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Tree { (*this).data_.add(0) }
}

impl ZoneList_bool {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut bool { (*this).data_.offset((*this).length_ as isize) }
}

impl ZoneList_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const AstRawString { (*this).data_.offset((*this).length_ as isize) }
}

impl ZoneList_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut i32 { (*this).data_.offset((*this).length_ as isize) }
}

impl ZoneList_CaseClause_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut CaseClause { (*this).data_.offset((*this).length_ as isize) }
}

impl ZoneList_ObjectLiteralProperty_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut ObjectLiteralProperty {
        (*this).data_.offset((*this).length_ as isize)
    }
}

impl ZoneList_ValueNode_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut ValueNode { (*this).data_.offset((*this).length_ as isize) }
}

impl internal_ZoneList_InterpreterThread_1c8d5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut NfaInterpreter_u8_InterpreterThread {
        (*this).data_.offset((*this).length_ as isize)
    }
}

impl internal_ZoneList_InterpreterThread_de46f {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut NfaInterpreter_u16_InterpreterThread {
        (*this).data_.offset((*this).length_ as isize)
    }
}

impl ZoneList_CharacterRange {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut CharacterRange { (*this).data_.offset((*this).length_ as isize) }
}

impl ZoneList_GuardedAlternative {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut GuardedAlternative { (*this).data_.offset((*this).length_ as isize) }
}

impl ZoneList_TextElement {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut TextElement { (*this).data_.offset((*this).length_ as isize) }
}

impl ZoneList_Tree_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Tree { (*this).data_.offset((*this).length_ as isize) }
}

impl ZoneList_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const *const AstRawString { (*this).data_.add(0) }
}

impl ZoneList_const_NamedImport_ptr {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const *const Parser_NamedImport { (*this).data_.add(0) }
}

impl ZoneList_Expression_ptr {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const *mut Expression { (*this).data_.add(0) }
}

impl ZoneList_Capture_ptr {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const *mut Capture { (*this).data_.add(0) }
}

impl ZoneList_CharacterRange {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const CharacterRange { (*this).data_.add(0) }
}

impl ZoneList_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const *const AstRawString {
        (*this).data_.offset((*this).length_ as isize)
    }
}

impl ZoneList_const_NamedImport_ptr {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *const *const Parser_NamedImport {
        (*this).data_.offset((*this).length_ as isize)
    }
}

impl ZoneList_Expression_ptr {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *const *mut Expression { (*this).data_.offset((*this).length_ as isize) }
}

impl ZoneList_Capture_ptr {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *const *mut Capture { (*this).data_.offset((*this).length_ as isize) }
}

impl ZoneList_CharacterRange {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const CharacterRange {
        (*this).data_.offset((*this).length_ as isize)
    }
}

impl ZoneList_u32 {
    #[inline(always)]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl ZoneList_Expression_ptr {
    #[inline(always)]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl ZoneList_ObjectLiteralProperty_ptr {
    #[inline(always)]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl ZoneList_Statement_ptr {
    #[inline(always)]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl internal_ZoneList_InterpreterThread_1c8d5 {
    #[inline(always)]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl internal_ZoneList_LookaroundInfo_19102 {
    #[inline(always)]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl internal_ZoneList_InterpreterThread_de46f {
    #[inline(always)]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl internal_ZoneList_LookaroundInfo_3d639 {
    #[inline(always)]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl ZoneList_CharacterRange {
    #[inline(always)]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl ZoneList_TextElement {
    #[inline(always)]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl ZoneList_Tree_ptr {
    #[inline(always)]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl ZoneList_bool {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_const_AstRawString_ptr {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_const_NamedImport_ptr {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_u32 {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_Vector_u8 {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_Vector_u16 {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_CaseClause_ptr {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_ClassLiteralProperty_ptr {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_ClassLiteralStaticElement_ptr {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_Expression_ptr {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_ObjectLiteralProperty_ptr {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_Statement_ptr {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_Variable_ptr {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl internal_ZoneList_InterpreterThread_1c8d5 {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl internal_ZoneList_LookaroundInfo_19102 {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl internal_ZoneList_InterpreterThread_de46f {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl internal_ZoneList_LookaroundInfo_3d639 {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_AlternativeGeneration_ptr {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_BackReference_ptr {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_Capture_ptr {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_CharacterRange {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_Guard_ptr {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_GuardedAlternative {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_Instruction {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_TextElement {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_Tree_ptr {
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}

impl ZoneList_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn ToVector(this: *const Self) -> base_Vector_const_AstRawString_ptr_98f7f {
        base_Vector_const_AstRawString_ptr_98f7f::new((*this).data_, (*this).length_ as usize)
    }
}

impl ZoneList_u32 {
    #[inline]
    pub unsafe fn ToVector(this: *const Self) -> Vector_u32 { Vector_u32::new((*this).data_, (*this).length_ as usize) }
}

impl ZoneList_CharacterRange {
    #[inline]
    pub unsafe fn ToVector(this: *const Self) -> Vector_CharacterRange {
        Vector_CharacterRange::new((*this).data_, (*this).length_ as usize)
    }
}

impl ZoneList_Instruction {
    #[inline]
    pub unsafe fn ToVector(this: *const Self) -> Vector_Instruction {
        Vector_Instruction::new((*this).data_, (*this).length_ as usize)
    }
}

impl ZoneList_u16 {
    #[inline]
    pub unsafe fn ToConstVector(this: *const Self) -> Vector_const_u16 {
        Vector_const_u16::new_u16_ptr((*this).data_, (*this).length_ as usize)
    }
}

impl ZoneList_Expression_ptr {
    #[inline]
    pub unsafe fn ToConstVector(this: *const Self) -> Vector_const_Expression_ptr {
        Vector_const_Expression_ptr::new((*this).data_, (*this).length_ as usize)
    }
}

impl internal_ZoneList_InterpreterThread_1c8d5 {
    #[inline(always)]
    pub unsafe fn RemoveLast(this: *mut Self) -> NfaInterpreter_u8_InterpreterThread {
        Self::Remove(this, (*this).length_.wrapping_sub(1))
    }
}

impl internal_ZoneList_InterpreterThread_de46f {
    #[inline(always)]
    pub unsafe fn RemoveLast(this: *mut Self) -> NfaInterpreter_u16_InterpreterThread {
        Self::Remove(this, (*this).length_.wrapping_sub(1))
    }
}

impl ZoneList_Statement_ptr {
    #[inline(always)]
    pub unsafe fn DropAndClear(this: *mut Self) {
        (*this).data_ = std::ptr::null_mut::<*mut Statement>();
        (*this).capacity_ = 0;
        (*this).length_ = 0;
    }
}

impl ZoneList_Variable_ptr {
    #[inline(always)]
    pub unsafe fn DropAndClear(this: *mut Self) {
        (*this).data_ = std::ptr::null_mut::<*mut Variable>();
        (*this).capacity_ = 0;
        (*this).length_ = 0;
    }
}

impl ZoneList_ValueNode_ptr {
    #[inline(always)]
    pub unsafe fn DropAndClear(this: *mut Self) {
        (*this).data_ = std::ptr::null_mut::<*mut ValueNode>();
        (*this).capacity_ = 0;
        (*this).length_ = 0;
    }
}

impl ZoneList_CharacterRange {
    #[inline(always)]
    pub unsafe fn DropAndClear(this: *mut Self) {
        (*this).data_ = std::ptr::null_mut::<CharacterRange>();
        (*this).capacity_ = 0;
        (*this).length_ = 0;
    }
}

impl ZoneList_Instruction {
    #[inline(always)]
    pub unsafe fn DropAndClear(this: *mut Self) {
        (*this).data_ = std::ptr::null_mut::<Instruction>();
        (*this).capacity_ = 0;
        (*this).length_ = 0;
    }
}

impl ZoneList_u32 {
    #[inline]
    pub unsafe fn Contains(this: *const Self, elm: *const u32) -> bool {
        for i in 0..(*this).length_ {
            if *(*this).data_.offset(i as isize) == *elm {
                return true;
            }
        }
        false
    }
}
