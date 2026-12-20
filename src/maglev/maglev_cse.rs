// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-cse.h

use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::array::{__Cr_array_92459, __Cr_array_b7f31};
use crate::lib::tuple::{
    __Cr_apply_Lambda_ref_T_1370_27fe9, __Cr_apply_Lambda_ref_T_1370_bc041, __Cr_apply_Lambda_ref_T_1370_fd94d,
    __Cr_apply_Lambda_ref_tuple_ref_1370_29647, apply_Lambda_ref_tuple_bool_ref_1370,
};
use crate::src::base::hashing::{
    base_hash_value_T_275_5b02b, base_hash_value_T_296_3a601, base_hash_value_T_296_8f6ef, base_hash_value_T_296_a6b7f,
    base_hash_value_T_296_dce81, base_hash_value_T_307_a62fd, hash_value_bool, hash_value_i32, hash_value_u32,
    hash_value_usize,
};
use crate::src::common::globals::MaybeAssignedFlag;
use crate::src::compiler::heap_refs::{
    HeapObjectRef, InternalizedStringRef, JSTypedArrayRef, MapRef, NameRef, ObjectData, ObjectRef, OptionalRef,
    WeakHomomorphicFixedArrayRef,
};
use crate::src::copies::base::hashing::{hash_value_Float64, hash_value_OptionalMapRef};
use crate::src::copies::lib::tuple::{
    __Cr_apply_Lambda_tuple_NameRef_Lambda_ref_tuple_NameRef_ref_1370_ea66c, apply_Lambda_5cd7, apply_Lambda_67ac,
    apply_Lambda_7d86, apply_Lambda_9133, apply_Lambda_9b75, apply_Lambda_a79d, apply_Lambda_a81a,
};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_ir::{
    AssertCondition, AssertInt32, AssertPeeled, BigIntBinaryOperation, BigIntCompare, CheckDetectableCallable,
    CheckDynamicValue, CheckFloat64SameValue, CheckInstanceType, CheckInt32Condition, CheckJSDataViewBounds,
    CheckJSReceiverOrNullOrUndefined, CheckNumber, CheckString, CheckStringOrOddball, CheckStringOrStringWrapper,
    CheckSymbol, CheckType, CheckValue, CheckValueEqualsInt32, CheckValueEqualsString, CheckedInternalizedString,
    CheckedNumberOrOddballToFloat64, CheckedNumberOrOddballToHoleyFloat64, CheckedObjectToIndex, Float64Compare,
    Float64Ieee754Binary, Float64Ieee754Unary, Float64Round, Float64ToBoolean, Float64ToSilencedFloat64,
    Float64ToTagged, HoleyFloat64ToTagged, Int32Compare, Int32ToBoolean, Int32ToNumber, IntPtrToBoolean, IsArrayLength,
    IsConstantNode, NodeBase, PropertyKey, StringEqual, TestTypeOf, TestUndetectable, ThrowReferenceErrorIfTdzHole,
    ToBoolean, ToBooleanLogicalNot, TruncateCheckedNumberOrOddballToInt32, TruncateUnsafeNumberOrOddballToInt32,
    UnsafeNumberOrOddballToFloat64, UnsafeNumberOrOddballToHoleyFloat64, ValueNode,
};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::property_details::PropertyConstness;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSet_MapRef_const_iterator};

#[inline]
pub unsafe fn fast_hash_combine_usize(seed: usize, h: usize) -> usize {
    // Implementation from boost. Good enough for GVN.
    h.wrapping_add(0x9e3779b9).wrapping_add(seed << 6).wrapping_add(seed >> 2)
}

pub unsafe fn cse_gvn_hash_value_T_27_575cb(in_: u8) -> usize { base_hash_value_T_296_a6b7f(in_) }

pub unsafe fn gvn_hash_value_bool(in_: bool) -> usize { hash_value_bool(in_) }

pub unsafe fn gvn_hash_value_i32(in_: i32) -> usize { hash_value_i32(in_) }

pub unsafe fn gvn_hash_value_u32(in_: u32) -> usize { hash_value_u32(in_) }

pub unsafe fn cse_gvn_hash_value_T_27_57f27(in_: u32) -> usize { base_hash_value_T_296_3a601(in_) }

pub unsafe fn gvn_hash_value_Float64(in_: Float64) -> usize { hash_value_Float64(in_) }

pub unsafe fn gvn_hash_value_InstanceType(in_: InstanceType) -> usize { base_hash_value_T_296_dce81(in_) }

pub unsafe fn cse_gvn_hash_value_T_27_9536f(in_: i32) -> usize { base_hash_value_T_296_8f6ef(in_) }

pub unsafe fn cse_gvn_hash_value_T_27_62b81<T: Copy>(in_: *const T) -> usize { base_hash_value_T_307_a62fd::<T>(in_) }

pub unsafe fn gvn_hash_value_OptionalMapRef(in_: OptionalRef<MapRef>) -> usize { hash_value_OptionalMapRef(in_) }

#[inline]
pub unsafe fn gvn_hash_value(map: *const MapRef) -> usize { ObjectRef::hash_value(&raw const (*map).base.base) }

#[inline]
pub unsafe fn gvn_hash_value_Register_ref(reg: Register) -> usize { hash_value_i32(reg.index()) }

#[inline]
pub unsafe fn gvn_hash_value_PropertyKey_ref(key: PropertyKey) -> usize { hash_value_usize(key.data()) }

pub unsafe fn gvn_hash_value_MapRef(vector: *const ZoneCompactSet<MapRef>) -> usize {
    let mut hash = hash_value_usize((*vector).size::<ObjectData>());
    let mut begin_1 = ZoneCompactSet::<MapRef>::begin(vector);
    let end_1 = ZoneCompactSet::<MapRef>::end(vector);
    while begin_1.op_ne(end_1) {
        let e = begin_1.op_deref();
        hash = fast_hash_combine_usize(hash, gvn_hash_value(&raw const e));
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
    }
    hash
}

pub unsafe fn fast_hash_combine(seed: usize) -> usize {
    let hash = seed;
    hash
}

pub unsafe fn cse_fast_hash_combine_usize_T_74_aaceb<Args0: Copy>(seed: usize, args: *mut u8) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Lambda_76_99e77::<Args0, *mut u8>::cse_call_const_bf165(
        &cse_fast_hash_combine_Lambda_76_99e77::<Args0, *mut u8> {
            hash: &raw mut hash,
            args,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn fast_hash_combine_bool(seed: usize, args: *mut bool) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Lambda_76_99e77::<bool, *mut bool>::cse_call_const_186c0(
        &cse_fast_hash_combine_Lambda_76_99e77::<bool, *mut bool> {
            hash: &raw mut hash,
            args,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_usize_T_74_2ee69(seed: usize, args: *const u8) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Lambda_76_99e77::<*const u8, *const u8>::cse_call_const_a86ef(
        &cse_fast_hash_combine_Lambda_76_99e77::<*const u8, *const u8> {
            hash: &raw mut hash,
            args,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn fast_hash_combine_bool_ref(seed: usize, args: *const bool) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Lambda_76_99e77::<*const bool, *const bool>::cse_call_const_92802(
        &cse_fast_hash_combine_Lambda_76_99e77::<*const bool, *const bool> {
            hash: &raw mut hash,
            args,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn fast_hash_combine_i32_ref_DeoptimizeReason_ref(
    seed: usize,
    args: *const i32,
    args_3: *const DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    let t_1 = fast_hash_combine_6c29_Lambda { hash: &raw mut hash, args, _of: std::marker::PhantomData };
    fast_hash_combine_6c29_Lambda::cse_call_const_c7c09(&raw const t_1);
    cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_d666d::cse_call_const_8f143(
        &cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_d666d {
            hash: &raw mut hash,
            args: args_3,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_usize_T_74_b0955(seed: usize, args: *const u32) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Lambda_76_99e77::<*const u32, *const u32>::cse_call_const_dc885(
        &cse_fast_hash_combine_Lambda_76_99e77::<*const u32, *const u32> {
            hash: &raw mut hash,
            args,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_usize_Float64_ref_DeoptimizeReason_ref_74_c0eaa(
    seed: usize,
    args: *const Float64,
    args_3: *const DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    let t_1 = cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_f5e5e {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_f5e5e::cse_call_const_5d248(&raw const t_1);
    cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_8d7b1::cse_call_const_8f143(
        &cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_8d7b1 {
            hash: &raw mut hash,
            args: args_3,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_usize_T_74_d168d(seed: usize, args: *const i32) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Lambda_76_99e77::<*const i32, *const i32>::cse_call_const_4a5bf(
        &cse_fast_hash_combine_Lambda_76_99e77::<*const i32, *const i32> {
            hash: &raw mut hash,
            args,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn fast_hash_combine_ZoneCompactSet_MapRef_ref(seed: usize, args: *const ZoneCompactSet<MapRef>) -> usize {
    let mut hash = seed;
    fast_hash_combine_ZoneCompactSet_MapRef_ref_Lambda::cse_call_const_c18ca(
        &fast_hash_combine_ZoneCompactSet_MapRef_ref_Lambda {
            hash: &raw mut hash,
            args,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn fast_hash_combine_usize_T_DeoptimizeReason_ref_74<T: Copy>(
    seed: usize,
    args: *const T,
    args_3: *const DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    let t_1 = cse_fast_hash_combine_Lambda_76_7857d::<*const T, *const DeoptimizeReason, *const T> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_Lambda_76_7857d::<*const T, *const DeoptimizeReason, *const T>::cse_call_const_da453(
        &raw const t_1,
    );
    cse_fast_hash_combine_Lambda_76_7857d::<*const T, *const DeoptimizeReason, *const DeoptimizeReason>::cse_call_const_8f143(&cse_fast_hash_combine_Lambda_76_7857d::<*const T, *const DeoptimizeReason, *const DeoptimizeReason> { hash: &raw mut hash, args: args_3, _of: std::marker::PhantomData });
    hash
}

pub unsafe fn cse_fast_hash_combine_NameRef_ref_usize_NameRef_ref_74_1b58f(seed: usize, args: *const NameRef) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Lambda_76_99e77::<*const NameRef, *const NameRef>::cse_call_const_85b4d(
        &cse_fast_hash_combine_Lambda_76_99e77::<*const NameRef, *const NameRef> {
            hash: &raw mut hash,
            args,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_usize_AssertCondition_ref_T_74_59a1b(
    seed: usize,
    args: *const AssertCondition,
    args_3: *const u8,
) -> usize {
    let mut hash = seed;
    let t_1 = fast_hash_combine_6c29_Lambda { hash: &raw mut hash, args, _of: std::marker::PhantomData };
    fast_hash_combine_6c29_Lambda::cse_call_const_7f861(&raw const t_1);
    cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_d666d::cse_call_const_8f143(
        &cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_d666d {
            hash: &raw mut hash,
            args: args_3,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn fast_hash_combine_CheckType_ref_5085(
    seed: usize,
    args: *const CheckType,
    args_3: *const InstanceType,
    args_4: *const InstanceType,
) -> usize {
    let mut hash = seed;
    let t_1 = cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_17f1c {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_17f1c::cse_call_const_44936(&raw const t_1);
    let t_2 = cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_1d4d2 {
        hash: &raw mut hash,
        args: args_3,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_1d4d2::cse_call_const_9a8ab(&raw const t_2);
    cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_1d4d2::cse_call_const_9a8ab(
        &cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_1d4d2 {
            hash: &raw mut hash,
            args: args_4,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn fast_hash_combine_usize_i32_ref_T_74<Args1: Copy>(seed: usize, args: *mut i32, args_3: *mut u8) -> usize {
    let mut hash = seed;
    let t_1 = cse_fast_hash_combine_Lambda_76_7857d::<*mut i32, Args1, *mut i32> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_Lambda_76_7857d::<*mut i32, Args1, *mut i32>::cse_call_const_ed445(&raw const t_1);
    cse_fast_hash_combine_Lambda_76_7857d::<*mut i32, Args1, *mut u8>::cse_call_const_55035(
        &cse_fast_hash_combine_Lambda_76_7857d::<*mut i32, Args1, *mut u8> {
            hash: &raw mut hash,
            args: args_3,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn fast_hash_combine_usize_i32_ref_NodeType_ref_PropertyConstness_re<Args0: Copy>(
    seed: usize,
    args: *mut i32,
    args_3: *mut NodeType,
    args_4: *mut PropertyConstness,
    args_5: *mut PropertyKey,
    args_6: *mut IsArrayLength,
    args_7: *mut OptionalRef<MapRef>,
) -> usize {
    let mut hash = seed;
    let t_1 = cse_fast_hash_combine_Lambda_76_a6be3::<
        Args0,
        NodeType,
        PropertyConstness,
        PropertyKey,
        OptionalRef<MapRef>,
        i32,
    > {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_Lambda_76_a6be3::<Args0, NodeType, PropertyConstness, PropertyKey, OptionalRef<MapRef>, i32>::cse_call_const_417f9(&raw const t_1);
    let t_2 = cse_fast_hash_combine_Lambda_76_a6be3::<
        Args0,
        NodeType,
        PropertyConstness,
        PropertyKey,
        OptionalRef<MapRef>,
        NodeType,
    > {
        hash: &raw mut hash,
        args: args_3,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_Lambda_76_a6be3::<
        Args0,
        NodeType,
        PropertyConstness,
        PropertyKey,
        OptionalRef<MapRef>,
        NodeType,
    >::cse_call_const_2e289(&raw const t_2);
    let t_3 = cse_fast_hash_combine_Lambda_76_a6be3::<
        Args0,
        NodeType,
        PropertyConstness,
        PropertyKey,
        OptionalRef<MapRef>,
        PropertyConstness,
    > {
        hash: &raw mut hash,
        args: args_4,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_Lambda_76_a6be3::<
        Args0,
        NodeType,
        PropertyConstness,
        PropertyKey,
        OptionalRef<MapRef>,
        PropertyConstness,
    >::cse_call_const_7639d(&raw const t_3);
    let t_4 = cse_fast_hash_combine_Lambda_76_a6be3::<
        Args0,
        NodeType,
        PropertyConstness,
        PropertyKey,
        OptionalRef<MapRef>,
        PropertyKey,
    > {
        hash: &raw mut hash,
        args: args_5,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_Lambda_76_a6be3::<
        Args0,
        NodeType,
        PropertyConstness,
        PropertyKey,
        OptionalRef<MapRef>,
        PropertyKey,
    >::cse_call_const_11ceb(&raw const t_4);
    let t_5 = cse_fast_hash_combine_Lambda_76_a6be3::<
        Args0,
        NodeType,
        PropertyConstness,
        PropertyKey,
        OptionalRef<MapRef>,
        IsArrayLength,
    > {
        hash: &raw mut hash,
        args: args_6,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_Lambda_76_a6be3::<
        Args0,
        NodeType,
        PropertyConstness,
        PropertyKey,
        OptionalRef<MapRef>,
        IsArrayLength,
    >::cse_call_const_7639d(&raw const t_5);
    cse_fast_hash_combine_Lambda_76_a6be3::<
        Args0,
        NodeType,
        PropertyConstness,
        PropertyKey,
        OptionalRef<MapRef>,
        OptionalRef<MapRef>,
    >::cse_call_const_fcabb(&cse_fast_hash_combine_Lambda_76_a6be3::<
        Args0,
        NodeType,
        PropertyConstness,
        PropertyKey,
        OptionalRef<MapRef>,
        OptionalRef<MapRef>,
    > {
        hash: &raw mut hash,
        args: args_7,
        _of: std::marker::PhantomData,
    });
    hash
}

pub unsafe fn fast_hash_combine_usize_i32_ref_74<Args0: Copy>(seed: usize, args: *mut i32) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Lambda_76_99e77::<Args0, *mut i32>::cse_call_const_7ae83(
        &cse_fast_hash_combine_Lambda_76_99e77::<Args0, *mut i32> {
            hash: &raw mut hash,
            args,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn fast_hash_combine_u32_ref_e079(
    seed: usize,
    args: *mut u32,
    args_3: *mut NodeType,
    args_4: *mut PropertyConstness,
    args_5: *mut PropertyKey,
    args_6: *mut IsArrayLength,
    args_7: *mut OptionalRef<MapRef>,
) -> usize {
    let mut hash = seed;
    let t_1 =
        cse_fast_hash_combine_u32_ref_e079_Lambda_76_d583e { hash: &raw mut hash, args, _of: std::marker::PhantomData };
    cse_fast_hash_combine_u32_ref_e079_Lambda_76_d583e::cse_call_const_74350(&raw const t_1);
    let t_2 = cse_fast_hash_combine_u32_ref_e079_Lambda_76_d583e {
        hash: &raw mut hash,
        args: args_3,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_u32_ref_e079_Lambda_76_d583e::cse_call_const_2e289(&raw const t_2);
    let t_3 = cse_fast_hash_combine_u32_ref_e079_Lambda_76_77151 {
        hash: &raw mut hash,
        args: args_4,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_u32_ref_e079_Lambda_76_77151::cse_call_const_7639d(&raw const t_3);
    let t_4 = cse_fast_hash_combine_u32_ref_e079_Lambda_76_12710 {
        hash: &raw mut hash,
        args: args_5,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_u32_ref_e079_Lambda_76_12710::cse_call_const_11ceb(&raw const t_4);
    let t_5 = cse_fast_hash_combine_u32_ref_e079_Lambda_76_77151 {
        hash: &raw mut hash,
        args: args_6,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_u32_ref_e079_Lambda_76_77151::cse_call_const_7639d(&raw const t_5);
    cse_fast_hash_combine_u32_ref_e079_Lambda_76_c7d58::cse_call_const_fcabb(
        &cse_fast_hash_combine_u32_ref_e079_Lambda_76_c7d58 {
            hash: &raw mut hash,
            args: args_7,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_usize_T_74_b3fcd<Args0: Copy>(seed: usize, args: *mut u32) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Lambda_76_99e77::<Args0, *mut u32>::cse_call_const_ee1d1(
        &cse_fast_hash_combine_Lambda_76_99e77::<Args0, *mut u32> {
            hash: &raw mut hash,
            args,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_usize_Float64_ref_DeoptimizeReason_ref_74_90975(
    seed: usize,
    args: *mut Float64,
    args_3: *mut DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    let t_1 = cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_35c11 {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_35c11::cse_call_const_5ed01(&raw const t_1);
    cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_fb24e::cse_call_const_55035(
        &cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_fb24e {
            hash: &raw mut hash,
            args: args_3,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_usize_T_74_74e5d<Args0: Copy>(seed: usize, args: *mut i32) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Lambda_76_99e77::<Args0, *mut i32>::cse_call_const_df699(
        &cse_fast_hash_combine_Lambda_76_99e77::<Args0, *mut i32> {
            hash: &raw mut hash,
            args,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn fast_hash_combine_ZoneCompactSet_MapRef(seed: usize, args: *mut ZoneCompactSet<MapRef>) -> usize {
    let mut hash = seed;
    fast_hash_combine_ZoneCompactSet_MapRef_Lambda::cse_call_const_c8c48(
        &fast_hash_combine_ZoneCompactSet_MapRef_Lambda { hash: &raw mut hash, args, _of: std::marker::PhantomData },
    );
    hash
}

pub unsafe fn fast_hash_combine_usize_T_T_74<T: Copy, Args0: Copy, Args1: Copy>(
    seed: usize,
    args: *mut T,
    args_3: *mut u8,
) -> usize {
    let mut hash = seed;
    let t_1 = cse_fast_hash_combine_Lambda_76_7857d::<Args0, Args1, *mut T> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_Lambda_76_7857d::<Args0, Args1, *mut T>::cse_call_const_612b1(&raw const t_1);
    cse_fast_hash_combine_Lambda_76_7857d::<Args0, Args1, *mut u8>::cse_call_const_55035(
        &cse_fast_hash_combine_Lambda_76_7857d::<Args0, Args1, *mut u8> {
            hash: &raw mut hash,
            args: args_3,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_NameRef_ref_usize_NameRef_ref_74_76393(seed: usize, args: *mut NameRef) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Lambda_76_99e77::<*mut NameRef, *mut NameRef>::cse_call_const_7b30c(
        &cse_fast_hash_combine_Lambda_76_99e77::<*mut NameRef, *mut NameRef> {
            hash: &raw mut hash,
            args,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn fast_hash_combine_NameRef_087a(
    seed: usize,
    args: *mut NameRef,
    args_3: *mut WeakHomomorphicFixedArrayRef,
    args_4: *mut i32,
    args_5: *mut CheckType,
) -> usize {
    let mut hash = seed;
    let t_1 = cse_fast_hash_combine_Lambda_76_a6903::<NameRef> { hash: &raw mut hash, args };
    cse_fast_hash_combine_Lambda_76_a6903::<NameRef>::cse_call_const_69819(&raw const t_1);
    let t_2 =
        cse_fast_hash_combine_Lambda_76_a6903::<WeakHomomorphicFixedArrayRef> { hash: &raw mut hash, args: args_3 };
    cse_fast_hash_combine_Lambda_76_a6903::<WeakHomomorphicFixedArrayRef>::cse_call_const_69819(&raw const t_2);
    let t_3 = cse_fast_hash_combine_Lambda_76_a6903::<i32> { hash: &raw mut hash, args: args_4 };
    cse_fast_hash_combine_Lambda_76_a6903::<i32>::cse_call_const_4bc41(&raw const t_3);
    cse_fast_hash_combine_Lambda_76_a6903::<i32>::cse_call_const_4d69f(&cse_fast_hash_combine_Lambda_76_a6903::<i32> {
        hash: &raw mut hash,
        args: args_5,
    });
    hash
}

pub unsafe fn fast_hash_combine_Register_ref<Args0: Copy, Args1: Copy>(
    seed: usize,
    args: *mut Register,
    args_3: *mut NodeType,
) -> usize {
    let mut hash = seed;
    let t_1 = cse_fast_hash_combine_Lambda_76_7857d::<Args0, Args1, *mut Register> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_Lambda_76_7857d::<Args0, Args1, *mut Register>::cse_call_const_9f15b(&raw const t_1);
    cse_fast_hash_combine_Lambda_76_7857d::<Args0, Args1, *mut NodeType>::cse_call_const_f4699(
        &cse_fast_hash_combine_Lambda_76_7857d::<Args0, Args1, *mut NodeType> {
            hash: &raw mut hash,
            args: args_3,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_usize_AssertCondition_ref_T_74_d86ed<Args0: Copy, Args1: Copy>(
    seed: usize,
    args: *mut AssertCondition,
    args_3: *mut u8,
) -> usize {
    let mut hash = seed;
    let t_1 = cse_fast_hash_combine_Lambda_76_7857d::<Args0, Args1, *mut AssertCondition> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_Lambda_76_7857d::<Args0, Args1, *mut AssertCondition>::cse_call_const_3c917(&raw const t_1);
    cse_fast_hash_combine_Lambda_76_7857d::<Args0, Args1, *mut u8>::cse_call_const_55035(
        &cse_fast_hash_combine_Lambda_76_7857d::<Args0, Args1, *mut u8> {
            hash: &raw mut hash,
            args: args_3,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn fast_hash_combine_CheckType_ec26(
    seed: usize,
    args: *mut CheckType,
    args_3: *mut InstanceType,
    args_4: *mut InstanceType,
) -> usize {
    let mut hash = seed;
    let t_1 = cse_fast_hash_combine_CheckType_ec26_Lambda_76_9e6ea {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_CheckType_ec26_Lambda_76_9e6ea::cse_call_const_2d32d(&raw const t_1);
    let t_2 = cse_fast_hash_combine_CheckType_ec26_Lambda_76_9158c {
        hash: &raw mut hash,
        args: args_3,
        _of: std::marker::PhantomData,
    };
    cse_fast_hash_combine_CheckType_ec26_Lambda_76_9158c::cse_call_const_9300b(&raw const t_2);
    cse_fast_hash_combine_CheckType_ec26_Lambda_76_9158c::cse_call_const_9300b(
        &cse_fast_hash_combine_CheckType_ec26_Lambda_76_9158c {
            hash: &raw mut hash,
            args: args_4,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Lambda_76_7857d<Args0, Args1, T> {
    pub hash: *mut usize,
    pub args: T,
    pub _of: std::marker::PhantomData<(Args0, Args1)>,
}

pub type cse_fast_hash_combine_391e_Lambda_76_6063d =
    cse_fast_hash_combine_Lambda_76_7857d<*const HeapObjectRef, *const DeoptimizeReason, *const HeapObjectRef>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Lambda_76_99e77<Args0, T> {
    pub hash: *mut usize,
    pub args: T,
    pub _of: std::marker::PhantomData<Args0>,
}

pub type cse_fast_hash_combine_6bb6_Lambda_76_23a67 = cse_fast_hash_combine_Lambda_76_7857d<
    *const InternalizedStringRef,
    *const DeoptimizeReason,
    *const InternalizedStringRef,
>;

pub type cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_f5e5e =
    cse_fast_hash_combine_Lambda_76_7857d<*const Float64, *const DeoptimizeReason, *const Float64>;

pub type fast_hash_combine_6c29_Lambda = cse_fast_hash_combine_Lambda_76_7857d<*const i32, *const u8, *const i32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Lambda_76_11055<Args0, Args1, T> {
    pub hash: *mut usize,
    pub args: T,
    pub _of: std::marker::PhantomData<(Args0, Args1)>,
}

pub type cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_17f1c =
    cse_fast_hash_combine_Lambda_76_11055<*const CheckType, *const InstanceType, *const CheckType>;

pub type cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_8d7b1 =
    cse_fast_hash_combine_Lambda_76_7857d<*const Float64, *const DeoptimizeReason, *const DeoptimizeReason>;

pub type cse_fast_hash_combine_6bb6_Lambda_76_abeaa = cse_fast_hash_combine_Lambda_76_7857d<
    *const InternalizedStringRef,
    *const DeoptimizeReason,
    *const DeoptimizeReason,
>;

pub type cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_d666d =
    cse_fast_hash_combine_Lambda_76_7857d<*const i32, *const u8, *const u8>;

pub type cse_fast_hash_combine_391e_Lambda_76_773ca =
    cse_fast_hash_combine_Lambda_76_7857d<*const HeapObjectRef, *const DeoptimizeReason, *const DeoptimizeReason>;

pub type cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_1d4d2 =
    cse_fast_hash_combine_Lambda_76_11055<*const i32, *const u16, *const u16>;

pub type fast_hash_combine_ZoneCompactSet_MapRef_ref_Lambda =
    cse_fast_hash_combine_Lambda_76_99e77<*const ZoneCompactSet<MapRef>, *const ZoneCompactSet<MapRef>>;

pub type cse_fast_hash_combine_d764_Lambda_76_d7975 =
    cse_fast_hash_combine_Lambda_76_7857d<*mut HeapObjectRef, *mut DeoptimizeReason, *mut HeapObjectRef>;

pub type cse_fast_hash_combine_HeapObjectRef_DeoptimizeReason_Lambda_76_e4649 =
    cse_fast_hash_combine_Lambda_76_7857d<HeapObjectRef, DeoptimizeReason, *mut HeapObjectRef>;

pub type cse_fast_hash_combine_a7df_Lambda_76_44f5c = cse_fast_hash_combine_Lambda_76_7857d<
    *mut InternalizedStringRef,
    *mut DeoptimizeReason,
    *mut InternalizedStringRef,
>;

pub type cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_35c11 =
    cse_fast_hash_combine_Lambda_76_7857d<*mut Float64, *mut DeoptimizeReason, *mut Float64>;

pub type fast_hash_combine_62d3_Lambda = cse_fast_hash_combine_Lambda_76_7857d<*mut i32, *mut u8, *mut i32>;

pub type fast_hash_combine_AssertCondition_AbortReason_Lambda =
    cse_fast_hash_combine_Lambda_76_7857d<i32, u8, *mut i32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Lambda_76_a6903<T> {
    pub hash: *mut usize,
    pub args: *mut T,
}

pub type cse_fast_hash_combine_CheckType_ec26_Lambda_76_9e6ea =
    cse_fast_hash_combine_Lambda_76_11055<CheckType, *mut InstanceType, *mut CheckType>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Lambda_76_a6be3<Args0, Args1, Args2, Args3, Args5, T> {
    pub hash: *mut usize,
    pub args: *mut T,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2, Args3, Args5)>,
}

pub type cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_63ced =
    cse_fast_hash_combine_Lambda_76_a6be3<i32, u32, i32, PropertyKey, OptionalRef<MapRef>, i32>;

pub type cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_7e79d =
    cse_fast_hash_combine_Lambda_76_a6be3<*mut i32, u32, i32, PropertyKey, OptionalRef<MapRef>, i32>;

pub type cse_fast_hash_combine_u32_ref_e079_Lambda_76_77151 = cse_fast_hash_combine_Lambda_76_a6be3<
    *mut u32,
    *mut u32,
    *mut i32,
    *mut PropertyKey,
    *mut OptionalRef<MapRef>,
    i32,
>;

pub type cse_fast_hash_combine_HeapObjectRef_DeoptimizeReason_Lambda_76_cd987 =
    cse_fast_hash_combine_Lambda_76_7857d<HeapObjectRef, DeoptimizeReason, *mut DeoptimizeReason>;

pub type cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_bec63 =
    cse_fast_hash_combine_Lambda_76_7857d<*mut i32, *mut u8, *mut u8>;

pub type fast_hash_combine_AssertCondition_DeoptimizeReason_Lambda =
    cse_fast_hash_combine_Lambda_76_7857d<i32, u8, *mut u8>;

pub type cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_fb24e =
    cse_fast_hash_combine_Lambda_76_7857d<*mut Float64, *mut DeoptimizeReason, *mut DeoptimizeReason>;

pub type cse_fast_hash_combine_a7df_Lambda_76_0a713 =
    cse_fast_hash_combine_Lambda_76_7857d<*mut InternalizedStringRef, *mut DeoptimizeReason, *mut DeoptimizeReason>;

pub type cse_fast_hash_combine_d764_Lambda_76_62916 =
    cse_fast_hash_combine_Lambda_76_7857d<*mut HeapObjectRef, *mut DeoptimizeReason, *mut DeoptimizeReason>;

pub type cse_fast_hash_combine_e996_Lambda_76_cb73c =
    cse_fast_hash_combine_Lambda_76_7857d<*mut JSTypedArrayRef, *mut ElementsKind, *mut JSTypedArrayRef>;

pub type cse_fast_hash_combine_e996_Lambda_76_5e56f =
    cse_fast_hash_combine_Lambda_76_7857d<*mut JSTypedArrayRef, *mut ElementsKind, *mut ElementsKind>;

pub type cse_fast_hash_combine_CheckType_ec26_Lambda_76_9158c =
    cse_fast_hash_combine_Lambda_76_11055<i32, *mut u16, *mut u16>;

pub type cse_fast_hash_combine_Register_ref_NodeType_ref_Lambda_76_77054 =
    cse_fast_hash_combine_Lambda_76_7857d<*mut Register, *mut NodeType, *mut NodeType>;

pub type cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_42ad5 =
    cse_fast_hash_combine_Lambda_76_a6be3<i32, NodeType, PropertyConstness, PropertyKey, OptionalRef<MapRef>, NodeType>;

pub type cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_7a38a = cse_fast_hash_combine_Lambda_76_a6be3<
    *mut i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    OptionalRef<MapRef>,
    NodeType,
>;

pub type cse_fast_hash_combine_Register_NodeType_Lambda_76_c8acf =
    cse_fast_hash_combine_Lambda_76_7857d<Register, NodeType, *mut NodeType>;

pub type cse_fast_hash_combine_u32_ref_e079_Lambda_76_d583e = cse_fast_hash_combine_Lambda_76_a6be3<
    *mut u32,
    *mut u32,
    *mut i32,
    *mut PropertyKey,
    *mut OptionalRef<MapRef>,
    u32,
>;

pub type fast_hash_combine_ZoneCompactSet_MapRef_Lambda =
    cse_fast_hash_combine_Lambda_76_99e77<ZoneCompactSet<MapRef>, *mut ZoneCompactSet<MapRef>>;

pub type cse_fast_hash_combine_u32_ref_e079_Lambda_76_c7d58 = cse_fast_hash_combine_Lambda_76_a6be3<
    *mut u32,
    *mut NodeType,
    *mut PropertyConstness,
    *mut PropertyKey,
    *mut OptionalRef<MapRef>,
    OptionalRef<MapRef>,
>;

pub type cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_392d3 = cse_fast_hash_combine_Lambda_76_a6be3<
    i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    OptionalRef<MapRef>,
    OptionalRef<MapRef>,
>;

pub type cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_a67d0 = cse_fast_hash_combine_Lambda_76_a6be3<
    *mut i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    OptionalRef<MapRef>,
    OptionalRef<MapRef>,
>;

pub type cse_fast_hash_combine_Register_ref_NodeType_ref_Lambda_76_20636 =
    cse_fast_hash_combine_Lambda_76_7857d<*mut Register, *mut NodeType, *mut Register>;

pub type cse_fast_hash_combine_Register_NodeType_Lambda_76_d37f9 =
    cse_fast_hash_combine_Lambda_76_7857d<Register, NodeType, *mut Register>;

pub type cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_a3349 = cse_fast_hash_combine_Lambda_76_a6be3<
    *mut i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    OptionalRef<MapRef>,
    PropertyKey,
>;

pub type cse_fast_hash_combine_u32_ref_e079_Lambda_76_12710 = cse_fast_hash_combine_Lambda_76_a6be3<
    *mut u32,
    *mut NodeType,
    *mut PropertyConstness,
    *mut PropertyKey,
    *mut OptionalRef<MapRef>,
    PropertyKey,
>;

pub type cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_03720 = cse_fast_hash_combine_Lambda_76_a6be3<
    i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    OptionalRef<MapRef>,
    PropertyKey,
>;

pub type cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_Lambda_76_c5adb =
    cse_fast_hash_combine_Lambda_76_7857d<*mut i32, MaybeAssignedFlag, *mut MaybeAssignedFlag>;

pub type cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_Lambda_76_e872d =
    cse_fast_hash_combine_Lambda_76_7857d<*mut i32, MaybeAssignedFlag, *mut i32>;

impl<Args0: Copy> cse_fast_hash_combine_Lambda_76_99e77<Args0, *mut u8> {
    #[inline]
    pub unsafe fn cse_call_const_bf165(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_575cb(*(*this).args));
    }
}

impl cse_fast_hash_combine_Lambda_76_99e77<bool, *mut bool> {
    #[inline]
    pub unsafe fn cse_call_const_186c0(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_bool(*(*this).args));
    }
}

impl cse_fast_hash_combine_Lambda_76_99e77<*const u8, *const u8> {
    #[inline]
    pub unsafe fn cse_call_const_a86ef(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_575cb(*(*this).args));
    }
}

impl cse_fast_hash_combine_Lambda_76_99e77<*const bool, *const bool> {
    #[inline]
    pub unsafe fn cse_call_const_92802(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_bool(*(*this).args));
    }
}

impl fast_hash_combine_6c29_Lambda {
    #[inline]
    pub unsafe fn cse_call_const_c7c09(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl<T: Copy> cse_fast_hash_combine_Lambda_76_7857d<*const T, *const u8, *const u8> {
    #[inline]
    pub unsafe fn cse_call_const_8f143(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_575cb(*(*this).args));
    }
}

impl cse_fast_hash_combine_Lambda_76_99e77<*const u32, *const u32> {
    #[inline]
    pub unsafe fn cse_call_const_dc885(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_57f27(*(*this).args));
    }
}

impl cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_f5e5e {
    #[inline]
    pub unsafe fn cse_call_const_5d248(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Float64(*(*this).args));
    }
}

impl cse_fast_hash_combine_Lambda_76_99e77<*const i32, *const i32> {
    #[inline]
    pub unsafe fn cse_call_const_4a5bf(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_9536f(*(*this).args));
    }
}

impl fast_hash_combine_ZoneCompactSet_MapRef_ref_Lambda {
    #[inline]
    pub unsafe fn cse_call_const_c18ca(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_MapRef((*this).args));
    }
}

impl<T: Copy> cse_fast_hash_combine_Lambda_76_7857d<*const T, *const DeoptimizeReason, *const T> {
    #[inline]
    pub unsafe fn cse_call_const_da453(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_62b81::<T>((*this).args));
    }
}

impl cse_fast_hash_combine_Lambda_76_99e77<*const NameRef, *const NameRef> {
    #[inline]
    pub unsafe fn cse_call_const_85b4d(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_62b81::<NameRef>((*this).args));
    }
}

impl fast_hash_combine_6c29_Lambda {
    #[inline]
    pub unsafe fn cse_call_const_7f861(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_9536f(*(*this).args));
    }
}

impl cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_1d4d2 {
    #[inline]
    pub unsafe fn cse_call_const_9a8ab(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_InstanceType(*(*this).args));
    }
}

impl cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_17f1c {
    #[inline]
    pub unsafe fn cse_call_const_44936(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_9536f(*(*this).args));
    }
}

impl<Args0: Copy> cse_fast_hash_combine_Lambda_76_99e77<Args0, *mut i32> {
    #[inline]
    pub unsafe fn cse_call_const_7ae83(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }

    #[inline]
    pub unsafe fn cse_call_const_df699(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_9536f(*(*this).args));
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Args5: Copy>
    cse_fast_hash_combine_Lambda_76_a6be3<Args0, Args1, Args2, Args3, Args5, i32>
{
    #[inline]
    pub unsafe fn cse_call_const_7639d(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_9536f(*(*this).args));
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Args5: Copy>
    cse_fast_hash_combine_Lambda_76_a6be3<Args0, Args1, Args2, Args3, Args5, NodeType>
{
    #[inline]
    pub unsafe fn cse_call_const_2e289(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_57f27(*(*this).args));
    }
}

impl<Args0: Copy>
    cse_fast_hash_combine_Lambda_76_a6be3<Args0, NodeType, PropertyConstness, PropertyKey, OptionalRef<MapRef>, i32>
{
    #[inline]
    pub unsafe fn cse_call_const_417f9(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Args5: Copy>
    cse_fast_hash_combine_Lambda_76_a6be3<Args0, Args1, Args2, Args3, Args5, OptionalRef<MapRef>>
{
    #[inline]
    pub unsafe fn cse_call_const_fcabb(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_OptionalMapRef(*(*this).args));
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Args5: Copy>
    cse_fast_hash_combine_Lambda_76_a6be3<Args0, Args1, Args2, Args3, Args5, PropertyKey>
{
    #[inline]
    pub unsafe fn cse_call_const_11ceb(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_PropertyKey_ref(*(*this).args));
    }
}

impl<Args0: Copy, Args1: Copy> cse_fast_hash_combine_Lambda_76_7857d<Args0, Args1, *mut u8> {
    #[inline]
    pub unsafe fn cse_call_const_55035(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_575cb(*(*this).args));
    }
}

impl<Args1: Copy> cse_fast_hash_combine_Lambda_76_7857d<*mut i32, Args1, *mut i32> {
    #[inline]
    pub unsafe fn cse_call_const_ed445(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl cse_fast_hash_combine_u32_ref_e079_Lambda_76_d583e {
    #[inline]
    pub unsafe fn cse_call_const_74350(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_u32(*(*this).args));
    }
}

impl<Args0: Copy> cse_fast_hash_combine_Lambda_76_99e77<Args0, *mut u32> {
    #[inline]
    pub unsafe fn cse_call_const_ee1d1(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_57f27(*(*this).args));
    }
}

impl cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_35c11 {
    #[inline]
    pub unsafe fn cse_call_const_5ed01(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Float64(*(*this).args));
    }
}

impl fast_hash_combine_ZoneCompactSet_MapRef_Lambda {
    #[inline]
    pub unsafe fn cse_call_const_c8c48(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_MapRef((*this).args));
    }
}

impl<Args0: Copy, Args1: Copy, T: Copy> cse_fast_hash_combine_Lambda_76_7857d<Args0, Args1, *mut T> {
    #[inline]
    pub unsafe fn cse_call_const_612b1(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_62b81::<T>((*this).args));
    }
}

impl<T: Copy> cse_fast_hash_combine_Lambda_76_a6903<T> {
    #[inline]
    pub unsafe fn cse_call_const_69819(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_62b81::<T>((*this).args));
    }
}

impl cse_fast_hash_combine_Lambda_76_a6903<i32> {
    #[inline]
    pub unsafe fn cse_call_const_4d69f(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_9536f(*(*this).args));
    }

    #[inline]
    pub unsafe fn cse_call_const_4bc41(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl cse_fast_hash_combine_Lambda_76_99e77<*mut NameRef, *mut NameRef> {
    #[inline]
    pub unsafe fn cse_call_const_7b30c(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_62b81::<NameRef>((*this).args));
    }
}

impl<Args0: Copy, Args1: Copy> cse_fast_hash_combine_Lambda_76_7857d<Args0, Args1, *mut Register> {
    #[inline]
    pub unsafe fn cse_call_const_9f15b(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Register_ref(*(*this).args));
    }
}

impl<Args0: Copy, Args1: Copy> cse_fast_hash_combine_Lambda_76_7857d<Args0, Args1, *mut NodeType> {
    #[inline]
    pub unsafe fn cse_call_const_f4699(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_57f27(*(*this).args));
    }
}

impl<Args0: Copy, Args1: Copy> cse_fast_hash_combine_Lambda_76_7857d<Args0, Args1, *mut AssertCondition> {
    #[inline]
    pub unsafe fn cse_call_const_3c917(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_9536f(*(*this).args));
    }
}

impl cse_fast_hash_combine_CheckType_ec26_Lambda_76_9158c {
    #[inline]
    pub unsafe fn cse_call_const_9300b(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_InstanceType(*(*this).args));
    }
}

impl cse_fast_hash_combine_CheckType_ec26_Lambda_76_9e6ea {
    #[inline]
    pub unsafe fn cse_call_const_2d32d(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, cse_gvn_hash_value_T_27_9536f(*(*this).args));
    }
}

pub unsafe fn fast_hash_combine_0(seed: usize, inputs: *mut __Cr_array_92459<*mut ValueNode>) -> usize {
    let mut hash = seed;
    for inp in rt::each(
        __Cr_array_92459::<*mut ValueNode>::begin(inputs).__i_,
        __Cr_array_92459::<*mut ValueNode>::end(inputs).__i_,
    ) {
        hash = fast_hash_combine_usize(hash, base_hash_value_T_275_5b02b::<ValueNode>(*inp));
    }
    hash
}

pub unsafe fn fast_hash_combine_usize_T_82<const kInputCount: usize>(
    seed: usize,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, kInputCount>,
) -> usize {
    let mut hash = seed;
    for inp in rt::each(
        __Cr_array_b7f31::<*mut ValueNode, kInputCount>::begin(inputs).__i_,
        __Cr_array_b7f31::<*mut ValueNode, kInputCount>::end(inputs).__i_,
    ) {
        hash = fast_hash_combine_usize(hash, base_hash_value_T_275_5b02b::<ValueNode>(*inp));
    }
    hash
}

/// Canonicalizes the input order of a commutative node so that `a op b` and
/// `b op a` hash and compare equal. A no-op for non-commutative nodes.
pub unsafe fn CanonicalizeCommutative(inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>) {
    if (IsConstantNode(NodeBase::opcode(
        &raw const (**__Cr_array_b7f31::<*mut ValueNode, 2>::op_index(inputs, 0)).base.base,
    )) || *__Cr_array_b7f31::<*mut ValueNode, 2>::op_index(inputs, 0)
        > *__Cr_array_b7f31::<*mut ValueNode, 2>::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(
            &raw const (**__Cr_array_b7f31::<*mut ValueNode, 2>::op_index(inputs, 1)).base.base,
        ))
    {
        __Cr_swap_T_T_41_4e003::<*mut ValueNode>(
            __Cr_array_b7f31::<*mut ValueNode, 2>::op_index(inputs, 0),
            __Cr_array_b7f31::<*mut ValueNode, 2>::op_index(inputs, 1),
        );
    }
}

/// Hashes an already-constructed node the same way
/// MaglevReducer::AddNewNodeOrGetEquivalent hashes the same node at emission
/// time. `inputs` must already be canonicalized (see CanonicalizeCommutative).
pub unsafe fn HashNode<NodeT: Copy, const N: usize, const M: u16>(
    node: *const NodeT,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, N>,
) -> u32 {
    fast_hash_combine_usize_T_82::<N>(
        __Cr_apply_Lambda_ref_tuple_ref_1370_29647::<NodeT, M>(
            &mut HashNode_Lambda::<NodeT> { _empty: 0, _of: std::marker::PhantomData },
            NodeBase::options(node as *const NodeBase),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_AssertInt32(node: *const AssertInt32, inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>) -> u32 {
    fast_hash_combine_usize_T_82::<2>(
        apply_Lambda_67ac(
            &mut HashNode_Lambda::<AssertInt32> { _empty: 0, _of: std::marker::PhantomData },
            &mut AssertInt32::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_AssertPeeled(node: *const AssertPeeled, inputs: *mut __Cr_array_92459<*mut ValueNode>) -> u32 {
    fast_hash_combine_0(
        apply_Lambda_ref_tuple_bool_ref_1370::<AssertPeeled, { NodeBase::opcode_of_AssertPeeled }>(
            &mut HashNode_Lambda::<AssertPeeled> { _empty: 0, _of: std::marker::PhantomData },
            &mut AssertPeeled::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_BigIntBinaryOperation(
    node: *const BigIntBinaryOperation,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
) -> u32 {
    fast_hash_combine_usize_T_82::<2>(
        __Cr_apply_Lambda_ref_T_1370_fd94d::<BigIntBinaryOperation, { NodeBase::opcode_of_BigIntBinaryOperation }>(
            &mut HashNode_Lambda::<BigIntBinaryOperation> { _empty: 0, _of: std::marker::PhantomData },
            &mut BigIntBinaryOperation::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_BigIntCompare(
    node: *const BigIntCompare,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
) -> u32 {
    fast_hash_combine_usize_T_82::<2>(
        __Cr_apply_Lambda_ref_T_1370_fd94d::<BigIntCompare, { NodeBase::opcode_of_BigIntCompare }>(
            &mut HashNode_Lambda::<BigIntCompare> { _empty: 0, _of: std::marker::PhantomData },
            &mut BigIntCompare::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckDetectableCallable(
    node: *const CheckDetectableCallable,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<CheckDetectableCallable, { NodeBase::opcode_of_CheckDetectableCallable }>(
            &mut HashNode_Lambda::<CheckDetectableCallable> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckDetectableCallable::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckDynamicValue(
    node: *const CheckDynamicValue,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
) -> u32 {
    fast_hash_combine_usize_T_82::<2>(
        __Cr_apply_Lambda_ref_T_1370_fd94d::<CheckDynamicValue, { NodeBase::opcode_of_CheckDynamicValue }>(
            &mut HashNode_Lambda::<CheckDynamicValue> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckDynamicValue::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckFloat64SameValue(
    node: *const CheckFloat64SameValue,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        apply_Lambda_a81a(
            &mut HashNode_Lambda::<CheckFloat64SameValue> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckFloat64SameValue::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckInstanceType(
    node: *const CheckInstanceType,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        apply_Lambda_9133(
            &mut HashNode_Lambda::<CheckInstanceType> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckInstanceType::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckInt32Condition(
    node: *const CheckInt32Condition,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
) -> u32 {
    fast_hash_combine_usize_T_82::<2>(
        apply_Lambda_a79d(
            &mut HashNode_Lambda::<CheckInt32Condition> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckInt32Condition::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckJSDataViewBounds(
    node: *const CheckJSDataViewBounds,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
) -> u32 {
    fast_hash_combine_usize_T_82::<2>(
        __Cr_apply_Lambda_ref_T_1370_bc041::<CheckJSDataViewBounds, { NodeBase::opcode_of_CheckJSDataViewBounds }>(
            &mut HashNode_Lambda::<CheckJSDataViewBounds> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckJSDataViewBounds::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckJSReceiverOrNullOrUndefined(
    node: *const CheckJSReceiverOrNullOrUndefined,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<
            CheckJSReceiverOrNullOrUndefined,
            { NodeBase::opcode_of_CheckJSReceiverOrNullOrUndefined },
        >(
            &mut HashNode_Lambda::<CheckJSReceiverOrNullOrUndefined> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckJSReceiverOrNullOrUndefined::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckNumber(node: *const CheckNumber, inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<CheckNumber, { NodeBase::opcode_of_CheckNumber }>(
            &mut HashNode_Lambda::<CheckNumber> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckNumber::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckString(node: *const CheckString, inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<CheckString, { NodeBase::opcode_of_CheckString }>(
            &mut HashNode_Lambda::<CheckString> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckString::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckStringOrOddball(
    node: *const CheckStringOrOddball,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<CheckStringOrOddball, { NodeBase::opcode_of_CheckStringOrOddball }>(
            &mut HashNode_Lambda::<CheckStringOrOddball> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckStringOrOddball::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckStringOrStringWrapper(
    node: *const CheckStringOrStringWrapper,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<
            CheckStringOrStringWrapper,
            { NodeBase::opcode_of_CheckStringOrStringWrapper },
        >(
            &mut HashNode_Lambda::<CheckStringOrStringWrapper> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckStringOrStringWrapper::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckSymbol(node: *const CheckSymbol, inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<CheckSymbol, { NodeBase::opcode_of_CheckSymbol }>(
            &mut HashNode_Lambda::<CheckSymbol> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckSymbol::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckValue(node: *const CheckValue, inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        apply_Lambda_5cd7(
            &mut HashNode_Lambda::<CheckValue> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckValue::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckValueEqualsInt32(
    node: *const CheckValueEqualsInt32,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        apply_Lambda_9b75(
            &mut HashNode_Lambda::<CheckValueEqualsInt32> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckValueEqualsInt32::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckValueEqualsString(
    node: *const CheckValueEqualsString,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        apply_Lambda_7d86(
            &mut HashNode_Lambda::<CheckValueEqualsString> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckValueEqualsString::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedInternalizedString(
    node: *const CheckedInternalizedString,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<
            CheckedInternalizedString,
            { NodeBase::opcode_of_CheckedInternalizedString },
        >(
            &mut HashNode_Lambda::<CheckedInternalizedString> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckedInternalizedString::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedNumberOrOddballToFloat64(
    node: *const CheckedNumberOrOddballToFloat64,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_bc041::<
            CheckedNumberOrOddballToFloat64,
            { NodeBase::opcode_of_CheckedNumberOrOddballToFloat64 },
        >(
            &mut HashNode_Lambda::<CheckedNumberOrOddballToFloat64> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckedNumberOrOddballToFloat64::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_a6e5(
    node: *const CheckedNumberOrOddballToHoleyFloat64,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_bc041::<CheckedNumberOrOddballToHoleyFloat64, { NodeBase::opcode_of_c34b }>(
            &mut HashNode_Lambda::<CheckedNumberOrOddballToHoleyFloat64> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckedNumberOrOddballToHoleyFloat64::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedObjectToIndex(
    node: *const CheckedObjectToIndex,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<CheckedObjectToIndex, { NodeBase::opcode_of_CheckedObjectToIndex }>(
            &mut HashNode_Lambda::<CheckedObjectToIndex> { _empty: 0, _of: std::marker::PhantomData },
            &mut CheckedObjectToIndex::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_array_ValueNode_ptr_0_ref<NodeT: Copy, const N: u16>(
    node: *const NodeT,
    inputs: *mut __Cr_array_92459<*mut ValueNode>,
) -> u32 {
    fast_hash_combine_0(
        __Cr_apply_Lambda_ref_tuple_ref_1370_29647::<NodeT, N>(
            &mut HashNode_Lambda::<NodeT> { _empty: 0, _of: std::marker::PhantomData },
            NodeBase::options(node as *const NodeBase),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Compare(
    node: *const Float64Compare,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
) -> u32 {
    fast_hash_combine_usize_T_82::<2>(
        __Cr_apply_Lambda_ref_T_1370_fd94d::<Float64Compare, { NodeBase::opcode_of_Float64Compare }>(
            &mut HashNode_Lambda::<Float64Compare> { _empty: 0, _of: std::marker::PhantomData },
            &mut Float64Compare::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Ieee754Binary(
    node: *const Float64Ieee754Binary,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
) -> u32 {
    fast_hash_combine_usize_T_82::<2>(
        __Cr_apply_Lambda_ref_T_1370_fd94d::<Float64Ieee754Binary, { NodeBase::opcode_of_Float64Ieee754Binary }>(
            &mut HashNode_Lambda::<Float64Ieee754Binary> { _empty: 0, _of: std::marker::PhantomData },
            &mut Float64Ieee754Binary::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Ieee754Unary(
    node: *const Float64Ieee754Unary,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_fd94d::<Float64Ieee754Unary, { NodeBase::opcode_of_Float64Ieee754Unary }>(
            &mut HashNode_Lambda::<Float64Ieee754Unary> { _empty: 0, _of: std::marker::PhantomData },
            &mut Float64Ieee754Unary::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Round(
    node: *const Float64Round,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<Float64Round, { NodeBase::opcode_of_Float64Round }>(
            &mut HashNode_Lambda::<Float64Round> { _empty: 0, _of: std::marker::PhantomData },
            &mut Float64Round::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64ToBoolean(
    node: *const Float64ToBoolean,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        apply_Lambda_ref_tuple_bool_ref_1370::<Float64ToBoolean, { NodeBase::opcode_of_Float64ToBoolean }>(
            &mut HashNode_Lambda::<Float64ToBoolean> { _empty: 0, _of: std::marker::PhantomData },
            &mut Float64ToBoolean::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64ToSilencedFloat64(
    node: *const Float64ToSilencedFloat64,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_tuple_ref_1370_29647::<
            Float64ToSilencedFloat64,
            { NodeBase::opcode_of_Float64ToSilencedFloat64 },
        >(
            &mut HashNode_Lambda::<Float64ToSilencedFloat64> { _empty: 0, _of: std::marker::PhantomData },
            Float64ToSilencedFloat64::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64ToTagged(
    node: *const Float64ToTagged,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<Float64ToTagged, { NodeBase::opcode_of_Float64ToTagged }>(
            &mut HashNode_Lambda::<Float64ToTagged> { _empty: 0, _of: std::marker::PhantomData },
            &mut Float64ToTagged::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_HoleyFloat64ToTagged(
    node: *const HoleyFloat64ToTagged,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<HoleyFloat64ToTagged, { NodeBase::opcode_of_HoleyFloat64ToTagged }>(
            &mut HashNode_Lambda::<HoleyFloat64ToTagged> { _empty: 0, _of: std::marker::PhantomData },
            &mut HoleyFloat64ToTagged::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32Compare(
    node: *const Int32Compare,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
) -> u32 {
    fast_hash_combine_usize_T_82::<2>(
        __Cr_apply_Lambda_ref_T_1370_fd94d::<Int32Compare, { NodeBase::opcode_of_Int32Compare }>(
            &mut HashNode_Lambda::<Int32Compare> { _empty: 0, _of: std::marker::PhantomData },
            &mut Int32Compare::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32ToBoolean(
    node: *const Int32ToBoolean,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        apply_Lambda_ref_tuple_bool_ref_1370::<Int32ToBoolean, { NodeBase::opcode_of_Int32ToBoolean }>(
            &mut HashNode_Lambda::<Int32ToBoolean> { _empty: 0, _of: std::marker::PhantomData },
            &mut Int32ToBoolean::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32ToNumber(
    node: *const Int32ToNumber,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<Int32ToNumber, { NodeBase::opcode_of_Int32ToNumber }>(
            &mut HashNode_Lambda::<Int32ToNumber> { _empty: 0, _of: std::marker::PhantomData },
            &mut Int32ToNumber::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_IntPtrToBoolean(
    node: *const IntPtrToBoolean,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        apply_Lambda_ref_tuple_bool_ref_1370::<IntPtrToBoolean, { NodeBase::opcode_of_IntPtrToBoolean }>(
            &mut HashNode_Lambda::<IntPtrToBoolean> { _empty: 0, _of: std::marker::PhantomData },
            &mut IntPtrToBoolean::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_StringEqual(node: *const StringEqual, inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>) -> u32 {
    fast_hash_combine_usize_T_82::<2>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<StringEqual, { NodeBase::opcode_of_StringEqual }>(
            &mut HashNode_Lambda::<StringEqual> { _empty: 0, _of: std::marker::PhantomData },
            &mut StringEqual::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_TestTypeOf(node: *const TestTypeOf, inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_fd94d::<TestTypeOf, { NodeBase::opcode_of_TestTypeOf }>(
            &mut HashNode_Lambda::<TestTypeOf> { _empty: 0, _of: std::marker::PhantomData },
            &mut TestTypeOf::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_TestUndetectable(
    node: *const TestUndetectable,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<TestUndetectable, { NodeBase::opcode_of_TestUndetectable }>(
            &mut HashNode_Lambda::<TestUndetectable> { _empty: 0, _of: std::marker::PhantomData },
            &mut TestUndetectable::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ThrowReferenceErrorIfTdzHole(
    node: *const ThrowReferenceErrorIfTdzHole,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_tuple_NameRef_Lambda_ref_tuple_NameRef_ref_1370_ea66c(
            &mut HashNode_Lambda::<ThrowReferenceErrorIfTdzHole> { _empty: 0, _of: std::marker::PhantomData },
            &mut ThrowReferenceErrorIfTdzHole::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ToBoolean(node: *const ToBoolean, inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<ToBoolean, { NodeBase::opcode_of_ToBoolean }>(
            &mut HashNode_Lambda::<ToBoolean> { _empty: 0, _of: std::marker::PhantomData },
            &mut ToBoolean::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ToBooleanLogicalNot(
    node: *const ToBooleanLogicalNot,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_27fe9::<ToBooleanLogicalNot, { NodeBase::opcode_of_ToBooleanLogicalNot }>(
            &mut HashNode_Lambda::<ToBooleanLogicalNot> { _empty: 0, _of: std::marker::PhantomData },
            &mut ToBooleanLogicalNot::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_21b5(
    node: *const TruncateCheckedNumberOrOddballToInt32,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_bc041::<TruncateCheckedNumberOrOddballToInt32, { NodeBase::opcode_of_45c8 }>(
            &mut HashNode_Lambda::<TruncateCheckedNumberOrOddballToInt32> { _empty: 0, _of: std::marker::PhantomData },
            &mut TruncateCheckedNumberOrOddballToInt32::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_cfbf(
    node: *const TruncateUnsafeNumberOrOddballToInt32,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_bc041::<TruncateUnsafeNumberOrOddballToInt32, { NodeBase::opcode_of_c1d8 }>(
            &mut HashNode_Lambda::<TruncateUnsafeNumberOrOddballToInt32> { _empty: 0, _of: std::marker::PhantomData },
            &mut TruncateUnsafeNumberOrOddballToInt32::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_UnsafeNumberOrOddballToFloat64(
    node: *const UnsafeNumberOrOddballToFloat64,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_bc041::<
            UnsafeNumberOrOddballToFloat64,
            { NodeBase::opcode_of_UnsafeNumberOrOddballToFloat64 },
        >(
            &mut HashNode_Lambda::<UnsafeNumberOrOddballToFloat64> { _empty: 0, _of: std::marker::PhantomData },
            &mut UnsafeNumberOrOddballToFloat64::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_c78b(
    node: *const UnsafeNumberOrOddballToHoleyFloat64,
    inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_usize_T_82::<1>(
        __Cr_apply_Lambda_ref_T_1370_bc041::<UnsafeNumberOrOddballToHoleyFloat64, { NodeBase::opcode_of_ba20 }>(
            &mut HashNode_Lambda::<UnsafeNumberOrOddballToHoleyFloat64> { _empty: 0, _of: std::marker::PhantomData },
            &mut UnsafeNumberOrOddballToHoleyFloat64::options(node),
        ),
        inputs,
    ) as u32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Lambda<NodeT> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<NodeT>,
}

impl<NodeT: Copy> HashNode_Lambda<NodeT> {
    #[inline]
    pub unsafe fn call<const N: u16>(this: *const Self) -> usize { fast_hash_combine(base_hash_value_T_296_dce81(N)) }

    #[inline]
    pub unsafe fn call_AssertCondition_ref<const N: u16>(
        this: *const Self,
        opts: *const AssertCondition,
        opts_2: *const u8,
    ) -> usize {
        cse_fast_hash_combine_usize_AssertCondition_ref_T_74_59a1b(base_hash_value_T_296_dce81(N), opts, opts_2)
    }

    #[inline]
    pub unsafe fn call_bool_ref<const N: u16>(this: *const Self, opts: *const bool) -> usize {
        fast_hash_combine_bool_ref(base_hash_value_T_296_dce81(N), opts)
    }

    #[inline]
    pub unsafe fn cse_call_T_const_113_2a163<const N: u16>(this: *const Self, opts: *const u8) -> usize {
        cse_fast_hash_combine_usize_T_74_2ee69(base_hash_value_T_296_dce81(N), opts)
    }

    #[inline]
    pub unsafe fn cse_call_T_const_113_40f7d<const N: u16>(this: *const Self, opts: *const i32) -> usize {
        cse_fast_hash_combine_usize_T_74_d168d(base_hash_value_T_296_dce81(N), opts)
    }

    #[inline]
    pub unsafe fn cse_call_T_const_113_9dc53<const N: u16>(this: *const Self, opts: *const u32) -> usize {
        cse_fast_hash_combine_usize_T_74_b0955(base_hash_value_T_296_dce81(N), opts)
    }

    #[inline]
    pub unsafe fn call_T_DeoptimizeReason_ref_const_113<opts_auto0: Copy, const N: u16>(
        this: *const Self,
        opts: *const opts_auto0,
        opts_2: *const DeoptimizeReason,
    ) -> usize {
        fast_hash_combine_usize_T_DeoptimizeReason_ref_74::<opts_auto0>(base_hash_value_T_296_dce81(N), opts, opts_2)
    }
}

impl HashNode_Lambda<CheckFloat64SameValue> {
    #[inline]
    pub unsafe fn call_Float64_DeoptimizeReason(
        this: *const Self,
        opts: *const Float64,
        opts_2: *const DeoptimizeReason,
    ) -> usize {
        cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_usize_Float64_ref_DeoptimizeReason_ref_74_c0eaa(
            base_hash_value_T_296_dce81(NodeBase::opcode_of_CheckFloat64SameValue),
            opts,
            opts_2,
        )
    }
}

impl HashNode_Lambda<CheckInstanceType> {
    #[inline]
    pub unsafe fn call_CheckType_82d2(
        this: *const Self,
        opts: *const CheckType,
        opts_2: *const InstanceType,
        opts_3: *const InstanceType,
    ) -> usize {
        fast_hash_combine_CheckType_ref_5085(
            base_hash_value_T_296_dce81(NodeBase::opcode_of_CheckInstanceType),
            opts,
            opts_2,
            opts_3,
        )
    }
}

impl HashNode_Lambda<CheckValueEqualsInt32> {
    #[inline]
    pub unsafe fn call_i32_DeoptimizeReason(
        this: *const Self,
        opts: *const i32,
        opts_2: *const DeoptimizeReason,
    ) -> usize {
        fast_hash_combine_i32_ref_DeoptimizeReason_ref(
            base_hash_value_T_296_dce81(NodeBase::opcode_of_CheckValueEqualsInt32),
            opts,
            opts_2,
        )
    }
}

impl HashNode_Lambda<ThrowReferenceErrorIfTdzHole> {
    #[inline]
    pub unsafe fn call_NameRef(this: *const Self, opts: *const NameRef) -> usize {
        cse_fast_hash_combine_NameRef_ref_usize_NameRef_ref_74_1b58f(
            base_hash_value_T_296_dce81(NodeBase::opcode_of_ThrowReferenceErrorIfTdzHole),
            opts,
        )
    }
}
