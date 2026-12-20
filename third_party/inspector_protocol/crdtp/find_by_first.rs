// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/find_by_first.h

use crate::src::copies::lib::__algorithm::lower_bound::{
    lower_bound_0ac3, lower_bound_365e, lower_bound_4d37, lower_bound_4e75, lower_bound_552f, lower_bound_a880,
    lower_bound_d3d5, lower_bound_f9f7,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    op_eq___wrap_iter_1158_ref, op_eq___wrap_iter_5547_ref, op_eq___wrap_iter_6549_ref, op_eq___wrap_iter_7cd1_ref,
    op_eq___wrap_iter_90f4_ref, op_eq___wrap_iter_93dc_ref, op_eq___wrap_iter_9fa1_ref, op_eq___wrap_iter_bf30_ref,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_span_const_u8_member_022b3, __Cr_pair_span_const_u8_member_1a949, __Cr_pair_span_const_u8_member_1bc98,
    __Cr_pair_span_const_u8_member_220ec, __Cr_pair_span_const_u8_member_5423f, __Cr_pair_span_const_u8_member_f376f,
    pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_pair_span_const_u8_member_061d2, __Cr_vector_pair_span_const_u8_member_239e3,
    __Cr_vector_pair_span_const_u8_member_78729, __Cr_vector_pair_span_const_u8_member_c2176,
    __Cr_vector_pair_span_const_u8_member_c4570, __Cr_vector_pair_span_const_u8_member_cad76, vector_3d19,
    vector_pair_span_const_u8_span_const_u8,
};
use crate::src::copies::lib::span::span_const_u8;
use crate::third_party::inspector_protocol::crdtp::dispatch::DomainDispatcher;
use crate::third_party::inspector_protocol::crdtp::span::{SpanEquals_span_const_u8, SpanLessThan_span_const_u8};

// In this variant, the template parameter |T| is a value type and a
// |default_value| is provided.
pub unsafe fn FindByFirst_span_const_u8(
    sorted_by_first: *const vector_pair_span_const_u8_span_const_u8,
    key: span_const_u8,
    default_value: span_const_u8,
) -> span_const_u8 {
    let it = lower_bound_4e75(
        vector_pair_span_const_u8_span_const_u8::begin_const(sorted_by_first),
        vector_pair_span_const_u8_span_const_u8::end_const(sorted_by_first),
        &raw const key,
        FindByFirst_span_const_u8_Lambda { _empty: 0 },
    );
    let a_2 = vector_pair_span_const_u8_span_const_u8::end_const(sorted_by_first);
    if !op_eq___wrap_iter_6549_ref(it, a_2) && SpanEquals_span_const_u8((*it.op_arrow()).first, key) {
        (*it.op_arrow()).second
    } else {
        default_value
    }
}

pub unsafe fn v8_crdtp_FindByFirst_member_vector_pair_span_const_u8_member_ref_span_const_11d5d(
    sorted_by_first: *const __Cr_vector_pair_span_const_u8_member_cad76,
    key: span_const_u8,
    default_value: rt::MemberFn,
) -> rt::MemberFn {
    let it = lower_bound_f9f7(
        __Cr_vector_pair_span_const_u8_member_cad76::begin(sorted_by_first),
        __Cr_vector_pair_span_const_u8_member_cad76::end(sorted_by_first),
        &raw const key,
        v8_crdtp_FindByFirst_member_Lambda_34_dc7f0 { _empty: 0 },
    );
    let a_2 = __Cr_vector_pair_span_const_u8_member_cad76::end(sorted_by_first);
    if !op_eq___wrap_iter_5547_ref(it, a_2) && SpanEquals_span_const_u8((*it.op_arrow()).first, key) {
        (*it.op_arrow()).second
    } else {
        default_value
    }
}

pub unsafe fn v8_crdtp_FindByFirst_member_vector_pair_span_const_u8_member_ref_span_const_f7bf6(
    sorted_by_first: *const __Cr_vector_pair_span_const_u8_member_061d2,
    key: span_const_u8,
    default_value: rt::MemberFn,
) -> rt::MemberFn {
    let it = lower_bound_a880(
        __Cr_vector_pair_span_const_u8_member_061d2::begin(sorted_by_first),
        __Cr_vector_pair_span_const_u8_member_061d2::end(sorted_by_first),
        &raw const key,
        v8_crdtp_FindByFirst_member_Lambda_34_de916 { _empty: 0 },
    );
    let a_2 = __Cr_vector_pair_span_const_u8_member_061d2::end(sorted_by_first);
    if !op_eq___wrap_iter_1158_ref(it, a_2) && SpanEquals_span_const_u8((*it.op_arrow()).first, key) {
        (*it.op_arrow()).second
    } else {
        default_value
    }
}

pub unsafe fn v8_crdtp_FindByFirst_member_vector_pair_span_const_u8_member_ref_span_const_c4952(
    sorted_by_first: *const __Cr_vector_pair_span_const_u8_member_78729,
    key: span_const_u8,
    default_value: rt::MemberFn,
) -> rt::MemberFn {
    let it = lower_bound_d3d5(
        __Cr_vector_pair_span_const_u8_member_78729::begin(sorted_by_first),
        __Cr_vector_pair_span_const_u8_member_78729::end(sorted_by_first),
        &raw const key,
        v8_crdtp_FindByFirst_member_Lambda_34_dbfbf { _empty: 0 },
    );
    let a_2 = __Cr_vector_pair_span_const_u8_member_78729::end(sorted_by_first);
    if !op_eq___wrap_iter_7cd1_ref(it, a_2) && SpanEquals_span_const_u8((*it.op_arrow()).first, key) {
        (*it.op_arrow()).second
    } else {
        default_value
    }
}

pub unsafe fn v8_crdtp_FindByFirst_member_vector_pair_span_const_u8_member_ref_span_const_e2732(
    sorted_by_first: *const __Cr_vector_pair_span_const_u8_member_c2176,
    key: span_const_u8,
    default_value: rt::MemberFn,
) -> rt::MemberFn {
    let it = lower_bound_0ac3(
        __Cr_vector_pair_span_const_u8_member_c2176::begin(sorted_by_first),
        __Cr_vector_pair_span_const_u8_member_c2176::end(sorted_by_first),
        &raw const key,
        v8_crdtp_FindByFirst_member_Lambda_34_59b5d { _empty: 0 },
    );
    let a_2 = __Cr_vector_pair_span_const_u8_member_c2176::end(sorted_by_first);
    if !op_eq___wrap_iter_90f4_ref(it, a_2) && SpanEquals_span_const_u8((*it.op_arrow()).first, key) {
        (*it.op_arrow()).second
    } else {
        default_value
    }
}

pub unsafe fn v8_crdtp_FindByFirst_member_vector_pair_span_const_u8_member_ref_span_const_2ce90(
    sorted_by_first: *const __Cr_vector_pair_span_const_u8_member_c4570,
    key: span_const_u8,
    default_value: rt::MemberFn,
) -> rt::MemberFn {
    let it = lower_bound_365e(
        __Cr_vector_pair_span_const_u8_member_c4570::begin(sorted_by_first),
        __Cr_vector_pair_span_const_u8_member_c4570::end(sorted_by_first),
        &raw const key,
        v8_crdtp_FindByFirst_member_Lambda_34_73dee { _empty: 0 },
    );
    let a_2 = __Cr_vector_pair_span_const_u8_member_c4570::end(sorted_by_first);
    if !op_eq___wrap_iter_93dc_ref(it, a_2) && SpanEquals_span_const_u8((*it.op_arrow()).first, key) {
        (*it.op_arrow()).second
    } else {
        default_value
    }
}

pub unsafe fn v8_crdtp_FindByFirst_member_vector_pair_span_const_u8_member_ref_span_const_fde72(
    sorted_by_first: *const __Cr_vector_pair_span_const_u8_member_239e3,
    key: span_const_u8,
    default_value: rt::MemberFn,
) -> rt::MemberFn {
    let it = lower_bound_4d37(
        __Cr_vector_pair_span_const_u8_member_239e3::begin(sorted_by_first),
        __Cr_vector_pair_span_const_u8_member_239e3::end(sorted_by_first),
        &raw const key,
        v8_crdtp_FindByFirst_member_Lambda_34_9708d { _empty: 0 },
    );
    let a_2 = __Cr_vector_pair_span_const_u8_member_239e3::end(sorted_by_first);
    if !op_eq___wrap_iter_9fa1_ref(it, a_2) && SpanEquals_span_const_u8((*it.op_arrow()).first, key) {
        (*it.op_arrow()).second
    } else {
        default_value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_FindByFirst_member_Lambda_34_9708d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirst_span_const_u8_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_FindByFirst_member_Lambda_34_59b5d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_FindByFirst_member_Lambda_34_73dee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_FindByFirst_member_Lambda_34_de916 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_FindByFirst_member_Lambda_34_dbfbf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_FindByFirst_member_Lambda_34_dc7f0 {
    pub _empty: u8,
}

impl FindByFirst_span_const_u8_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, left: *const pair_span_const_u8_span_const_u8, right: span_const_u8) -> bool {
        SpanLessThan_span_const_u8((*left).first, right)
    }
}

impl v8_crdtp_FindByFirst_member_Lambda_34_dc7f0 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: *const __Cr_pair_span_const_u8_member_5423f,
        right: span_const_u8,
    ) -> bool {
        SpanLessThan_span_const_u8((*left).first, right)
    }
}

impl v8_crdtp_FindByFirst_member_Lambda_34_de916 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: *const __Cr_pair_span_const_u8_member_1a949,
        right: span_const_u8,
    ) -> bool {
        SpanLessThan_span_const_u8((*left).first, right)
    }
}

impl v8_crdtp_FindByFirst_member_Lambda_34_dbfbf {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: *const __Cr_pair_span_const_u8_member_f376f,
        right: span_const_u8,
    ) -> bool {
        SpanLessThan_span_const_u8((*left).first, right)
    }
}

impl v8_crdtp_FindByFirst_member_Lambda_34_59b5d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: *const __Cr_pair_span_const_u8_member_220ec,
        right: span_const_u8,
    ) -> bool {
        SpanLessThan_span_const_u8((*left).first, right)
    }
}

impl v8_crdtp_FindByFirst_member_Lambda_34_73dee {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: *const __Cr_pair_span_const_u8_member_1bc98,
        right: span_const_u8,
    ) -> bool {
        SpanLessThan_span_const_u8((*left).first, right)
    }
}

impl v8_crdtp_FindByFirst_member_Lambda_34_9708d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: *const __Cr_pair_span_const_u8_member_022b3,
        right: span_const_u8,
    ) -> bool {
        SpanLessThan_span_const_u8((*left).first, right)
    }
}

// In this variant, the template parameter |T| is a class or struct that's
// instantiated in std::unique_ptr, and we return either a T* or a nullptr.
pub unsafe fn FindByFirst_DomainDispatcher(
    sorted_by_first: *const vector_3d19,
    key: span_const_u8,
) -> *mut DomainDispatcher {
    let it = lower_bound_552f(
        vector_3d19::begin_const(sorted_by_first),
        vector_3d19::end_const(sorted_by_first),
        &raw const key,
        FindByFirst_DomainDispatcher_Lambda { _empty: 0 },
    );
    let a_2 = vector_3d19::end_const(sorted_by_first);
    if !op_eq___wrap_iter_bf30_ref(it, a_2) && SpanEquals_span_const_u8((*it.op_arrow()).first, key) {
        (*it.op_arrow()).second.get()
    } else {
        std::ptr::null_mut::<DomainDispatcher>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirst_DomainDispatcher_Lambda {
    pub _empty: u8,
}

impl FindByFirst_DomainDispatcher_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, left: *const pair_span_const_u8_f2cd, right: span_const_u8) -> bool {
        SpanLessThan_span_const_u8((*left).first, right)
    }
}
