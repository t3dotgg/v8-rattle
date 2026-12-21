// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::include::v8_isolate::IsolateGroup;
use crate::include::v8_metrics::RecorderContextId;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::{eq_2, vector};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::GCEpoch;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::map::Map;
use crate::src::objects::oddball::{True, Undefined};
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedObject, TaggedReadOnly, TaggedUnion, TaggedUnionMapJSReceiver};
use crate::src::objects::union::Union;
use crate::test_::cctest::copies::lib::optional;
use crate::test_::cctest::test_api::ContextId;
use crate::test_::shared::copies::src::base::strong_alias::cmp;
use rt::{Place as _, Ptr, Text as _};

#[inline(always)]
pub unsafe fn cmp_eq_impl_string_view(lhs: string_view, rhs: string_view) -> bool { eq(lhs, rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_string(
    lhs: Ptr<vector<string, allocator<string>>>,
    rhs: Ptr<vector<string, allocator<string>>>,
) -> bool {
    eq_2(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_isolate_group(lhs: Ptr<IsolateGroup>, rhs: Ptr<IsolateGroup>) -> bool { (*lhs).eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_time_delta(lhs: TimeDelta, rhs: TimeDelta) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_true(lhs: TaggedObject, rhs: TaggedReadOnly<ReadOnly<True>, Tagged<True>>) -> bool {
    lhs.eq(rhs.base.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_js_receiver(lhs: TaggedObject, rhs: TaggedUnion<Union<JSReceiver, Undefined>>) -> bool {
    lhs.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_map(lhs: TaggedUnionMapJSReceiver, rhs: Tagged<Map>) -> bool {
    lhs.base.base.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_context_id(lhs: RecorderContextId, rhs: RecorderContextId) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptrrtcvoid(lhs: Ptr<rt::c_void>, rhs: Ptr<rt::c_void>) -> bool {
    Ptr::<rt::c_void>::null() == Ptr::null()
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_usize(lhs: usize, rhs: Ptr<optional_2<usize>>) -> bool { optional::eq(lhs.p(), rhs) }

#[inline(always)]
pub unsafe fn cmp_lt_impl(lhs: GCEpoch, rhs: GCEpoch) -> bool {
    lt_strong_ordering_2(cmp(lhs, rhs), CmpUnspecifiedParam { _empty: 0 })
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_instance_type(lhs: i32, rhs: InstanceType) -> bool { lhs >= 0 && lhs as u32 == rhs as u32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_usize_2(lhs: i64, rhs: usize) -> bool { lhs >= 0 && lhs as u64 == rhs as u64 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_context_id_2(lhs: isize, rhs: ContextId) -> bool { lhs >= 0 && lhs as usize == rhs as usize }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u32(lhs: isize, rhs: u32) -> bool { lhs >= 0 && lhs as usize == rhs as usize }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ir_opcode_value(lhs: i16, rhs: IrOpcodeValue) -> bool {
    lhs >= 0 && lhs as u16 as u32 == rhs as u32
}
