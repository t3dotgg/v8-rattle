// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/pointer-with-payload.h

use crate::src::ast::ast::Expression;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::ClassScope_RareData;
use crate::src::maglev::hamt::HAMT_ValueNode_ptr_Range_NodeType;
use crate::src::maglev::maglev_ir::Node;
use crate::src::maglev::maglev_reducer::MaybeReduceResult_Kind;
use crate::src::maglev::maglev_regalloc_data::RegisterStateFlags;
use crate::src::parsing::func_name_inferrer::FuncNameInferrer_NameType;
use crate::src::parsing::parser_base::{ParserBase_Parser_FunctionState, ParserBase_PreParser_FunctionState};
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef_Tag;

// PointerWithPayload combines a PointerType* an a small PayloadType into
// one. The bits of the storage type get packed into the lower bits of the
// pointer that are free due to alignment. The user needs to specify how many
// bits are needed to store the PayloadType, allowing Types that by default are
// larger to be stored.
//
// Example:
//   PointerWithPayload<int *, bool, 1> data_and_flag;
//
//   Here we store a bool that needs 1 bit of storage state into the lower bits
//   of int *, which points to some int data;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerWithPayload_const_AstRawString_NameType_2 {
    pub pointer_with_payload_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerWithPayload_RareData_bool_1 {
    pub pointer_with_payload_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerWithPayload_Expression_bool_1 {
    pub pointer_with_payload_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_PointerWithPayload_FunctionState_bool_1_bb246 {
    pub pointer_with_payload_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_PointerWithPayload_FunctionState_bool_1_4ba62 {
    pub pointer_with_payload_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerWithPayload_Node_Kind_3 {
    pub pointer_with_payload_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerWithPayload_void_Tag_2 {
    pub pointer_with_payload_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerWithPayload_void_NodeType_1 {
    pub pointer_with_payload_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterState {
    pub pointer_with_payload_: usize,
}

impl PointerWithPayload_const_AstRawString_NameType_2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { pointer_with_payload_: 0 } }
}

impl PointerWithPayload_void_Tag_2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { pointer_with_payload_: 0 } }
}

impl RegisterState {
    #[inline]
    pub unsafe fn new() -> Self { Self { pointer_with_payload_: 0 } }
}

impl PointerWithPayload_RareData_bool_1 {
    #[inline]
    pub unsafe fn new(pointer: *mut ClassScope_RareData) -> Self { Self { pointer_with_payload_: pointer as usize } }
}

impl PointerWithPayload_Node_Kind_3 {
    #[inline]
    pub unsafe fn new_Node_ptr(pointer: *mut Node) -> Self { Self { pointer_with_payload_: pointer as usize } }

    #[inline]
    pub unsafe fn new(payload: MaybeReduceResult_Kind) -> Self { Self { pointer_with_payload_: payload as usize } }
}

impl PointerWithPayload_void_Tag_2 {
    #[inline]
    pub unsafe fn new_Tag(payload: ZoneCompactSet_MapRef_Tag) -> Self {
        Self { pointer_with_payload_: payload as usize }
    }
}

impl PointerWithPayload_const_AstRawString_NameType_2 {
    #[inline]
    pub unsafe fn new_AstRawString_ptr(pointer: *const AstRawString, payload: FuncNameInferrer_NameType) -> Self {
        let mut this = Self { pointer_with_payload_: 0 };
        Self::Update(&raw mut this, pointer, payload);
        this
    }
}

impl PointerWithPayload_Expression_bool_1 {
    #[inline]
    pub unsafe fn new(pointer: *mut Expression, payload: bool) -> Self {
        let mut this = Self { pointer_with_payload_: 0 };
        Self::Update(&raw mut this, pointer, payload);
        this
    }
}

impl base_PointerWithPayload_FunctionState_bool_1_bb246 {
    #[inline]
    pub unsafe fn new(pointer: *mut ParserBase_Parser_FunctionState, payload: bool) -> Self {
        let mut this = Self { pointer_with_payload_: 0 };
        Self::Update(&raw mut this, pointer, payload);
        this
    }
}

impl base_PointerWithPayload_FunctionState_bool_1_4ba62 {
    #[inline]
    pub unsafe fn new(pointer: *mut ParserBase_PreParser_FunctionState, payload: bool) -> Self {
        let mut this = Self { pointer_with_payload_: 0 };
        Self::Update(&raw mut this, pointer, payload);
        this
    }
}

impl PointerWithPayload_void_Tag_2 {
    #[inline]
    pub unsafe fn new_void_ptr(pointer: *mut rt::c_void, payload: ZoneCompactSet_MapRef_Tag) -> Self {
        let mut this = Self { pointer_with_payload_: 0 };
        Self::Update(&raw mut this, pointer, payload);
        this
    }
}

impl PointerWithPayload_void_NodeType_1 {
    #[inline]
    pub unsafe fn new(pointer: *mut rt::c_void, payload: HAMT_ValueNode_ptr_Range_NodeType) -> Self {
        let mut this = Self { pointer_with_payload_: 0 };
        Self::Update(&raw mut this, pointer, payload);
        this
    }
}

impl RegisterState {
    #[inline]
    pub unsafe fn new_void_ptr(pointer: *mut rt::c_void, payload: RegisterStateFlags) -> Self {
        let mut this = Self { pointer_with_payload_: 0 };
        Self::Update(&raw mut this, pointer, payload);
        this
    }
}

impl PointerWithPayload_const_AstRawString_NameType_2 {
    #[inline(always)]
    pub unsafe fn GetPointer(self) -> *const AstRawString {
        (self.pointer_with_payload_ & Self::kPointerMask) as *const AstRawString
    }
}

impl PointerWithPayload_RareData_bool_1 {
    #[inline(always)]
    pub unsafe fn GetPointer(self) -> *mut ClassScope_RareData {
        (self.pointer_with_payload_ & Self::kPointerMask) as *mut ClassScope_RareData
    }
}

impl PointerWithPayload_Expression_bool_1 {
    #[inline(always)]
    pub unsafe fn GetPointer(self) -> *mut Expression {
        (self.pointer_with_payload_ & Self::kPointerMask) as *mut Expression
    }
}

impl base_PointerWithPayload_FunctionState_bool_1_bb246 {
    #[inline(always)]
    pub unsafe fn GetPointer(self) -> *mut ParserBase_Parser_FunctionState {
        (self.pointer_with_payload_ & Self::kPointerMask) as *mut ParserBase_Parser_FunctionState
    }
}

impl base_PointerWithPayload_FunctionState_bool_1_4ba62 {
    #[inline(always)]
    pub unsafe fn GetPointer(self) -> *mut ParserBase_PreParser_FunctionState {
        (self.pointer_with_payload_ & Self::kPointerMask) as *mut ParserBase_PreParser_FunctionState
    }
}

impl RegisterState {
    #[inline(always)]
    pub unsafe fn GetPointer(self) -> *mut rt::c_void {
        (self.pointer_with_payload_ & Self::kPointerMask) as *mut rt::c_void
    }
}

impl PointerWithPayload_Node_Kind_3 {
    #[inline(always)]
    pub unsafe fn GetPointerWithKnownPayload(self, payload: MaybeReduceResult_Kind) -> *mut Node {
        self.pointer_with_payload_.wrapping_sub(payload as usize) as *mut Node
    }
}

impl PointerWithPayload_void_Tag_2 {
    #[inline(always)]
    pub unsafe fn GetPointerWithKnownPayload(self, payload: ZoneCompactSet_MapRef_Tag) -> *mut rt::c_void {
        self.pointer_with_payload_.wrapping_sub(payload as usize) as *mut rt::c_void
    }
}

impl PointerWithPayload_void_NodeType_1 {
    #[inline(always)]
    pub unsafe fn GetPointerWithKnownPayload(self, payload: HAMT_ValueNode_ptr_Range_NodeType) -> *mut rt::c_void {
        self.pointer_with_payload_.wrapping_sub(payload as usize) as *mut rt::c_void
    }
}

impl base_PointerWithPayload_FunctionState_bool_1_bb246 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ParserBase_Parser_FunctionState { self.GetPointer() }
}

impl base_PointerWithPayload_FunctionState_bool_1_4ba62 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ParserBase_PreParser_FunctionState { self.GetPointer() }
}

impl PointerWithPayload_const_AstRawString_NameType_2 {
    #[inline(always)]
    pub unsafe fn Update(this: *mut Self, new_pointer: *const AstRawString, new_payload: FuncNameInferrer_NameType) {
        (*this).pointer_with_payload_ = new_pointer as usize | new_payload as usize;
    }
}

impl PointerWithPayload_Expression_bool_1 {
    #[inline(always)]
    pub unsafe fn Update(this: *mut Self, new_pointer: *mut Expression, new_payload: bool) {
        (*this).pointer_with_payload_ = new_pointer as usize | new_payload as usize;
    }
}

impl base_PointerWithPayload_FunctionState_bool_1_bb246 {
    #[inline(always)]
    pub unsafe fn Update(this: *mut Self, new_pointer: *mut ParserBase_Parser_FunctionState, new_payload: bool) {
        (*this).pointer_with_payload_ = new_pointer as usize | new_payload as usize;
    }
}

impl base_PointerWithPayload_FunctionState_bool_1_4ba62 {
    #[inline(always)]
    pub unsafe fn Update(this: *mut Self, new_pointer: *mut ParserBase_PreParser_FunctionState, new_payload: bool) {
        (*this).pointer_with_payload_ = new_pointer as usize | new_payload as usize;
    }
}

impl PointerWithPayload_void_Tag_2 {
    #[inline(always)]
    pub unsafe fn Update(this: *mut Self, new_pointer: *mut rt::c_void, new_payload: ZoneCompactSet_MapRef_Tag) {
        (*this).pointer_with_payload_ = new_pointer as usize | new_payload as usize;
    }
}

impl PointerWithPayload_void_NodeType_1 {
    #[inline(always)]
    pub unsafe fn Update(
        this: *mut Self,
        new_pointer: *mut rt::c_void,
        new_payload: HAMT_ValueNode_ptr_Range_NodeType,
    ) {
        (*this).pointer_with_payload_ = new_pointer as usize | new_payload as usize;
    }
}

impl RegisterState {
    #[inline(always)]
    pub unsafe fn Update(this: *mut Self, new_pointer: *mut rt::c_void, new_payload: RegisterStateFlags) {
        (*this).pointer_with_payload_ = new_pointer as usize | new_payload.to_usize();
    }
}

impl PointerWithPayload_RareData_bool_1 {
    #[inline(always)]
    pub unsafe fn SetPointer(this: *mut Self, newptr: *mut ClassScope_RareData) {
        (*this).pointer_with_payload_ = newptr as usize | ((*this).pointer_with_payload_ & Self::kPayloadMask);
    }
}

impl PointerWithPayload_const_AstRawString_NameType_2 {
    #[inline(always)]
    pub unsafe fn GetPayload(self) -> FuncNameInferrer_NameType {
        (self.pointer_with_payload_ & Self::kPayloadMask) as FuncNameInferrer_NameType
    }
}

impl PointerWithPayload_RareData_bool_1 {
    #[inline(always)]
    pub unsafe fn GetPayload(self) -> bool { (self.pointer_with_payload_ & Self::kPayloadMask) != 0 }
}

impl PointerWithPayload_Expression_bool_1 {
    #[inline(always)]
    pub unsafe fn GetPayload(self) -> bool { (self.pointer_with_payload_ & Self::kPayloadMask) != 0 }
}

impl base_PointerWithPayload_FunctionState_bool_1_bb246 {
    #[inline(always)]
    pub unsafe fn GetPayload(self) -> bool { (self.pointer_with_payload_ & Self::kPayloadMask) != 0 }
}

impl base_PointerWithPayload_FunctionState_bool_1_4ba62 {
    #[inline(always)]
    pub unsafe fn GetPayload(self) -> bool { (self.pointer_with_payload_ & Self::kPayloadMask) != 0 }
}

impl PointerWithPayload_Node_Kind_3 {
    #[inline(always)]
    pub unsafe fn GetPayload(self) -> MaybeReduceResult_Kind {
        (self.pointer_with_payload_ & Self::kPayloadMask) as MaybeReduceResult_Kind
    }
}

impl PointerWithPayload_void_Tag_2 {
    #[inline(always)]
    pub unsafe fn GetPayload(self) -> ZoneCompactSet_MapRef_Tag {
        (self.pointer_with_payload_ & Self::kPayloadMask) as ZoneCompactSet_MapRef_Tag
    }
}

impl PointerWithPayload_void_NodeType_1 {
    #[inline(always)]
    pub unsafe fn GetPayload(self) -> HAMT_ValueNode_ptr_Range_NodeType {
        (self.pointer_with_payload_ & Self::kPayloadMask) as HAMT_ValueNode_ptr_Range_NodeType
    }
}

impl RegisterState {
    #[inline(always)]
    pub unsafe fn GetPayload(self) -> RegisterStateFlags {
        RegisterStateFlags::new(self.pointer_with_payload_ & Self::kPayloadMask)
    }
}

impl PointerWithPayload_RareData_bool_1 {
    #[inline(always)]
    pub unsafe fn SetPayload(this: *mut Self, new_payload: bool) {
        let new_payload_ptr = new_payload as usize;
        (*this).pointer_with_payload_ = ((*this).pointer_with_payload_ & Self::kPointerMask) | new_payload_ptr;
    }
}

impl PointerWithPayload_void_Tag_2 {
    #[inline]
    pub unsafe fn raw(self) -> usize { self.pointer_with_payload_ }
}

impl PointerWithPayload_void_NodeType_1 {
    #[inline]
    pub unsafe fn raw(self) -> usize { self.pointer_with_payload_ }
}

impl PointerWithPayload_const_AstRawString_NameType_2 {
    pub const kPayloadMask: usize = (1 << 2) - 1;
}

impl PointerWithPayload_RareData_bool_1 {
    pub const kPayloadMask: usize = (1 << 1) - 1;
}

impl PointerWithPayload_Expression_bool_1 {
    pub const kPayloadMask: usize = (1 << 1) - 1;
}

impl base_PointerWithPayload_FunctionState_bool_1_bb246 {
    pub const kPayloadMask: usize = (1 << 1) - 1;
}

impl base_PointerWithPayload_FunctionState_bool_1_4ba62 {
    pub const kPayloadMask: usize = (1 << 1) - 1;
}

impl PointerWithPayload_Node_Kind_3 {
    pub const kPayloadMask: usize = (1 << 3) - 1;
}

impl PointerWithPayload_void_Tag_2 {
    pub const kPayloadMask: usize = (1 << 2) - 1;
}

impl PointerWithPayload_void_NodeType_1 {
    pub const kPayloadMask: usize = (1 << 1) - 1;
}

impl RegisterState {
    pub const kPayloadMask: usize = (1 << 2) - 1;
}

impl PointerWithPayload_const_AstRawString_NameType_2 {
    pub const kPointerMask: usize = !Self::kPayloadMask;
}

impl PointerWithPayload_RareData_bool_1 {
    pub const kPointerMask: usize = !Self::kPayloadMask;
}

impl PointerWithPayload_Expression_bool_1 {
    pub const kPointerMask: usize = !Self::kPayloadMask;
}

impl base_PointerWithPayload_FunctionState_bool_1_bb246 {
    pub const kPointerMask: usize = !Self::kPayloadMask;
}

impl base_PointerWithPayload_FunctionState_bool_1_4ba62 {
    pub const kPointerMask: usize = !Self::kPayloadMask;
}

impl RegisterState {
    pub const kPointerMask: usize = !Self::kPayloadMask;
}

pub unsafe fn op_eq_void_Tag_2(lhs: PointerWithPayload_void_Tag_2, rhs: PointerWithPayload_void_Tag_2) -> bool {
    lhs.raw() == rhs.raw()
}
