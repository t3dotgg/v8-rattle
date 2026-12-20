// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/pointer-with-payload.h

use crate::src::ast::ast::{BreakableStatement, Expression};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::ClassScope_RareData;
use crate::src::maglev::hamt::HAMT_NodeType;
use crate::src::maglev::maglev_ir::Node;
use crate::src::maglev::maglev_reducer::MaybeReduceResult_Kind;
use crate::src::maglev::maglev_regalloc_data::RegisterStateFlags;
use crate::src::parsing::func_name_inferrer::FuncNameInferrer_NameType;
use crate::src::parsing::parser::Parser;
use crate::src::parsing::parser_base::ParserBase_FunctionState;
use crate::src::parsing::preparser::{PreParser, PreParserStatement};
use crate::src::zone::zone_compact_set::ZoneCompactSet_Tag;

/// PointerWithPayload combines a PointerType* an a small PayloadType into
/// one. The bits of the storage type get packed into the lower bits of the
/// pointer that are free due to alignment. The user needs to specify how many
/// bits are needed to store the PayloadType, allowing Types that by default are
/// larger to be stored.
///
/// Example:
///   PointerWithPayload<int *, bool, 1> data_and_flag;
///
///   Here we store a bool that needs 1 bit of storage state into the lower bits
///   of int *, which points to some int data;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerWithPayload<PointerType, PayloadType, const NumPayloadBits: i32> {
    pub pointer_with_payload_: usize,
    pub _of: std::marker::PhantomData<(PointerType, PayloadType)>,
}

pub type PointerWithPayload_const_AstRawString_NameType_2 =
    PointerWithPayload<AstRawString, FuncNameInferrer_NameType, 2>;

pub type PointerWithPayload_RareData_bool_1 = PointerWithPayload<ClassScope_RareData, bool, 1>;

pub type PointerWithPayload_Expression_bool_1 = PointerWithPayload<Expression, bool, 1>;

pub type base_PointerWithPayload_FunctionState_bool_1_bb246 =
    PointerWithPayload<ParserBase_FunctionState<Parser, *mut BreakableStatement>, bool, 1>;

pub type base_PointerWithPayload_FunctionState_bool_1_4ba62 =
    PointerWithPayload<ParserBase_FunctionState<PreParser, PreParserStatement>, bool, 1>;

pub type PointerWithPayload_Node_Kind_3 = PointerWithPayload<Node, MaybeReduceResult_Kind, 3>;

pub type PointerWithPayload_void_Tag_2 = PointerWithPayload<(), u32, 2>;

pub type PointerWithPayload_void_NodeType_1 = PointerWithPayload<(), u8, 1>;

pub type RegisterState = PointerWithPayload<(), RegisterStateFlags, 2>;

impl<PointerType: Copy, PayloadType: Copy> PointerWithPayload<PointerType, PayloadType, 2> {
    #[inline]
    pub unsafe fn new() -> Self { Self { pointer_with_payload_: 0, _of: std::marker::PhantomData } }
}

impl<PointerType: Copy, PayloadType: Copy, const NumPayloadBits: i32>
    PointerWithPayload<PointerType, PayloadType, NumPayloadBits>
{
    #[inline]
    pub unsafe fn base_new_T_4e3cd(pointer: *mut PointerType) -> Self {
        Self { pointer_with_payload_: pointer as usize, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn base_GetPointer_const_a1739<T: Copy, const N: usize>(self) -> *mut T {
        (self.pointer_with_payload_ & N) as *mut T
    }
}

impl<PointerType: Copy, const NumPayloadBits: i32> PointerWithPayload<PointerType, u32, NumPayloadBits> {
    #[inline]
    pub unsafe fn base_new_T_68fc5(payload: u32) -> Self {
        Self { pointer_with_payload_: payload as usize, _of: std::marker::PhantomData }
    }

    /// An optimized version of GetPointer for when we know the payload value.
    #[inline(always)]
    pub unsafe fn GetPointerWithKnownPayload<T: Copy>(self, payload: u32) -> *mut T {
        self.pointer_with_payload_.wrapping_sub(payload as usize) as *mut T
    }

    #[inline(always)]
    pub unsafe fn base_GetPayload_const_0d5eb<const N: usize>(self) -> u32 { (self.pointer_with_payload_ & N) as u32 }
}

impl PointerWithPayload_const_AstRawString_NameType_2 {
    #[inline]
    pub unsafe fn new_AstRawString_ptr(pointer: *const AstRawString, payload: FuncNameInferrer_NameType) -> Self {
        let mut this = Self { pointer_with_payload_: 0, _of: std::marker::PhantomData };
        Self::Update_AstRawString_ptr(&raw mut this, pointer, payload);
        this
    }

    #[inline(always)]
    pub unsafe fn base_GetPointer_const_6d9d3(self) -> *const AstRawString {
        (self.pointer_with_payload_ & Self::base_kPointerMask_7a674) as *const AstRawString
    }

    #[inline(always)]
    pub unsafe fn Update_AstRawString_ptr(
        this: *mut Self,
        new_pointer: *const AstRawString,
        new_payload: FuncNameInferrer_NameType,
    ) {
        (*this).pointer_with_payload_ = new_pointer as usize | new_payload as usize;
    }

    pub const base_kPointerMask_7a674: usize = !base_kPayloadMask_c993f;
}

impl<PointerType: Copy> PointerWithPayload<PointerType, bool, 1> {
    #[inline]
    pub unsafe fn new_T_bool(pointer: *mut PointerType, payload: bool) -> Self {
        let mut this = Self { pointer_with_payload_: 0, _of: std::marker::PhantomData };
        Self::Update(&raw mut this, pointer, payload);
        this
    }

    #[inline(always)]
    pub unsafe fn Update(this: *mut Self, new_pointer: *mut PointerType, new_payload: bool) {
        (*this).pointer_with_payload_ = new_pointer as usize | new_payload as usize;
    }

    #[inline(always)]
    pub unsafe fn base_GetPayload_const_90605(self) -> bool {
        (self.pointer_with_payload_ & base_kPayloadMask_10b9e) != 0
    }
}

impl PointerWithPayload_void_Tag_2 {
    #[inline]
    pub unsafe fn new_void_ptr_Tag(pointer: *mut rt::c_void, payload: ZoneCompactSet_Tag) -> Self {
        let mut this = Self { pointer_with_payload_: 0, _of: std::marker::PhantomData };
        Self::Update_void_ptr_Tag(&raw mut this, pointer, payload);
        this
    }

    #[inline(always)]
    pub unsafe fn Update_void_ptr_Tag(this: *mut Self, new_pointer: *mut rt::c_void, new_payload: ZoneCompactSet_Tag) {
        (*this).pointer_with_payload_ = new_pointer as usize | new_payload as usize;
    }
}

impl PointerWithPayload_void_NodeType_1 {
    #[inline]
    pub unsafe fn new_void_ptr_NodeType(pointer: *mut rt::c_void, payload: HAMT_NodeType) -> Self {
        let mut this = Self { pointer_with_payload_: 0, _of: std::marker::PhantomData };
        Self::Update_void_ptr_NodeType(&raw mut this, pointer, payload);
        this
    }

    #[inline(always)]
    pub unsafe fn GetPointerWithKnownPayload_NodeType(self, payload: HAMT_NodeType) -> *mut rt::c_void {
        self.pointer_with_payload_.wrapping_sub(payload as usize) as *mut rt::c_void
    }

    #[inline(always)]
    pub unsafe fn Update_void_ptr_NodeType(this: *mut Self, new_pointer: *mut rt::c_void, new_payload: HAMT_NodeType) {
        (*this).pointer_with_payload_ = new_pointer as usize | new_payload as usize;
    }
}

impl RegisterState {
    #[inline]
    pub unsafe fn new_void_ptr_RegisterStateFlags(pointer: *mut rt::c_void, payload: RegisterStateFlags) -> Self {
        let mut this = Self { pointer_with_payload_: 0, _of: std::marker::PhantomData };
        Self::Update_void_ptr_RegisterStateFlags(&raw mut this, pointer, payload);
        this
    }

    #[inline(always)]
    pub unsafe fn Update_void_ptr_RegisterStateFlags(
        this: *mut Self,
        new_pointer: *mut rt::c_void,
        new_payload: RegisterStateFlags,
    ) {
        (*this).pointer_with_payload_ = new_pointer as usize | new_payload.to_usize();
    }

    #[inline(always)]
    pub unsafe fn base_GetPayload_const_f2b87(self) -> RegisterStateFlags {
        RegisterStateFlags::new(self.pointer_with_payload_ & base_kPayloadMask_c993f)
    }

    pub const base_kPointerMask_df39d: usize = !base_kPayloadMask_c993f;
}

impl<T: Copy, U: Copy> PointerWithPayload<ParserBase_FunctionState<T, U>, bool, 1> {
    #[inline(always)]
    pub unsafe fn op_arrow<const N: usize>(self) -> *mut ParserBase_FunctionState<T, U> {
        self.base_GetPointer_const_a1739::<ParserBase_FunctionState<T, U>, N>()
    }
}

impl PointerWithPayload_RareData_bool_1 {
    #[inline(always)]
    pub unsafe fn SetPointer(this: *mut Self, newptr: *mut ClassScope_RareData) {
        (*this).pointer_with_payload_ = newptr as usize | ((*this).pointer_with_payload_ & base_kPayloadMask_10b9e);
    }

    #[inline(always)]
    pub unsafe fn SetPayload(this: *mut Self, new_payload: bool) {
        let new_payload_ptr = new_payload as usize;
        (*this).pointer_with_payload_ =
            ((*this).pointer_with_payload_ & Self::base_kPointerMask_c2085) | new_payload_ptr;
    }

    pub const base_kPointerMask_c2085: usize = !base_kPayloadMask_10b9e;
}

impl<PointerType: Copy, const NumPayloadBits: i32> PointerWithPayload<PointerType, u8, NumPayloadBits> {
    #[inline(always)]
    pub unsafe fn base_GetPayload_const_6a9f3<const N: usize>(self) -> u8 { (self.pointer_with_payload_ & N) as u8 }
}

impl<PayloadType: Copy, const NumPayloadBits: i32> PointerWithPayload<(), PayloadType, NumPayloadBits> {
    #[inline]
    pub unsafe fn raw(self) -> usize { self.pointer_with_payload_ }
}

pub const base_kPayloadMask_c993f: usize = (1 << 2) - 1;

pub const base_kPayloadMask_10b9e: usize = (1 << 1) - 1;

impl PointerWithPayload_Node_Kind_3 {
    pub const kPayloadMask: usize = (1 << 3) - 1;
}

impl PointerWithPayload_Expression_bool_1 {
    pub const base_kPointerMask_3b20c: usize = !base_kPayloadMask_10b9e;
}

impl base_PointerWithPayload_FunctionState_bool_1_bb246 {
    pub const base_kPointerMask_c081a: usize = !base_kPayloadMask_10b9e;
}

impl base_PointerWithPayload_FunctionState_bool_1_4ba62 {
    pub const base_kPointerMask_6916b: usize = !base_kPayloadMask_10b9e;
}

pub unsafe fn op_eq(lhs: PointerWithPayload_void_Tag_2, rhs: PointerWithPayload_void_Tag_2) -> bool {
    lhs.raw() == rhs.raw()
}
