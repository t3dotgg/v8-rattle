// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/pointer-with-payload.h

use crate::src::ast::ast::{BreakableStatement, Expression};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::ClassScopeRareData;
use crate::src::maglev::hamt::HAMTNodeType;
use crate::src::maglev::maglev_ir::Node;
use crate::src::maglev::maglev_reducer::MaybeReduceResultKind;
use crate::src::maglev::maglev_regalloc_data::RegisterStateFlags;
use crate::src::parsing::func_name_inferrer::NameType;
use crate::src::parsing::parser::Parser;
use crate::src::parsing::parser_base::ParserBaseFunctionState;
use crate::src::parsing::preparser::PreParser;
use crate::src::zone::zone_compact_set::ZoneCompactSetTag;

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
pub struct PointerWithPayload<PointerType, PayloadType, const NUM_PAYLOAD_BITS: i32> {
    pub pointer_with_payload: usize,
    pub _of: std::marker::PhantomData<(PointerType, PayloadType)>,
}

pub type PointerWithPayloadAstRawString = PointerWithPayload<AstRawString, NameType, 2>;

pub type PointerWithPayloadRareData = PointerWithPayload<ClassScopeRareData, bool, 1>;

pub type PointerWithPayloadExpression = PointerWithPayload<Expression, bool, 1>;

pub type PointerWithPayloadFunctionState =
    PointerWithPayload<ParserBaseFunctionState<Parser, *mut BreakableStatement>, bool, 1>;

pub type PointerWithPayloadFunctionState_2 = PointerWithPayload<ParserBaseFunctionState<PreParser>, bool, 1>;

pub type PointerWithPayloadNode = PointerWithPayload<Node, MaybeReduceResultKind, 3>;

pub type PointerWithPayloadVoidZoneCompactSetTag = PointerWithPayload<(), ZoneCompactSetTag, 2>;

pub type PointerWithPayloadVoidNodeType = PointerWithPayload<(), HAMTNodeType, 1>;

pub type PointerWithPayloadVoidRegisterStateFlags = PointerWithPayload<(), RegisterStateFlags, 2>;

impl<PointerType: Copy, PayloadType: Copy> PointerWithPayload<PointerType, PayloadType, 2> {
    #[inline]
    pub unsafe fn new() -> Self { Self { pointer_with_payload: 0, _of: std::marker::PhantomData } }
}

impl<PointerType: Copy, PayloadType: Copy, const NUM_PAYLOAD_BITS: i32>
    PointerWithPayload<PointerType, PayloadType, NUM_PAYLOAD_BITS>
{
    #[inline]
    pub unsafe fn with_pointer(pointer: *mut PointerType) -> Self {
        Self { pointer_with_payload: pointer as usize, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_pointer_and_payload<T: Copy>(pointer: T, payload: PayloadType) -> Self
    where
        Self: Update<T, PayloadType>,
    {
        let mut this = Self { pointer_with_payload: 0, _of: std::marker::PhantomData };
        <Self as Update<T, PayloadType>>::update(&raw mut this, pointer, payload);
        this
    }

    #[inline(always)]
    pub unsafe fn get_pointer<T: Copy, const N: usize>(self) -> *mut T { (self.pointer_with_payload & N) as *mut T }
}

impl PointerWithPayloadNode {
    #[inline]
    pub unsafe fn with_payload(payload: MaybeReduceResultKind) -> Self {
        Self { pointer_with_payload: payload as usize, _of: std::marker::PhantomData }
    }

    /// An optimized version of get_pointer for when we know the payload value.
    #[inline(always)]
    pub unsafe fn get_pointer_with_known_payload(self, payload: MaybeReduceResultKind) -> *mut Node {
        self.pointer_with_payload.wrapping_sub(payload as usize) as *mut Node
    }

    #[inline(always)]
    pub unsafe fn get_payload_maybe_reduce_result_kind(self) -> MaybeReduceResultKind {
        MaybeReduceResultKind::kind((self.pointer_with_payload & Self::PAYLOAD_MASK) as u32)
    }

    pub const PAYLOAD_MASK: usize = (1 << 3) - 1;
}

impl PointerWithPayloadVoidZoneCompactSetTag {
    #[inline]
    pub unsafe fn with_payload(payload: ZoneCompactSetTag) -> Self {
        Self { pointer_with_payload: payload as usize, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn get_pointer_with_known_payload(self, payload: ZoneCompactSetTag) -> *mut rt::c_void {
        self.pointer_with_payload.wrapping_sub(payload as usize) as *mut rt::c_void
    }

    #[inline(always)]
    pub unsafe fn update_zone_compact_set_tag(
        this: *mut Self,
        new_pointer: *mut rt::c_void,
        new_payload: ZoneCompactSetTag,
    ) {
        (*this).pointer_with_payload = new_pointer as usize | new_payload as usize;
    }
}

impl PointerWithPayloadAstRawString {
    #[inline(always)]
    pub unsafe fn get_pointer_ast_raw_string(self) -> *const AstRawString {
        (self.pointer_with_payload & Self::POINTER_MASK) as *const AstRawString
    }

    #[inline(always)]
    pub unsafe fn update_name_type(this: *mut Self, new_pointer: *const AstRawString, new_payload: NameType) {
        (*this).pointer_with_payload = new_pointer as usize | new_payload as usize;
    }

    #[inline(always)]
    pub unsafe fn get_payload_name_type(self) -> NameType {
        NameType::name_type((self.pointer_with_payload & PAYLOAD_MASK_2) as u8)
    }

    pub const POINTER_MASK: usize = !PAYLOAD_MASK_2;
}

impl PointerWithPayloadVoidNodeType {
    #[inline(always)]
    pub unsafe fn get_pointer_with_known_payload(self, payload: HAMTNodeType) -> *mut rt::c_void {
        self.pointer_with_payload.wrapping_sub(payload as usize) as *mut rt::c_void
    }

    #[inline(always)]
    pub unsafe fn update_node_type(this: *mut Self, new_pointer: *mut rt::c_void, new_payload: HAMTNodeType) {
        (*this).pointer_with_payload = new_pointer as usize | new_payload as usize;
    }
}

impl<T: Copy, U: Copy> PointerWithPayload<ParserBaseFunctionState<T, U>, bool, 1> {
    #[inline(always)]
    pub unsafe fn arrow<const N: usize>(self) -> *mut ParserBaseFunctionState<T, U> {
        self.get_pointer::<ParserBaseFunctionState<T, U>, N>()
    }
}

impl<PointerType: Copy> PointerWithPayload<PointerType, bool, 1> {
    #[inline(always)]
    pub unsafe fn update(this: *mut Self, new_pointer: *mut PointerType, new_payload: bool) {
        (*this).pointer_with_payload = new_pointer as usize | new_payload as usize;
    }

    #[inline(always)]
    pub unsafe fn get_payload(self) -> bool { (self.pointer_with_payload & PAYLOAD_MASK_1) != 0 }
}

impl PointerWithPayloadVoidRegisterStateFlags {
    #[inline(always)]
    pub unsafe fn update_register_state_flags(
        this: *mut Self,
        new_pointer: *mut rt::c_void,
        new_payload: RegisterStateFlags,
    ) {
        (*this).pointer_with_payload = new_pointer as usize | new_payload.to_usize();
    }

    #[inline(always)]
    pub unsafe fn get_payload_register_state_flags(self) -> RegisterStateFlags {
        RegisterStateFlags::new(self.pointer_with_payload & PAYLOAD_MASK_2)
    }

    pub const POINTER_MASK: usize = !PAYLOAD_MASK_2;
}

impl PointerWithPayloadRareData {
    #[inline(always)]
    pub unsafe fn set_pointer(this: *mut Self, newptr: *mut ClassScopeRareData) {
        (*this).pointer_with_payload = newptr as usize | ((*this).pointer_with_payload & PAYLOAD_MASK_1);
    }

    #[inline(always)]
    pub unsafe fn set_payload(this: *mut Self, new_payload: bool) {
        let new_payload_ptr = new_payload as usize;
        (*this).pointer_with_payload = ((*this).pointer_with_payload & Self::POINTER_MASK) | new_payload_ptr;
    }

    pub const POINTER_MASK: usize = !PAYLOAD_MASK_1;
}

impl PointerWithPayloadVoidZoneCompactSetTag {
    #[inline(always)]
    pub unsafe fn get_payload_zone_compact_set_tag_2(self) -> ZoneCompactSetTag {
        ZoneCompactSetTag::tag_map_ref((self.pointer_with_payload & PAYLOAD_MASK_2) as u32)
    }
}

impl PointerWithPayloadVoidNodeType {
    #[inline(always)]
    pub unsafe fn get_payload_node_type_2(self) -> HAMTNodeType {
        HAMTNodeType::node_type_value_node((self.pointer_with_payload & PAYLOAD_MASK_1) as u8)
    }
}

impl<PayloadType: Copy, const NUM_PAYLOAD_BITS: i32> PointerWithPayload<(), PayloadType, NUM_PAYLOAD_BITS> {
    #[inline]
    pub unsafe fn raw(self) -> usize { self.pointer_with_payload }
}

pub const PAYLOAD_MASK_2: usize = (1 << 2) - 1;

pub const PAYLOAD_MASK_1: usize = (1 << 1) - 1;

impl PointerWithPayloadExpression {
    pub const POINTER_MASK: usize = !PAYLOAD_MASK_1;
}

impl PointerWithPayloadFunctionState {
    pub const POINTER_MASK: usize = !PAYLOAD_MASK_1;
}

impl PointerWithPayloadFunctionState_2 {
    pub const POINTER_MASK: usize = !PAYLOAD_MASK_1;
}

pub trait Update<T, PayloadType>: Sized {
    unsafe fn update(this: *mut Self, new_pointer: T, new_payload: PayloadType);
}

impl Update<*const AstRawString, NameType> for PointerWithPayloadAstRawString {
    #[inline(always)]
    unsafe fn update(this: *mut Self, new_pointer: *const AstRawString, new_payload: NameType) {
        PointerWithPayloadAstRawString::update_name_type(this, new_pointer, new_payload)
    }
}

impl<PointerType: Copy> Update<*mut PointerType, bool> for PointerWithPayload<PointerType, bool, 1> {
    #[inline(always)]
    unsafe fn update(this: *mut Self, new_pointer: *mut PointerType, new_payload: bool) {
        PointerWithPayload::<PointerType, bool, 1>::update(this, new_pointer, new_payload)
    }
}

impl Update<*mut rt::c_void, ZoneCompactSetTag> for PointerWithPayloadVoidZoneCompactSetTag {
    #[inline(always)]
    unsafe fn update(this: *mut Self, new_pointer: *mut rt::c_void, new_payload: ZoneCompactSetTag) {
        PointerWithPayloadVoidZoneCompactSetTag::update_zone_compact_set_tag(this, new_pointer, new_payload)
    }
}

impl Update<*mut rt::c_void, HAMTNodeType> for PointerWithPayloadVoidNodeType {
    #[inline(always)]
    unsafe fn update(this: *mut Self, new_pointer: *mut rt::c_void, new_payload: HAMTNodeType) {
        PointerWithPayloadVoidNodeType::update_node_type(this, new_pointer, new_payload)
    }
}

impl Update<*mut rt::c_void, RegisterStateFlags> for PointerWithPayloadVoidRegisterStateFlags {
    #[inline(always)]
    unsafe fn update(this: *mut Self, new_pointer: *mut rt::c_void, new_payload: RegisterStateFlags) {
        PointerWithPayloadVoidRegisterStateFlags::update_register_state_flags(this, new_pointer, new_payload)
    }
}

pub unsafe fn eq(lhs: PointerWithPayloadVoidZoneCompactSetTag, rhs: PointerWithPayloadVoidZoneCompactSetTag) -> bool {
    lhs.raw() == rhs.raw()
}
