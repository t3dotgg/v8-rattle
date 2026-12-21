// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/pointer-with-payload.h

use std::marker::PhantomData;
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
use rt::{Place as _, Ptr, Text as _};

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
    pub _of: PhantomData<(PointerType, PayloadType)>,
}

pub type PointerWithPayloadFunctionState =
    PointerWithPayload<ParserBaseFunctionState<Parser, Ptr<BreakableStatement>>, bool, 1>;

pub type RegisterState = PointerWithPayload<(), RegisterStateFlags, 2>;

impl<PointerType: Copy, PayloadType: Copy> PointerWithPayload<PointerType, PayloadType, 2> {
    #[inline]
    pub unsafe fn new() -> Self { Self { pointer_with_payload: 0, _of: PhantomData } }
}

impl<PointerType: Copy, PayloadType: Copy, const NUM_PAYLOAD_BITS: i32>
    PointerWithPayload<PointerType, PayloadType, NUM_PAYLOAD_BITS>
{
    #[inline]
    // DCHECK_EQ(get_pointer(), pointer);
    // DCHECK_EQ(get_payload(), static_cast<PayloadType>(0));
    pub unsafe fn with_pointer(pointer: Ptr<PointerType>) -> Self {
        Self { pointer_with_payload: pointer.raw() as usize, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_pointer_and_payload<T: Copy>(pointer: Ptr<T>, payload: PayloadType) -> Self
    where
        Self: Update<T, PayloadType>,
    {
        let this = Self { pointer_with_payload: 0, _of: PhantomData };
        <Self as Update<T, PayloadType>>::update(&this, pointer, payload);
        this
    }

    #[inline(always)]
    pub unsafe fn get_pointer<T: Copy, const N: usize>(self) -> Ptr<T> {
        Ptr::new((self.pointer_with_payload & N) as *mut T)
    }
}

impl PointerWithPayload<Node, MaybeReduceResultKind, 3> {
    #[inline]
    // DCHECK_EQ(get_pointer(), nullptr);
    // DCHECK_EQ(get_payload(), payload);
    pub unsafe fn with_payload(payload: MaybeReduceResultKind) -> Self {
        Self { pointer_with_payload: payload as usize, _of: PhantomData }
    }

    /// An optimized version of get_pointer for when we know the payload value.
    #[inline(always)]
    // DCHECK_EQ(get_payload(), payload);
    pub unsafe fn get_pointer_with_known_payload(self, payload: MaybeReduceResultKind) -> Ptr<Node> {
        Ptr::new(self.pointer_with_payload.wrapping_sub(payload as usize) as *mut Node)
    }

    #[inline(always)]
    pub unsafe fn get_payload(self) -> MaybeReduceResultKind {
        MaybeReduceResultKind::from_raw((self.pointer_with_payload & Self::PAYLOAD_MASK) as u32)
    }

    pub const PAYLOAD_MASK: usize = (1 << 3) - 1;
}

impl PointerWithPayload<(), ZoneCompactSetTag, 2> {
    #[inline]
    // DCHECK_EQ(get_pointer(), nullptr);
    // DCHECK_EQ(get_payload(), payload);
    pub unsafe fn with_payload(payload: ZoneCompactSetTag) -> Self {
        Self { pointer_with_payload: payload as usize, _of: PhantomData }
    }

    #[inline(always)]
    // DCHECK_EQ(get_payload(), payload);
    pub unsafe fn get_pointer_with_known_payload(self, payload: ZoneCompactSetTag) -> Ptr<rt::c_void> {
        Ptr::new(self.pointer_with_payload.wrapping_sub(payload as usize) as *mut rt::c_void)
    }

    #[inline(always)]
    pub unsafe fn update(&self, new_pointer: Ptr<rt::c_void>, new_payload: ZoneCompactSetTag) {
        self.m().pointer_with_payload = new_pointer.raw() as usize | new_payload as usize;
        // DCHECK_EQ(get_payload(), new_payload);
        // DCHECK_EQ(get_pointer(), new_pointer);
    }
}

impl PointerWithPayload<(), HAMTNodeType, 1> {
    #[inline(always)]
    // DCHECK_EQ(get_payload(), payload);
    pub unsafe fn get_pointer_with_known_payload(self, payload: HAMTNodeType) -> Ptr<rt::c_void> {
        Ptr::new(self.pointer_with_payload.wrapping_sub(payload as usize) as *mut rt::c_void)
    }

    #[inline(always)]
    pub unsafe fn update(&self, new_pointer: Ptr<rt::c_void>, new_payload: HAMTNodeType) {
        self.m().pointer_with_payload = new_pointer.raw() as usize | new_payload as usize;
        // DCHECK_EQ(get_payload(), new_payload);
        // DCHECK_EQ(get_pointer(), new_pointer);
    }
}

impl<T: Copy, U: Copy> PointerWithPayload<ParserBaseFunctionState<T, U>, bool, 1> {
    #[inline(always)]
    pub unsafe fn arrow<const N: usize>(self) -> Ptr<ParserBaseFunctionState<T, U>> {
        self.get_pointer::<ParserBaseFunctionState<T, U>, N>()
    }
}

impl PointerWithPayload<AstRawString, NameType, 2> {
    #[inline(always)]
    pub unsafe fn update(&self, new_pointer: Ptr<AstRawString>, new_payload: NameType) {
        self.m().pointer_with_payload = new_pointer.raw() as usize | new_payload as usize;
        // DCHECK_EQ(get_payload(), new_payload);
        // DCHECK_EQ(get_pointer(), new_pointer);
    }

    #[inline(always)]
    pub unsafe fn get_payload(self) -> NameType {
        NameType::from_raw((self.pointer_with_payload & PAYLOAD_MASK_2) as u8)
    }

    pub const POINTER_MASK: usize = !PAYLOAD_MASK_2;
}

impl<PointerType: Copy> PointerWithPayload<PointerType, bool, 1> {
    #[inline(always)]
    pub unsafe fn update(&self, new_pointer: Ptr<PointerType>, new_payload: bool) {
        self.m().pointer_with_payload = new_pointer.raw() as usize | new_payload as usize;
        // DCHECK_EQ(get_payload(), new_payload);
        // DCHECK_EQ(get_pointer(), new_pointer);
    }

    #[inline(always)]
    pub unsafe fn get_payload(self) -> bool { (self.pointer_with_payload & PAYLOAD_MASK_1) != 0 }
}

impl RegisterState {
    #[inline(always)]
    pub unsafe fn update(&self, new_pointer: Ptr<rt::c_void>, new_payload: RegisterStateFlags) {
        self.m().pointer_with_payload = new_pointer.raw() as usize | new_payload.to_usize();
        // DCHECK_EQ(get_payload(), new_payload);
        // DCHECK_EQ(get_pointer(), new_pointer);
    }

    #[inline(always)]
    pub unsafe fn get_payload(self) -> RegisterStateFlags {
        RegisterStateFlags::new(self.pointer_with_payload & PAYLOAD_MASK_2)
    }

    pub const POINTER_MASK: usize = !PAYLOAD_MASK_2;
}

impl PointerWithPayload<ClassScopeRareData, bool, 1> {
    #[inline(always)]
    pub unsafe fn set_pointer(&self, newptr: Ptr<ClassScopeRareData>) {
        // DCHECK_EQ(reinterpret_cast<uintptr_t>(newptr) & kPayloadMask, 0);
        self.m().pointer_with_payload = newptr.raw() as usize | (self.pointer_with_payload & PAYLOAD_MASK_1);
        // DCHECK_EQ(get_pointer(), newptr);
    }

    #[inline(always)]
    pub unsafe fn set_payload(&self, new_payload: bool) {
        let new_payload_ptr = new_payload as usize;
        // DCHECK_EQ(new_payload_ptr & kPayloadMask, new_payload_ptr);
        self.m().pointer_with_payload = (self.pointer_with_payload & Self::POINTER_MASK) | new_payload_ptr;
        // DCHECK_EQ(get_payload(), new_payload);
    }

    pub const POINTER_MASK: usize = !PAYLOAD_MASK_1;
}

impl PointerWithPayload<(), ZoneCompactSetTag, 2> {
    #[inline(always)]
    pub unsafe fn get_payload_zone_compact_set_tag(self) -> ZoneCompactSetTag {
        ZoneCompactSetTag::from_raw_map_ref((self.pointer_with_payload & PAYLOAD_MASK_2) as u32)
    }
}

impl PointerWithPayload<(), HAMTNodeType, 1> {
    #[inline(always)]
    pub unsafe fn get_payload_node_type(self) -> HAMTNodeType {
        HAMTNodeType::from_raw_value_node((self.pointer_with_payload & PAYLOAD_MASK_1) as u8)
    }
}

impl<PayloadType: Copy, const NUM_PAYLOAD_BITS: i32> PointerWithPayload<(), PayloadType, NUM_PAYLOAD_BITS> {
    #[inline]
    pub unsafe fn raw(self) -> usize { self.pointer_with_payload }
}

pub const PAYLOAD_MASK_2: usize = (1 << 2) - 1;

pub const PAYLOAD_MASK_1: usize = (1 << 1) - 1;

impl PointerWithPayload<Expression, bool, 1> {
    pub const POINTER_MASK: usize = !PAYLOAD_MASK_1;
}

impl PointerWithPayloadFunctionState {
    pub const POINTER_MASK: usize = !PAYLOAD_MASK_1;
}

impl PointerWithPayload<ParserBaseFunctionState<PreParser>, bool, 1> {
    pub const POINTER_MASK: usize = !PAYLOAD_MASK_1;
}

rt::leads!(PointerWithPayloadFunctionState => ParserBaseFunctionState<Parser, Ptr<BreakableStatement>>, |this| this.arrow::<{ PointerWithPayloadFunctionState::POINTER_MASK }>());

rt::leads!(PointerWithPayload<ParserBaseFunctionState<PreParser>, bool, 1> => ParserBaseFunctionState<PreParser>, |this| this.arrow::<{ PointerWithPayload::<ParserBaseFunctionState<PreParser>, bool, 1>::POINTER_MASK }>());

pub trait Update<T, PayloadType>: Sized {
    unsafe fn update(&self, new_pointer: Ptr<T>, new_payload: PayloadType);
}

rt::forward!(PointerWithPayload<AstRawString, NameType, 2> as Update<AstRawString, NameType>: update(&self, new_pointer: Ptr<AstRawString>, new_payload: NameType) = Self::update);

impl<PointerType: Copy> Update<PointerType, bool> for PointerWithPayload<PointerType, bool, 1> {
    #[inline(always)]
    unsafe fn update(&self, new_pointer: Ptr<PointerType>, new_payload: bool) {
        PointerWithPayload::<PointerType, bool, 1>::update(self, new_pointer, new_payload)
    }
}

impl Update<rt::c_void, ZoneCompactSetTag> for PointerWithPayload<(), ZoneCompactSetTag, 2> {
    #[inline(always)]
    unsafe fn update(&self, new_pointer: Ptr<rt::c_void>, new_payload: ZoneCompactSetTag) {
        PointerWithPayload::<(), ZoneCompactSetTag, 2>::update(self, new_pointer, new_payload)
    }
}

impl Update<rt::c_void, HAMTNodeType> for PointerWithPayload<(), HAMTNodeType, 1> {
    #[inline(always)]
    unsafe fn update(&self, new_pointer: Ptr<rt::c_void>, new_payload: HAMTNodeType) {
        PointerWithPayload::<(), HAMTNodeType, 1>::update(self, new_pointer, new_payload)
    }
}

rt::forward!(RegisterState as Update<rt::c_void, RegisterStateFlags>: update(&self, new_pointer: Ptr<rt::c_void>, new_payload: RegisterStateFlags) = Self::update);

pub unsafe fn eq(
    lhs: PointerWithPayload<(), ZoneCompactSetTag, 2>,
    rhs: PointerWithPayload<(), ZoneCompactSetTag, 2>,
) -> bool {
    lhs.raw() == rhs.raw()
}
