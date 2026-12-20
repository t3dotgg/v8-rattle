// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/value-type.cc, src/wasm/value-type.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__algorithm::count::count_const_ValueType_ptr_ValueType;
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::ios::{dec, hex};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_3740};
use crate::opaque::SharedFlagTag;
use crate::src::base::bit_field::{
    BitField_FastIterableState_0_2, BitField_SharedFlag_5_1, BitField_bool_0_1, BitField_bool_1_1, BitField_bool_2_1,
    BitField_bool_3_1, BitField_bool_4_1, BitField_u32_30_2, BitField_u32_9_21, RefTypeKindField, base_kMask_9baf1,
    base_kShift_148a0, base_kShift_185f4, base_kShift_1b599, base_kShift_2d3a5, base_kShift_aba77, base_kShift_ef6c2,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation, machine_semantic};
use crate::src::codegen::signature::{Signature, SignatureBuilder, SignatureBuilder_FunctionSig_ValueType};
use crate::src::common::globals::{kSystemPointerSize, kTaggedSize, kTaggedSizeLog2, kUInt32Size};
use crate::src::wasm::signature_hashing::SignatureHasher;
use crate::src::wasm::wasm_constants::{
    ValueTypeCode, kAnyRefCode, kArrayRefCode, kContRefCode, kEqRefCode, kExnRefCode, kExternRefCode, kF16Code,
    kF32Code, kF64Code, kFirstHeapTypeCode, kFuncRefCode, kI16Code, kI31RefCode, kI32Code, kI64Code, kI8Code,
    kLastHeapTypeCode, kNoContCode, kNoExnCode, kNoExternCode, kNoFuncCode, kNoWaitqueueCode, kNoneCode, kRefCode,
    kRefNullCode, kS128Code, kStringRefCode, kStringViewIterCode, kStringViewWtf16Code, kStringViewWtf8Code,
    kStructRefCode, kVoidCode, kWaitqueueRefCode,
};
use crate::src::wasm::wasm_features::WasmEnabledFeatures;
use crate::src::zone::zone::Zone;
use crate::third_party::libc__::src::src::string::to_string_u32;

const _: () = assert!(generic_kind::kAny == (generic_kind::kAny & kGenericKindMask));

const _: () = assert!(generic_kind::kArray == (generic_kind::kArray & kGenericKindMask));

const _: () = assert!(generic_kind::kBottom == (generic_kind::kBottom & kGenericKindMask));

const _: () = assert!(generic_kind::kCont == (generic_kind::kCont & kGenericKindMask));

const _: () = assert!(generic_kind::kEq == (generic_kind::kEq & kGenericKindMask));

const _: () = assert!(generic_kind::kExn == (generic_kind::kExn & kGenericKindMask));

const _: () = assert!(generic_kind::kExtern == (generic_kind::kExtern & kGenericKindMask));

const _: () = assert!(generic_kind::kExternString == (generic_kind::kExternString & kGenericKindMask));

const _: () = assert!(generic_kind::kFunc == (generic_kind::kFunc & kGenericKindMask));

const _: () = assert!(generic_kind::kNoCont == (generic_kind::kNoCont & kGenericKindMask));

const _: () = assert!(generic_kind::kNoExn == (generic_kind::kNoExn & kGenericKindMask));

const _: () = assert!(generic_kind::kNoExtern == (generic_kind::kNoExtern & kGenericKindMask));

const _: () = assert!(generic_kind::kNoFunc == (generic_kind::kNoFunc & kGenericKindMask));

const _: () = assert!(generic_kind::kNoWaitqueue == (generic_kind::kNoWaitqueue & kGenericKindMask));

const _: () = assert!(generic_kind::kNone == (generic_kind::kNone & kGenericKindMask));

const _: () = assert!(generic_kind::kString == (generic_kind::kString & kGenericKindMask));

const _: () = assert!(generic_kind::kStringViewIter == (generic_kind::kStringViewIter & kGenericKindMask));

const _: () = assert!(generic_kind::kStringViewWtf16 == (generic_kind::kStringViewWtf16 & kGenericKindMask));

const _: () = assert!(generic_kind::kStringViewWtf8 == (generic_kind::kStringViewWtf8 & kGenericKindMask));

const _: () = assert!(generic_kind::kStruct == (generic_kind::kStruct & kGenericKindMask));

const _: () = assert!(generic_kind::kTop == (generic_kind::kTop & kGenericKindMask));

const _: () = assert!(generic_kind::kVoid == (generic_kind::kVoid & kGenericKindMask));

const _: () = assert!(generic_kind::kWaitqueue == (generic_kind::kWaitqueue & kGenericKindMask));

const _: () =
    assert!(generic_kind::kI31 == (generic_kind::kI31 & (kGenericKindMask | BitField_bool_4_1::base_kMask_3af7d)));

const _: () = assert!(numeric_kind::kF16 == (numeric_kind::kF16 & kNumericKindMask));

const _: () = assert!(numeric_kind::kF32 == (numeric_kind::kF32 & kNumericKindMask));

const _: () = assert!(numeric_kind::kF64 == (numeric_kind::kF64 & kNumericKindMask));

const _: () = assert!(numeric_kind::kI16 == (numeric_kind::kI16 & kNumericKindMask));

const _: () = assert!(numeric_kind::kI32 == (numeric_kind::kI32 & kNumericKindMask));

const _: () = assert!(numeric_kind::kI64 == (numeric_kind::kI64 & kNumericKindMask));

const _: () = assert!(numeric_kind::kI8 == (numeric_kind::kI8 & kNumericKindMask));

const _: () = assert!(numeric_kind::kS128 == (numeric_kind::kS128 & kNumericKindMask));

impl ValueTypeBase {
    pub unsafe fn value_type_code_numeric(this: *const Self) -> ValueTypeCode {
        match (*this).numeric_kind() {
            numeric_kind::kI32 => return kI32Code,
            numeric_kind::kI64 => return kI64Code,
            numeric_kind::kF32 => return kF32Code,
            numeric_kind::kF64 => return kF64Code,
            numeric_kind::kS128 => return kS128Code,
            numeric_kind::kI8 => return kI8Code,
            numeric_kind::kI16 => return kI16Code,
            numeric_kind::kF16 => return kF16Code,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn value_type_code_generic(this: *const Self) -> ValueTypeCode {
        match (*this).generic_kind() {
            generic_kind::kNoCont => return kNoContCode,
            generic_kind::kNoExn => return kNoExnCode,
            generic_kind::kNoExtern => return kNoExternCode,
            generic_kind::kNoFunc => return kNoFuncCode,
            generic_kind::kNoWaitqueue => return kNoWaitqueueCode,
            generic_kind::kNone => return kNoneCode,
            generic_kind::kFunc => return kFuncRefCode,
            generic_kind::kAny => return kAnyRefCode,
            generic_kind::kExtern => return kExternRefCode,
            generic_kind::kExn => return kExnRefCode,
            generic_kind::kCont => return kContRefCode,
            generic_kind::kWaitqueue => return kWaitqueueRefCode,
            generic_kind::kEq => return kEqRefCode,
            generic_kind::kStruct => return kStructRefCode,
            generic_kind::kArray => return kArrayRefCode,
            generic_kind::kString => return kStringRefCode,
            generic_kind::kStringViewWtf8 => return kStringViewWtf8Code,
            generic_kind::kStringViewWtf16 => return kStringViewWtf16Code,
            generic_kind::kStringViewIter => return kStringViewIterCode,
            generic_kind::kI31 => return kI31RefCode,
            generic_kind::kVoid => return kVoidCode,
            generic_kind::kTop => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            generic_kind::kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            generic_kind::kExternString => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn generic_heaptype_name(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(buf, ostringstream);
        ostringstream::ctor(buf);
        let _buf = rt::guard(buf);
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&(*this).is_shared()) {
            op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"shared ".as_ptr());
        }
        match (*this).generic_kind() {
            generic_kind::kVoid => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"<void>".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kTop => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"<top>".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kBottom => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"<bot>".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kExternString => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"<extern_string>".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kNoCont => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"nocont".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kNoExn => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"noexn".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kNoExtern => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"noextern".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kNoFunc => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"nofunc".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kNoWaitqueue => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"nowaitqueue".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kNone => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"none".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kFunc => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"func".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kAny => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"any".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kExtern => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"extern".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kExn => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"exn".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kCont => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"cont".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kWaitqueue => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"waitqueue".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kEq => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"eq".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kStruct => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"struct".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kArray => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"array".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kString => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"string".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kStringViewWtf8 => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"stringview_wtf8".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kStringViewWtf16 => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"stringview_wtf16".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kStringViewIter => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"stringview_iter".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            generic_kind::kI31 => {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"i31".as_ptr());
                ostringstream::str__const(ret, buf);
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn name(ret: *mut basic_string<i8>, this: *const Self) {
        if (*this).is_numeric() {
            match (*this).numeric_kind() {
                numeric_kind::kI32 => {
                    <basic_string<i8>>::ctor_0(ret, c"i32".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                numeric_kind::kI64 => {
                    <basic_string<i8>>::ctor_0(ret, c"i64".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                numeric_kind::kF32 => {
                    <basic_string<i8>>::ctor_0(ret, c"f32".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                numeric_kind::kF64 => {
                    <basic_string<i8>>::ctor_0(ret, c"f64".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                numeric_kind::kS128 => {
                    <basic_string<i8>>::ctor_0(ret, c"v128".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                numeric_kind::kI8 => {
                    <basic_string<i8>>::ctor_0(ret, c"i8".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                numeric_kind::kI16 => {
                    <basic_string<i8>>::ctor_0(ret, c"i16".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                numeric_kind::kF16 => {
                    <basic_string<i8>>::ctor_0(ret, c"f16".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        rt::local!(buf, ostringstream);
        ostringstream::ctor(buf);
        let _buf = rt::guard(buf);
        if (*this).has_index() {
            op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"(ref ".as_ptr());
            if (*this).is_nullable() {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"null ".as_ptr());
            }
            if (*this).is_exact() {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"exact ".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(buf as *mut ostream, (*this).raw_index().index),
                c")".as_ptr(),
            );
            if (*this).can_be_i31() {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"|i31".as_ptr());
            }
        } else {
            let kind = (*this).generic_kind();
            if (*this).is_nullable() {
                if kind == generic_kind::kNone {
                    // The code below would produce "noneref", and we need to keep it
                    // that way for "(ref none)", so we need this special case.
                    <basic_string<i8>>::ctor_0(
                        ret,
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&(*this).is_shared()) {
                            c"(shared nullref)".as_ptr()
                        } else {
                            c"nullref".as_ptr()
                        },
                        rt::zeroed!(allocator<i8>),
                    );
                    return;
                } else if kind == generic_kind::kNoExn {
                    <basic_string<i8>>::ctor_0(
                        ret,
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&(*this).is_shared()) {
                            c"(shared nullexnref)".as_ptr()
                        } else {
                            c"nullexnref".as_ptr()
                        },
                        rt::zeroed!(allocator<i8>),
                    );
                    return;
                } else if kind == generic_kind::kNoExtern {
                    <basic_string<i8>>::ctor_0(
                        ret,
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&(*this).is_shared()) {
                            c"(shared nullexternref)".as_ptr()
                        } else {
                            c"nullexternref".as_ptr()
                        },
                        rt::zeroed!(allocator<i8>),
                    );
                    return;
                } else if kind == generic_kind::kNoFunc {
                    <basic_string<i8>>::ctor_0(
                        ret,
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&(*this).is_shared()) {
                            c"(shared nullfuncref)".as_ptr()
                        } else {
                            c"nullfuncref".as_ptr()
                        },
                        rt::zeroed!(allocator<i8>),
                    );
                    return;
                } else if kind == generic_kind::kNoCont {
                    <basic_string<i8>>::ctor_0(
                        ret,
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&(*this).is_shared()) {
                            c"(shared nullcontref)".as_ptr()
                        } else {
                            c"nullcontref".as_ptr()
                        },
                        rt::zeroed!(allocator<i8>),
                    );
                    return;
                }
            }
            let shorthand =
                ((*this).is_nullable() || (*this).is_sentinel() || (*this).is_string_view()) && !(*this).is_exact();
            let append_ref = (*this).is_nullable() && !(*this).is_sentinel() && !(*this).is_exact();
            if !shorthand {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"(ref ".as_ptr());
            }
            if !shorthand && (*this).is_nullable() {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"null ".as_ptr());
            }
            {
                rt::temp!(t_1, basic_string<i8>);
                Self::generic_heaptype_name(t_1.p(), this);
                op_shl_i8_char_traits_i8_allocator_i8(buf as *mut ostream, t_1.live());
            }
            if append_ref {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c"ref".as_ptr());
            }
            if !shorthand {
                op_shl_char_traits_i8_i8_ptr(buf as *mut ostream, c")".as_ptr());
            }
            let default_can_be_i31 =
                kind == generic_kind::kI31 || kind == generic_kind::kEq || kind == generic_kind::kAny;
            if (*this).can_be_i31() != default_can_be_i31 {
                op_shl_char_traits_i8_i8_ptr(
                    buf as *mut ostream,
                    if (*this).can_be_i31() { c"|i31".as_ptr() } else { c"∖i31".as_ptr() },
                );
            }
        }
        ostringstream::str__const(ret, buf);
    }
}

pub unsafe fn WasmReturnTypeFromSignature(wasm_signature: *const CanonicalSig) -> __Cr_optional_15d95<u8> {
    if Signature::<CanonicalValueType>::return_count(wasm_signature as *const Signature<CanonicalValueType>) == 0 {
        return __Cr_optional_15d95::<u8>::__Cr_new_7944d();
    }
    let return_type =
        Signature::<CanonicalValueType>::GetReturn(wasm_signature as *const Signature<CanonicalValueType>, 0);
    __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(return_type.base.kind())
}

pub unsafe fn EquivalentNumericSig(a: *const CanonicalSig, b: *const Signature<ValueType>) -> bool {
    if Signature::<CanonicalValueType>::parameter_count(a as *const Signature<CanonicalValueType>)
        != Signature::<ValueType>::parameter_count(b)
    {
        return false;
    }
    if Signature::<CanonicalValueType>::return_count(a as *const Signature<CanonicalValueType>)
        != Signature::<ValueType>::return_count(b)
    {
        return false;
    }
    let a_types = Signature::<CanonicalValueType>::all(a as *const Signature<CanonicalValueType>);
    let b_types = Signature::<ValueType>::all(b);
    for i in 0..a_types.size() {
        if !(*a_types.op_index(i)).base.is_numeric() {
            return false;
        }
        if (*a_types.op_index(i)).base.kind() != (*b_types.op_index(i)).base.kind() {
            return false;
        }
    }
    true
}

pub unsafe fn ReplaceTypeInSig(
    zone: *mut Zone,
    sig: *const Signature<ValueType>,
    from: ValueType,
    to: ValueType,
    num_replacements: usize,
) -> *const Signature<ValueType> {
    let param_occurences = count_const_ValueType_ptr_ValueType(
        Signature::<ValueType>::parameters(sig).begin(),
        Signature::<ValueType>::parameters(sig).end(),
        &raw const from,
    ) as usize;
    let return_occurences = count_const_ValueType_ptr_ValueType(
        Signature::<ValueType>::returns(sig).begin(),
        Signature::<ValueType>::returns(sig).end(),
        &raw const from,
    ) as usize;
    if param_occurences == 0 && return_occurences == 0 {
        return sig;
    }
    let mut builder = SignatureBuilder_FunctionSig_ValueType::new(
        zone,
        Signature::<ValueType>::return_count(sig)
            .wrapping_add(return_occurences.wrapping_mul(num_replacements.wrapping_sub(1))),
        Signature::<ValueType>::parameter_count(sig)
            .wrapping_add(param_occurences.wrapping_mul(num_replacements.wrapping_sub(1))),
    );
    let range_1 = Signature::<ValueType>::returns(sig);
    for ret_ in rt::values(range_1.begin(), range_1.end()) {
        if ret_.op_eq(from) {
            for _ in 0..num_replacements {
                SignatureBuilder_FunctionSig_ValueType::AddReturn(&raw mut builder, to);
            }
        } else {
            SignatureBuilder_FunctionSig_ValueType::AddReturn(&raw mut builder, ret_);
        }
    }
    let range_2 = Signature::<ValueType>::parameters(sig);
    for param in rt::values(range_2.begin(), range_2.end()) {
        if param.op_eq(from) {
            for _ in 0..num_replacements {
                SignatureBuilder_FunctionSig_ValueType::AddParam(&raw mut builder, to);
            }
        } else {
            SignatureBuilder_FunctionSig_ValueType::AddParam(&raw mut builder, param);
        }
    }
    SignatureBuilder_FunctionSig_ValueType::Get(&raw const builder)
}

pub unsafe fn GetI32Sig(zone: *mut Zone, sig: *const Signature<ValueType>) -> *const Signature<ValueType> {
    ReplaceTypeInSig(zone, sig, kWasmI64.to_ValueType(), kWasmI32.to_ValueType(), 2)
}

impl CanonicalSig {
    /// For predefined signatures, where we know what we're doing.
    pub unsafe fn ctor(
        this: *mut Self,
        return_count: usize,
        parameter_count: usize,
        reps: *const CanonicalValueType,
        index: CanonicalTypeIndex,
    ) {
        *(this as *mut Signature<CanonicalValueType>) =
            Signature::<CanonicalValueType>::new(return_count, parameter_count, reps);
        (*this).signature_hash_ = SignatureHasher::Hash_CanonicalSig(this);
        (*this).index_ = index;
    }
}

impl CanonicalSig_Builder {
    pub unsafe fn Get(this: *const Self, index: CanonicalTypeIndex) -> *const CanonicalSig {
        let sig = SignatureBuilder::<CanonicalSig, CanonicalValueType>::Get(
            this as *const SignatureBuilder<CanonicalSig, CanonicalValueType>,
        );
        (*sig).signature_hash_ = SignatureHasher::Hash_CanonicalSig(sig);
        (*sig).index_ = index;
        sig
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIndex {
    pub index: u32,
}

impl TypeIndex {
    // We intentionally don't define comparison operators here, because
    // different subclasses must not be compared to each other.

    pub const kInvalid: u32 = !0;

    #[inline]
    pub unsafe fn valid(self) -> bool { self.index != Self::kInvalid }

    #[inline]
    pub unsafe fn hash_value(self) -> usize { self.index as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTypeIndex {
    pub base: TypeIndex,
}

impl ModuleTypeIndex {
    /// Can't use "=default" because the base class doesn't have operator<=>.
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.base.index == other.base.index }

    #[inline]
    pub unsafe fn op_cmp(self, other: Self) -> strong_ordering {
        if self.base.index < other.base.index {
            strong_ordering::less
        } else if self.base.index > other.base.index {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self { base: TypeIndex { index: TypeIndex::kInvalid } } }
}

/// Used as the supertype for a type at the top of the type hierarchy.
pub const kNoSuperType: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: u32::MAX } };

pub const kNoType: ModuleTypeIndex = kNoSuperType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalTypeIndex {
    pub base: TypeIndex,
}

impl CanonicalTypeIndex {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.base.index == other.base.index }

    #[inline]
    pub unsafe fn op_cmp(self, other: Self) -> strong_ordering {
        if self.base.index < other.base.index {
            strong_ordering::less
        } else if self.base.index > other.base.index {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self { base: TypeIndex { index: TypeIndex::kInvalid } } }
}

#[inline]
pub unsafe fn op_shl(oss: *mut ostream, index: TypeIndex) -> *mut ostream { ostream::op_shl_u32(oss, index.index) }

pub type Nullability = bool;
pub const kNonNullable: Nullability = false;
pub const kNullable: Nullability = true;

pub type Exactness = bool;
pub const kAnySubtype: Exactness = false;
pub const kExact: Exactness = true;

pub type ValueKind = u8;
pub const kVoid: ValueKind = 0;
pub const kI32: ValueKind = 1;
pub const kI64: ValueKind = 2;
pub const kF32: ValueKind = 3;
pub const kF64: ValueKind = 4;
pub const kS128: ValueKind = 5;
pub const kI8: ValueKind = 6;
pub const kI16: ValueKind = 7;
pub const kF16: ValueKind = 8;
pub const kRef: ValueKind = 9;
pub const kRefNull: ValueKind = 10;
pub const kTop: ValueKind = 11;
pub const kBottom: ValueKind = 12;

/// 2 bits to coarsely classify ValueTypes.
pub type TypeKind = u8;
pub mod type_kind {
    /// i32, etc. FOREACH_NUMERIC_VALUE_TYPE above.
    pub const kNumeric: u8 = 0;
    /// top, bottom, void. Have "SENTINEL" above.
    pub const kSentinel: u8 = 2;
    /// anyref, eqref, funcref, etc. Have "REF" above.
    pub const kAbstractRef: u8 = 1;
    pub const kIndexedRef: u8 = 3;
}

pub type RefTypeKind = u8;
pub mod ref_type_kind {
    pub const kOther: u8 = 0;
    pub const kFunction: u8 = 1;
    pub const kStruct: u8 = 2;
    pub const kArray: u8 = 3;
    pub const kCont: u8 = 4;
    pub const kLastValue: u8 = kCont;
}

const _: () = assert!(
    BitField_FastIterableState_0_2::base_kMask_17548
        == (BitField_bool_0_1::base_kMask_7f9bd | BitField_bool_1_1::base_kMask_abb4b)
);

/// Useful for HeapTypes, whose "shared" bit is orthogonal to their kind.
pub const kGenericKindMask: u32 = BitField_u32_9_21::base_kMask_acbe7
    | RefTypeKindField::base_kMask_91f4e
    | BitField_FastIterableState_0_2::base_kMask_17548;

/// Useful for numeric types which are always considered "shared".
pub const kNumericKindMask: u32 = kGenericKindMask | BitField_SharedFlag_5_1::base_kMask_2d702;

pub const kNumericExtraBits: u32 = 32;

pub const kNumberOfGenericKinds: u32 = 23;

pub const kNumberOfNumericKinds: u32 = 8;

pub const kNumberOfStandardTypes: u32 = kNumberOfGenericKinds + kNumberOfNumericKinds;

/// We define one enum with all non-indexed types, in a compact encoding
/// space. These enum values will equal the contents of the {PayloadField} for
/// the respective ValueTypes.
pub type StandardType = u8;
pub mod standard_type {
    pub const kVoid: u8 = 0;
    pub const kTop: u8 = 1;
    pub const kBottom: u8 = 2;
    pub const kExternString: u8 = 3;
    pub const kNoCont: u8 = 4;
    pub const kNoExn: u8 = 5;
    pub const kNoExtern: u8 = 6;
    pub const kNoFunc: u8 = 7;
    pub const kNoWaitqueue: u8 = 8;
    pub const kNone: u8 = 9;
    pub const kFunc: u8 = 10;
    pub const kAny: u8 = 11;
    pub const kExtern: u8 = 12;
    pub const kExn: u8 = 13;
    pub const kCont: u8 = 14;
    pub const kWaitqueue: u8 = 15;
    pub const kEq: u8 = 16;
    pub const kStruct: u8 = 17;
    pub const kArray: u8 = 18;
    pub const kString: u8 = 19;
    pub const kStringViewWtf8: u8 = 20;
    pub const kStringViewWtf16: u8 = 21;
    pub const kStringViewIter: u8 = 22;
    pub const kI32: u8 = 23;
    pub const kI64: u8 = 24;
    pub const kF32: u8 = 25;
    pub const kF64: u8 = 26;
    pub const kS128: u8 = 27;
    pub const kI8: u8 = 28;
    pub const kI16: u8 = 29;
    pub const kF16: u8 = 30;
    /// i31 has no dedicated StandardType payload; it uses kNone + CanBeI31Field.
    pub const kI31: u8 = kNone;
}

/// We additionally define separate enums for generic and numeric types, so that
/// we can write exhaustive switch statements. These enums' values include
/// additional relevant bits in the {bit_field_}s of the respective HeapTypes/
/// ValueTypes, so that certain checks can be expressed as bit field comparisons.
pub type GenericKind = u32;
pub mod generic_kind {
    pub const kVoid: u32 = 2;
    pub const kTop: u32 = 514;
    pub const kBottom: u32 = 1026;
    pub const kExternString: u32 = 1537;
    pub const kNoCont: u32 = 2305;
    pub const kNoExn: u32 = 2561;
    pub const kNoExtern: u32 = 3073;
    pub const kNoFunc: u32 = 3649;
    pub const kNoWaitqueue: u32 = 4097;
    pub const kNone: u32 = 4609;
    pub const kFunc: u32 = 5185;
    pub const kAny: u32 = 5633;
    pub const kExtern: u32 = 6145;
    pub const kExn: u32 = 6657;
    pub const kCont: u32 = 7425;
    pub const kWaitqueue: u32 = 7681;
    pub const kEq: u32 = 8193;
    pub const kStruct: u32 = 8833;
    pub const kArray: u32 = 9409;
    pub const kString: u32 = 9729;
    pub const kStringViewWtf8: u32 = 10241;
    pub const kStringViewWtf16: u32 = 10753;
    pub const kStringViewIter: u32 = 11265;
    pub const kI31: u32 = 4625;
}

pub type NumericKind = u32;
pub mod numeric_kind {
    pub const kI32: u32 = 11808;
    pub const kI64: u32 = 12320;
    pub const kF32: u32 = 12832;
    pub const kF64: u32 = 13344;
    pub const kS128: u32 = 13856;
    pub const kI8: u32 = 14368;
    pub const kI16: u32 = 14880;
    pub const kF16: u32 = 15392;
}

/// Useful for dense lookup tables.
#[inline]
pub unsafe fn ToZeroBasedIndex(kind: NumericKind) -> u32 {
    // Inside {StandardType}, generic types come first.
    const { assert!(standard_type::kI32 as u32 >= kNumberOfGenericKinds) };
    let raw = BitField_u32_9_21::base_decode_u32_f0a0f::<{ BitField_u32_9_21::base_kMask_acbe7 }, { base_kShift_2d3a5 }>(
        kind,
    );
    // TODO(manoskouk): We should consider adding bounds checks at use sites.
    raw.wrapping_sub(kNumberOfGenericKinds)
}

#[inline]
pub unsafe fn IsNullKind(kind: GenericKind) -> bool {
    match kind {
        generic_kind::kNoCont => return true,
        generic_kind::kNoExn => return true,
        generic_kind::kNoExtern => return true,
        generic_kind::kNoFunc => return true,
        generic_kind::kNoWaitqueue => return true,
        generic_kind::kNone => return true,
        _ => {}
    }
    false
}

/// {ValueTypeBase} shouldn't be used directly; code should be using one of
/// the subclasses. To enforce this, the public interface is limited to
/// type index agnostic getters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTypeBase {
    pub bit_field_: u32,
}

impl ValueTypeBase {
    pub const kNumIndexBits: i32 = BitField_u32_9_21::base_kSize_0ec52;

    pub const kIsRefBit: u32 = BitField_bool_0_1::base_kMask_7f9bd;

    pub const kIsNullableBit: u32 = BitField_bool_2_1::base_kMask_16930;

    pub const kIsSharedBit: u32 = BitField_SharedFlag_5_1::base_kMask_2d702;

    pub const kHasIndexBit: u32 = BitField_bool_1_1::base_kMask_abb4b;

    pub const kIndexBits: u32 = BitField_u32_9_21::base_kMask_acbe7;

    pub const kIndexShift: u32 = base_kShift_2d3a5 as u32;

    #[inline]
    pub unsafe fn new() -> Self {
        Self::new_GenericKind(
            generic_kind::kVoid,
            kNonNullable,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        )
    }

    /// This is specifically for the needs of the decoder: sometimes we need to
    /// create the ValueType instance when we still only know the type index.
    /// Once we know more about the referenced type, this function updates those
    /// bits to their correct values.
    #[inline]
    pub unsafe fn Populate(this: *mut Self, shared: StrongAlias<SharedFlagTag, bool>, kind: RefTypeKind) {
        let bits = BitField_SharedFlag_5_1::base_update_u32_T_21f09::<
            { BitField_SharedFlag_5_1::base_kMask_2d702 },
            { base_kShift_aba77 },
        >((*this).bit_field_, shared);
        (*this).bit_field_ = RefTypeKindField::base_update_u32_T_a3d73::<
            { RefTypeKindField::base_kMask_91f4e },
            { base_kShift_1b599 },
        >(bits, kind);
    }

    #[inline]
    pub unsafe fn type_kind(self) -> TypeKind {
        BitField_FastIterableState_0_2::base_decode_u32_b9b77::<
            { BitField_FastIterableState_0_2::base_kMask_17548 },
            { base_kShift_185f4 },
        >(self.bit_field_)
    }

    #[inline]
    pub unsafe fn has_index(self) -> bool { self.type_kind() == type_kind::kIndexedRef }

    #[inline]
    pub unsafe fn is_sentinel(self) -> bool { self.type_kind() == type_kind::kSentinel }

    #[inline]
    pub unsafe fn is_numeric(self) -> bool { self.type_kind() == type_kind::kNumeric }

    #[inline]
    pub unsafe fn is_abstract_ref(self) -> bool { self.type_kind() == type_kind::kAbstractRef }

    /// Any kind of reference: abstract or indexed.
    #[inline]
    pub unsafe fn is_ref(self) -> bool {
        BitField_bool_0_1::base_decode_u32_37bc9::<{ BitField_bool_0_1::base_kMask_7f9bd }>(self.bit_field_)
    }

    #[inline]
    pub unsafe fn nullability(self) -> Nullability {
        BitField_bool_2_1::base_decode_u32_37bc9::<{ BitField_bool_2_1::base_kMask_16930 }>(self.bit_field_)
    }

    #[inline]
    pub unsafe fn is_nullable(self) -> bool { self.is_ref() && self.nullability() }

    #[inline]
    pub unsafe fn is_non_nullable(self) -> bool { self.is_ref() && !self.nullability() }

    #[inline]
    pub unsafe fn exactness(self) -> Exactness {
        BitField_bool_3_1::base_decode_u32_37bc9::<{ BitField_bool_3_1::base_kMask_d0354 }>(self.bit_field_)
    }

    #[inline]
    pub unsafe fn is_exact(self) -> bool { self.exactness() == kExact }

    #[inline]
    pub unsafe fn can_be_i31(self) -> bool {
        BitField_bool_4_1::base_decode_u32_37bc9::<{ BitField_bool_4_1::base_kMask_3af7d }>(self.bit_field_)
    }

    #[inline]
    pub unsafe fn is_shared(self) -> StrongAlias<SharedFlagTag, bool> {
        BitField_SharedFlag_5_1::base_decode_u32_e93b5::<{ BitField_SharedFlag_5_1::base_kMask_2d702 }>(self.bit_field_)
    }

    #[inline]
    pub unsafe fn ref_type_kind(self) -> RefTypeKind {
        RefTypeKindField::base_decode_u32_b9b77::<{ RefTypeKindField::base_kMask_91f4e }, { base_kShift_1b599 }>(
            self.bit_field_,
        )
    }

    #[inline]
    pub unsafe fn standard_type(self) -> StandardType {
        BitField_u32_9_21::base_decode_u32_f0a0f::<{ BitField_u32_9_21::base_kMask_acbe7 }, { base_kShift_2d3a5 }>(
            self.bit_field_,
        ) as StandardType
    }

    #[inline]
    pub unsafe fn numeric_kind(self) -> NumericKind { self.bit_field_ & kNumericKindMask }

    #[inline]
    pub unsafe fn generic_kind(self) -> GenericKind {
        let mut mask = kGenericKindMask;
        if self.standard_type() == standard_type::kNone {
            mask |= BitField_bool_4_1::base_kMask_3af7d;
        }
        self.bit_field_ & mask
    }

    #[inline]
    pub unsafe fn is_bottom(self) -> bool {
        let bits = self.bit_field_ & kGenericKindMask;
        bits == generic_kind::kBottom
    }

    #[inline]
    pub unsafe fn is_top(self) -> bool {
        let bits = self.bit_field_ & kGenericKindMask;
        bits == generic_kind::kTop
    }

    #[inline]
    pub unsafe fn is_void(self) -> bool {
        let bits = self.bit_field_ & kGenericKindMask;
        bits == generic_kind::kVoid
    }

    #[inline]
    pub unsafe fn is_none_or_bottom(self) -> bool {
        let bits = self.bit_field_ & (kGenericKindMask | BitField_bool_4_1::base_kMask_3af7d);
        bits == generic_kind::kNone || bits == generic_kind::kBottom
    }

    #[inline]
    pub unsafe fn is_string_view(self) -> bool {
        let bits = self.bit_field_ & kGenericKindMask;
        bits == generic_kind::kStringViewWtf8
            || bits == generic_kind::kStringViewWtf16
            || bits == generic_kind::kStringViewIter
    }

    #[inline]
    pub unsafe fn is_packed(self) -> bool {
        self.bit_field_ == numeric_kind::kI8
            || self.bit_field_ == numeric_kind::kI16
            || self.bit_field_ == numeric_kind::kF16
    }

    #[inline]
    pub unsafe fn is_reference_to(self, type_: GenericKind) -> bool {
        self.is_abstract_ref() && self.generic_kind() == type_
    }

    #[inline]
    pub unsafe fn is_defaultable(self) -> bool { self.is_numeric() || self.is_nullable() }

    #[inline]
    pub unsafe fn is_uninhabited(self) -> bool {
        if self.is_bottom() {
            return true;
        }
        if self.is_defaultable() || self.can_be_i31() {
            return false;
        }
        if self.has_index() {
            return false;
        }
        // Non-nullable references to null types are uninhabitable.
        IsNullKind(self.generic_kind())
    }

    #[inline]
    pub unsafe fn use_wasm_null(self) -> bool {
        // TODO(jkummerow): Consider calling {wasm::IsSubtypeOf}.
        if self.has_index() {
            return true;
        }
        let ref_ = self.generic_kind();
        if ref_ == generic_kind::kExtern {
            return false;
        }
        if ref_ == generic_kind::kExternString {
            return false;
        }
        if ref_ == generic_kind::kNoExtern {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn is_none_type(self) -> bool {
        if !self.is_abstract_ref() {
            return false;
        }
        IsNullKind(self.generic_kind())
    }

    #[inline]
    pub unsafe fn value_kind_size_log2(self) -> u8 {
        if self.is_ref() {
            return kTaggedSizeLog2 as u8;
        }
        let index = ToZeroBasedIndex(self.numeric_kind());
        *(ValueTypeBase_value_kind_size_log2_kValueKindSizeLog2.p() as *const u8).offset(index as isize)
    }
}

pub static ValueTypeBase_value_kind_size_log2_kValueKindSizeLog2: rt::Const<[u8; 8]> =
    rt::Const::new([2, 3, 2, 3, 4, 0, 1, 1]);

impl ValueTypeBase {
    #[inline]
    pub unsafe fn value_kind_size(self) -> u8 {
        if self.is_ref() {
            return kTaggedSize as u8;
        }
        let index = ToZeroBasedIndex(self.numeric_kind());
        *(ValueTypeBase_value_kind_size_kValueKindSize.p() as *const u8).offset(index as isize)
    }
}

pub static ValueTypeBase_value_kind_size_kValueKindSize: rt::Const<[u8; 8]> =
    rt::Const::new([1 << 2, 1 << 3, 1 << 2, 1 << 3, 1 << 4, 1 << 0, 1 << 1, 1 << 1]);

impl ValueTypeBase {
    #[inline]
    pub unsafe fn value_kind_full_size(self) -> i32 {
        if self.is_ref() {
            // Uncompressed pointer size.
            return kSystemPointerSize;
        }
        self.value_kind_size() as i32
    }

    /// ************************** Machine-type related **************************
    #[inline]
    pub unsafe fn machine_type(self) -> MachineType {
        // TODO(jkummerow): Do any callers ever pass a sentinel here?
        if self.is_sentinel() {
            return MachineType::None_();
        }
        if self.is_ref() {
            return MachineType::AnyTagged();
        }
        let index = ToZeroBasedIndex(self.numeric_kind());
        *(ValueTypeBase_machine_type_kMachineType.p() as *const MachineType).offset(index as isize)
    }
}

pub static ValueTypeBase_machine_type_kMachineType: rt::Const<[MachineType; 8]> = rt::Const::new([
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 },
    MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kSimd128, semantic_: machine_semantic::kNone },
    MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: 16, semantic_: machine_semantic::kNumber },
]);

impl ValueTypeBase {
    #[inline]
    pub unsafe fn machine_representation(self) -> MachineRepresentation { self.machine_type().representation() }

    /// ******************************** Encoding *********************************/
    /// Returns the first byte of this type's representation in the wasm binary
    /// format. Prioritizes shorthand encodings, e.g. kFuncRefCode.
    #[inline]
    pub unsafe fn value_type_code(this: *const Self) -> ValueTypeCode {
        if (*this).is_numeric() {
            return Self::value_type_code_numeric(this);
        }
        if (*this).is_ref() && (*this).encoding_needs_heap_type() {
            return if (*this).is_nullable() { kRefNullCode } else { kRefCode };
        }
        Self::value_type_code_generic(this)
    }

    /// Returns true iff the heap type is needed to encode this type in the wasm
    /// binary format, taking into account available type shorthands.
    #[inline]
    pub unsafe fn encoding_needs_heap_type(self) -> bool {
        if self.has_index() {
            return true;
        }
        if !self.is_abstract_ref() {
            return false;
        }
        !self.is_nullable() || *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&self.is_shared())
    }

    #[inline]
    pub unsafe fn encoding_needs_shared(self) -> bool {
        self.is_abstract_ref() && *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&self.is_shared())
    }

    #[inline]
    pub unsafe fn encoding_needs_exact(self) -> bool { self.is_exact() }

    /// ***************************** Pretty-printing ****************************
    #[inline]
    pub unsafe fn short_name(self) -> i8 {
        if self.is_ref() {
            return if self.is_nullable() { b'n' as i8 } else { b'r' as i8 };
        }
        if self.is_sentinel() {
            if self.is_void() {
                return b'v' as i8;
            }
            if self.is_top() {
                return 92;
            }
            if self.is_bottom() {
                return b'*' as i8;
            }
            // Otherwise fall through to the DCHECK in {numeric_kind()}.
        }
        let index = ToZeroBasedIndex(self.numeric_kind());
        *(ValueTypeBase_short_name_kNumericShortName.p() as *const i8).offset(index as isize)
    }
}

pub static ValueTypeBase_short_name_kNumericShortName: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"ilfdsbhp"));

impl ValueTypeBase {
    #[inline]
    pub unsafe fn is_valid(self) -> bool {
        const { assert!(standard_type::kI32 as i32 > standard_type::kAny as i32) };
        let payload = BitField_u32_9_21::base_decode_u32_f0a0f::<
            { BitField_u32_9_21::base_kMask_acbe7 },
            { base_kShift_2d3a5 },
        >(self.bit_field_);
        if self.is_numeric() {
            // For numeric types, everything outside the payload is fixed.
            if (self.bit_field_ & !BitField_u32_9_21::base_kMask_acbe7) != kNumericExtraBits {
                return false;
            }
            return payload >= kNumberOfGenericKinds && payload < kNumberOfStandardTypes;
        }
        if self.ref_type_kind() > ref_type_kind::kLastValue {
            return false;
        }
        if self.can_be_i31() && !self.is_ref() {
            return false;
        }
        if !self.has_index() {
            // Generic types must be part of the predefined set.
            if payload >= kNumberOfGenericKinds {
                return false;
            }
            // Only indexed types can be exact.
            if self.is_exact() {
                return false;
            }
        }
        // Both generic and indexed ref types must leave the reserved bits free.
        BitField_u32_30_2::base_decode_u32_f0a0f::<{ base_kMask_9baf1 }, { base_kShift_ef6c2 }>(self.bit_field_) == 0
    }

    #[inline]
    pub unsafe fn raw_bit_field(self) -> u32 { self.bit_field_ }

    #[inline]
    pub unsafe fn hash_value(self) -> usize { self.bit_field_ as usize }

    /// ************************ Incremental transition ***************************/
    /// The following methods are deprecated. Their usage should be replaced.
    #[inline]
    pub unsafe fn Primitive(kind: ValueKind) -> Self {
        match kind {
            kI32 => return Self::new_NumericKind(numeric_kind::kI32),
            kI64 => return Self::new_NumericKind(numeric_kind::kI64),
            kF32 => return Self::new_NumericKind(numeric_kind::kF32),
            kF64 => return Self::new_NumericKind(numeric_kind::kF64),
            kS128 => return Self::new_NumericKind(numeric_kind::kS128),
            kI8 => return Self::new_NumericKind(numeric_kind::kI8),
            kI16 => return Self::new_NumericKind(numeric_kind::kI16),
            kF16 => return Self::new_NumericKind(numeric_kind::kF16),
            kVoid => {
                return Self::new_GenericKind(
                    generic_kind::kVoid,
                    kNonNullable,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                );
            }
            kRef | kRefNull | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        // The input value of the switch is untrusted, so even if it's exhaustive,
        // it can skip all cases and end up here, triggering UB since there's no
        // return.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn kind(self) -> ValueKind {
        if self.is_numeric() {
            match self.numeric_kind() {
                numeric_kind::kI32 => return kI32,
                numeric_kind::kI64 => return kI64,
                numeric_kind::kF32 => return kF32,
                numeric_kind::kF64 => return kF64,
                numeric_kind::kS128 => return kS128,
                numeric_kind::kI8 => return kI8,
                numeric_kind::kI16 => return kI16,
                numeric_kind::kF16 => return kF16,
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        if self.is_top() {
            return kTop;
        }
        if self.is_bottom() {
            return kBottom;
        }
        if self.is_void() {
            return kVoid;
        }
        if self.is_nullable() { kRefNull } else { kRef }
    }

    #[inline]
    pub unsafe fn new_u32(bit_field: u32) -> Self { Self { bit_field_: bit_field } }

    #[inline]
    pub unsafe fn new_NumericKind(kind: NumericKind) -> Self { Self { bit_field_: kind } }

    #[inline]
    pub unsafe fn new_GenericKind(
        kind: GenericKind,
        nullable: Nullability,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        Self {
            bit_field_: kind
                | BitField_bool_2_1::encode_Nullability(nullable)
                | BitField_bool_4_1::base_encode_bool_2f93b::<{ base_kShift_148a0 }>(
                    kind == generic_kind::kI31 || kind == generic_kind::kEq || kind == generic_kind::kAny,
                )
                | BitField_SharedFlag_5_1::base_encode_T_c450b::<{ base_kShift_aba77 }>(is_shared),
        }
    }

    #[inline]
    pub unsafe fn new_TypeIndex(
        index: TypeIndex,
        nullable: Nullability,
        exact: Exactness,
        shared: StrongAlias<SharedFlagTag, bool>,
        ref_type_kind: RefTypeKind,
    ) -> Self {
        let this = Self {
            bit_field_: BitField_FastIterableState_0_2::base_encode_T_32665::<{ base_kShift_185f4 }>(
                type_kind::kIndexedRef,
            ) | BitField_bool_2_1::encode_Nullability(nullable)
                | BitField_bool_3_1::encode_Exactness(exact)
                | BitField_SharedFlag_5_1::base_encode_T_c450b::<{ base_kShift_aba77 }>(shared)
                | RefTypeKindField::base_encode_T_32665::<{ base_kShift_1b599 }>(ref_type_kind)
                | BitField_u32_9_21::base_encode_u32_83011::<
                    { BitField_u32_9_21::base_kMax_4956e },
                    { base_kShift_2d3a5 },
                >(index.index),
        };
        // We shouldn't need this, but experience has shown that having an extra
        // "safety net" here is valuable every now and then.
        rt::check!(
            BitField_u32_9_21::base_is_valid_u32_68029::<{ BitField_u32_9_21::base_kMax_4956e }>(index.index),
            V8_Fatal,
            c"value_type_impl::PayloadField::is_valid(index.index)"
        );
        this
    }

    #[inline]
    pub unsafe fn raw_index(self) -> TypeIndex {
        let mut v_1 = rt::room!(TypeIndex);
        v_1.index = BitField_u32_9_21::base_decode_u32_f0a0f::<
            { BitField_u32_9_21::base_kMask_acbe7 },
            { base_kShift_2d3a5 },
        >(self.bit_field_);
        v_1
    }
}

/// A HeapType is like a ValueType where {is_numeric()} is known to be false
/// and the value of {is_nullable()} is ignored.
/// Uses module-specific type indices.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapType {
    pub base: ValueTypeBase,
}

impl HeapType {
    #[inline]
    pub unsafe fn Generic(kind: GenericKind, shared: StrongAlias<SharedFlagTag, bool>) -> Self {
        Self { base: ValueTypeBase::new_GenericKind(kind, kNullable, shared) }
    }

    #[inline]
    pub unsafe fn Index(
        index: ModuleTypeIndex,
        shared: StrongAlias<SharedFlagTag, bool>,
        kind: RefTypeKind,
        exact: Exactness,
    ) -> Self {
        Self { base: ValueTypeBase::new_TypeIndex(index.base, kNullable, exact, shared, kind) }
    }

    #[inline]
    pub unsafe fn FromBits(bits: u32) -> Self {
        let type_ = Self { base: ValueTypeBase::new_u32(bits) };
        type_
    }

    #[inline]
    pub unsafe fn from_code(code: u8, is_shared: StrongAlias<SharedFlagTag, bool>) -> Self {
        let kFirst = kFirstHeapTypeCode;
        let kLast = kLastHeapTypeCode;
        if code < kFirst || code > kLast {
            return Self::Generic(generic_kind::kBottom, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
        }
        Self::Generic(
            *__Cr_array_b7f31::<GenericKind, 27>::op_index_const(
                HeapType_from_code_kLookupTable.p(),
                (code as i32 - kFirst as i32) as usize,
            ),
            is_shared,
        )
    }
}

pub static HeapType_from_code_kLookupTable: rt::Const<__Cr_array_b7f31<GenericKind, 27>> =
    rt::Const::new(__Cr_array_b7f31::<GenericKind, 27> {
        __elems_: [
            generic_kind::kNoWaitqueue,
            generic_kind::kWaitqueue,
            generic_kind::kBottom,
            generic_kind::kBottom,
            generic_kind::kBottom,
            generic_kind::kStringViewWtf16,
            generic_kind::kStringViewIter,
            generic_kind::kBottom,
            generic_kind::kBottom,
            generic_kind::kBottom,
            generic_kind::kBottom,
            generic_kind::kStringViewWtf8,
            generic_kind::kString,
            generic_kind::kCont,
            generic_kind::kExn,
            generic_kind::kArray,
            generic_kind::kStruct,
            generic_kind::kI31,
            generic_kind::kEq,
            generic_kind::kAny,
            generic_kind::kExtern,
            generic_kind::kFunc,
            generic_kind::kNone,
            generic_kind::kNoExtern,
            generic_kind::kNoFunc,
            generic_kind::kNoExn,
            generic_kind::kNoCont,
        ],
    });

impl HeapType {
    #[inline]
    pub unsafe fn AsExact(self, exact: Exactness) -> Self {
        Self { base: ValueTypeBase::new_u32(BitField_bool_3_1::update_u32_Exactness(self.base.raw_bit_field(), exact)) }
    }

    #[inline]
    pub unsafe fn AsCanBeI31(self, can_be_i31: bool) -> Self {
        Self {
            base: ValueTypeBase::new_u32(BitField_bool_4_1::update_u32_bool::<
                { BitField_bool_4_1::base_kMask_3af7d },
                { base_kShift_148a0 },
            >(self.base.raw_bit_field(), can_be_i31)),
        }
    }

    #[inline]
    pub unsafe fn AsNonI31(self) -> Self { self.AsCanBeI31(false) }

    #[inline]
    pub unsafe fn code(this: *const Self) -> i32 {
        if (*this).base.has_index() {
            return (*this).ref_index().base.index as i32;
        }
        // Value type codes represent the first byte of the LEB128 encoding. To get
        // the int32 represented by a code, we sign-extend it from 7 to 32 bits.
        -128 | ValueTypeBase::value_type_code_generic(this as *const ValueTypeBase) as i32
    }

    #[inline]
    pub unsafe fn ref_index(self) -> ModuleTypeIndex { ModuleTypeIndex { base: self.base.raw_index() } }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        let kMask = !BitField_bool_0_1::base_kMask_7f9bd & !BitField_bool_2_1::base_kMask_16930;
        (self.base.bit_field_ & kMask) == (other.base.bit_field_ & kMask)
    }

    /// ***************************** Pretty-printing ****************************
    #[inline]
    pub unsafe fn name(ret: *mut basic_string<i8>, this: *const Self) {
        if (*this).base.has_index() {
            if (*this).base.is_exact() {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(ret, c"exact ".as_ptr(), {
                        to_string_u32(t_1.p(), (*this).base.raw_index().index);
                        t_1.live()
                    });
                }
                return;
            }
            to_string_u32(ret, (*this).base.raw_index().index);
            return;
        }
        ValueTypeBase::generic_heaptype_name(ret, this as *const ValueTypeBase);
    }
}

/// Uses module-specific type indices.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueType {
    pub base: ValueTypeBase,
}

impl ValueType {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: ValueTypeBase::new() } }

    #[inline]
    pub unsafe fn Primitive_NumericKind(kind: NumericKind) -> Self {
        Self { base: ValueTypeBase::new_NumericKind(kind) }
    }

    #[inline]
    pub unsafe fn Generic(kind: GenericKind, nullable: Nullability, shared: StrongAlias<SharedFlagTag, bool>) -> Self {
        Self { base: ValueTypeBase::new_GenericKind(kind, nullable, shared) }
    }

    pub unsafe fn Generic_plain(p0: GenericKind, p1: Nullability, p2: u8) -> Self {
        Self::Generic(p0, p1, rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn Ref_ModuleTypeIndex(
        index: ModuleTypeIndex,
        shared: StrongAlias<SharedFlagTag, bool>,
        kind: RefTypeKind,
    ) -> Self {
        Self { base: ValueTypeBase::new_TypeIndex(index.base, kNonNullable, kAnySubtype, shared, kind) }
    }

    #[inline]
    pub unsafe fn Ref(type_: HeapType) -> Self { Self { base: type_.base }.AsNonNull() }

    #[inline]
    pub unsafe fn RefNull_ModuleTypeIndex(
        index: ModuleTypeIndex,
        shared: StrongAlias<SharedFlagTag, bool>,
        kind: RefTypeKind,
    ) -> Self {
        Self { base: ValueTypeBase::new_TypeIndex(index.base, kNullable, kAnySubtype, shared, kind) }
    }

    #[inline]
    pub unsafe fn RefNull(type_: HeapType) -> Self { Self { base: type_.base }.AsNullable(kNullable) }

    #[inline]
    pub unsafe fn RefMaybeNull_ModuleTypeIndex(
        index: ModuleTypeIndex,
        nullable: Nullability,
        shared: StrongAlias<SharedFlagTag, bool>,
        kind: RefTypeKind,
    ) -> Self {
        Self { base: ValueTypeBase::new_TypeIndex(index.base, nullable, kAnySubtype, shared, kind) }
    }

    #[inline]
    pub unsafe fn RefMaybeNull(type_: HeapType, nullable: Nullability) -> Self {
        Self { base: type_.base }.AsNullable(nullable)
    }

    #[inline]
    pub unsafe fn FromRawBitField(bits: u32) -> Self { Self { base: ValueTypeBase::new_u32(bits) } }

    #[inline]
    pub unsafe fn AsNonNull(self) -> Self { self.AsNullable(kNonNullable) }

    #[inline]
    pub unsafe fn AsNullable(self, nullable: Nullability) -> Self {
        Self {
            base: ValueTypeBase::new_u32(BitField_bool_2_1::update_u32_Nullability(
                self.base.raw_bit_field(),
                nullable,
            )),
        }
    }

    #[inline]
    pub unsafe fn AsExact(self, exact: Exactness) -> Self {
        Self { base: ValueTypeBase::new_u32(BitField_bool_3_1::update_u32_Exactness(self.base.raw_bit_field(), exact)) }
    }

    #[inline]
    pub unsafe fn AsExactIfIndexed(self, exact: Exactness) -> Self {
        if !self.base.has_index() {
            return self;
        }
        self.AsExact(exact)
    }

    /// This will be replaced by direct calls to {AsExact} once the proposal
    /// has shipped by default and the flag is removed.
    #[inline]
    pub unsafe fn AsExactIfEnabled(self, enabled: WasmEnabledFeatures, exact: Exactness) -> Self {
        if !enabled.has_custom_descriptors() {
            return self;
        }
        self.AsExact(exact)
    }

    #[inline]
    pub unsafe fn AsCanBeI31(self, can_be_i31: bool) -> Self {
        Self {
            base: ValueTypeBase::new_u32(BitField_bool_4_1::update_u32_bool::<
                { BitField_bool_4_1::base_kMask_3af7d },
                { base_kShift_148a0 },
            >(self.base.raw_bit_field(), can_be_i31)),
        }
    }

    #[inline]
    pub unsafe fn AsNonI31(self) -> Self { self.AsCanBeI31(false) }

    #[inline]
    pub unsafe fn AsNonShared(self) -> Self {
        if !self.base.is_ref() {
            return self;
        }
        Self {
            base: ValueTypeBase::new_u32(BitField_SharedFlag_5_1::base_update_u32_T_21f09::<
                { BitField_SharedFlag_5_1::base_kMask_2d702 },
                { base_kShift_aba77 },
            >(
                self.base.raw_bit_field(),
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            )),
        }
    }

    #[inline]
    pub unsafe fn Unpacked(self) -> Self {
        if self.base.bit_field_ == numeric_kind::kI8 || self.base.bit_field_ == numeric_kind::kI16 {
            return Self::Primitive_NumericKind(numeric_kind::kI32);
        }
        if self.base.bit_field_ == numeric_kind::kF16 {
            return Self::Primitive_NumericKind(numeric_kind::kF32);
        }
        self
    }

    /// For incremental transition:
    #[inline]
    pub unsafe fn Primitive(kind: ValueKind) -> Self { Self { base: ValueTypeBase::Primitive(kind) } }

    #[inline]
    pub unsafe fn For(type_: MachineType) -> Self {
        match type_.representation() {
            machine_representation::kWord8 | machine_representation::kWord16 | machine_representation::kWord32 => {
                Self::Primitive_NumericKind(numeric_kind::kI32)
            }
            machine_representation::kWord64 => Self::Primitive_NumericKind(numeric_kind::kI64),
            machine_representation::kFloat32 => Self::Primitive_NumericKind(numeric_kind::kF32),
            machine_representation::kFloat64 => Self::Primitive_NumericKind(numeric_kind::kF64),
            machine_representation::kTaggedPointer => Self::Generic(
                generic_kind::kAny,
                kNullable,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            ),
            machine_representation::kSimd128 => Self::Primitive_NumericKind(numeric_kind::kS128),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.base.bit_field_ == other.base.bit_field_ }

    #[inline]
    pub unsafe fn heap_type(self) -> HeapType { HeapType { base: self.base } }

    #[inline]
    pub unsafe fn ref_index(self) -> ModuleTypeIndex { ModuleTypeIndex { base: self.base.raw_index() } }
}

/// Uses canonicalized type indices.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalValueType {
    pub base: ValueTypeBase,
}

impl CanonicalValueType {
    #[inline]
    pub unsafe fn Ref(index: CanonicalTypeIndex, shared: StrongAlias<SharedFlagTag, bool>, kind: RefTypeKind) -> Self {
        Self { base: ValueTypeBase::new_TypeIndex(index.base, kNonNullable, kAnySubtype, shared, kind) }
    }

    /// Technically this should take a "CanonicalHeapType", but we don't have
    /// that class because there's not enough use case for it.
    #[inline]
    pub unsafe fn RefMaybeNull(type_: Self, nullable: Nullability) -> Self {
        Self {
            base: ValueTypeBase::new_u32(BitField_bool_2_1::update_u32_Nullability(
                type_.base.raw_bit_field(),
                nullable,
            )),
        }
    }

    #[inline]
    pub unsafe fn FromRawBitField(bits: u32) -> Self { Self { base: ValueTypeBase::new_u32(bits) } }

    #[inline]
    pub unsafe fn AsExact(self, exact: Exactness) -> Self {
        Self { base: ValueTypeBase::new_u32(BitField_bool_3_1::update_u32_Exactness(self.base.raw_bit_field(), exact)) }
    }

    /// This will be replaced by direct calls to {AsExact} once the proposal
    /// has shipped by default and the flag is removed.
    #[inline]
    pub unsafe fn AsExactIfEnabled(self, enabled: WasmEnabledFeatures, exact: Exactness) -> Self {
        if !enabled.has_custom_descriptors() {
            return self;
        }
        self.AsExact(exact)
    }

    #[inline]
    pub unsafe fn ref_index(self) -> CanonicalTypeIndex { CanonicalTypeIndex { base: self.base.raw_index() } }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.base.bit_field_ == other.base.bit_field_ }

    /// For hashing everything except the index.
    #[inline]
    pub unsafe fn all_bits_without_index(self) -> u32 { self.base.bit_field_ & !ValueTypeBase::kIndexBits }

    /// For checking equality of everything except the index.
    #[inline]
    pub unsafe fn is_equal_except_index(self, other: Self) -> bool {
        self.all_bits_without_index() == other.all_bits_without_index()
    }

    #[inline]
    pub unsafe fn IsFunctionType(self) -> bool { self.base.ref_type_kind() == ref_type_kind::kFunction }
}

impl ValueType {
    #[inline]
    pub unsafe fn Canonicalize(self, index: CanonicalTypeIndex) -> CanonicalValueType {
        CanonicalValueType {
            base: ValueTypeBase::new_u32(BitField_u32_9_21::update_u32_u32::<
                { BitField_u32_9_21::base_kMask_acbe7 },
                { BitField_u32_9_21::base_kMax_4956e },
                { base_kShift_2d3a5 },
            >(self.base.raw_bit_field(), index.base.index)),
        }
    }
}

/// Non-indexed types. We use them for global constants; they have the
/// specific characteristic that they can be compared and implicitly converted
/// to both HeapTypes/ValueTypes and CanonicalValueTypes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndependentValueType {
    pub base: ValueTypeBase,
}

impl IndependentValueType {
    #[inline]
    pub unsafe fn to_ValueType(self) -> ValueType { ValueType { base: self.base } }

    #[inline]
    pub unsafe fn to_CanonicalValueType(self) -> CanonicalValueType { CanonicalValueType { base: self.base } }

    /// Implicit conversions aren't enough when the IndependentValueType is the
    /// left-hand side.
    #[inline]
    pub unsafe fn op_eq(self, b: ValueType) -> bool { self.base.raw_bit_field() == b.base.raw_bit_field() }

    #[inline]
    pub unsafe fn op_eq_CanonicalValueType(self, b: CanonicalValueType) -> bool {
        self.base.raw_bit_field() == b.base.raw_bit_field()
    }

    #[inline]
    pub unsafe fn new(bit_field: u32) -> Self { Self { base: ValueTypeBase::new_u32(bit_field) } }

    #[inline]
    pub unsafe fn new_GenericKind(
        kind: GenericKind,
        nullable: Nullability,
        shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        Self { base: ValueTypeBase::new_GenericKind(kind, nullable, shared) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndependentHeapType {
    pub base: IndependentValueType,
}

impl IndependentHeapType {
    #[inline]
    pub unsafe fn new_GenericKind(
        kind: GenericKind,
        nullable: Nullability,
        shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        Self { base: IndependentValueType::new_GenericKind(kind, nullable, shared) }
    }

    #[inline]
    pub unsafe fn AsNonNull(self) -> Self {
        Self::new(BitField_bool_2_1::update_u32_Nullability(self.base.base.raw_bit_field(), kNonNullable))
    }

    #[inline]
    pub unsafe fn AsCanBeI31(self, can_be_i31: bool) -> Self {
        Self::new(BitField_bool_4_1::update_u32_bool::<{ BitField_bool_4_1::base_kMask_3af7d }, { base_kShift_148a0 }>(
            self.base.base.raw_bit_field(),
            can_be_i31,
        ))
    }

    #[inline]
    pub unsafe fn AsNonI31(self) -> Self { self.AsCanBeI31(false) }

    #[inline]
    pub unsafe fn heap_type(self) -> HeapType { HeapType { base: self.base.base } }

    #[inline]
    pub unsafe fn to_HeapType(self) -> HeapType { HeapType { base: self.base.base } }

    #[inline]
    pub unsafe fn new(bit_field: u32) -> Self { Self { base: IndependentValueType::new(bit_field) } }
}

// TODO(jkummerow): See how many of these ValueKind-based helpers we can
// replace with ValueType methods.

#[inline]
pub unsafe fn is_reference(kind: ValueKind) -> bool { kind == kRef || kind == kRefNull }

#[inline]
pub unsafe fn value_kind_size_log2(kind: ValueKind) -> i32 {
    let size_log_2 = *(value_kind_size_log2_kValueKindSizeLog2.p() as *const i8).offset(kind as isize) as i32;
    size_log_2
}

pub static value_kind_size_log2_kValueKindSizeLog2: rt::Const<[i8; 13]> =
    rt::Const::new([-1, 2, 3, 2, 3, 4, 0, 1, 1, kTaggedSizeLog2 as i8, kTaggedSizeLog2 as i8, -1, -1]);

#[inline]
pub unsafe fn value_kind_size(kind: ValueKind) -> i32 {
    let size = *(value_kind_size_kElementSize.p() as *const i8).offset(kind as isize) as i32;
    size
}

pub static value_kind_size_kElementSize: rt::Const<[i8; 13]> =
    rt::Const::new([-1, 4, 8, 4, 8, 16, 1, 2, 2, 4, 4, -1, -1]);

#[inline]
pub unsafe fn value_kind_full_size(kind: ValueKind) -> i32 {
    if is_reference(kind) {
        // Uncompressed pointer size.
        return kSystemPointerSize;
    }
    value_kind_size(kind)
}

#[inline]
pub unsafe fn name(kind: ValueKind) -> *const i8 { *(name_kKindName.p() as *const *const i8).offset(kind as isize) }

pub static name_kKindName: rt::Const<[*const i8; 13]> = rt::Const::new([
    c"<void>".as_ptr(),
    c"i32".as_ptr(),
    c"i64".as_ptr(),
    c"f32".as_ptr(),
    c"f64".as_ptr(),
    c"v128".as_ptr(),
    c"i8".as_ptr(),
    c"i16".as_ptr(),
    c"f16".as_ptr(),
    c"ref".as_ptr(),
    c"ref null".as_ptr(),
    c"<top>".as_ptr(),
    c"<bot>".as_ptr(),
]);

#[inline]
pub unsafe fn is_packed(kind: ValueKind) -> bool { kind == kI8 || kind == kI16 || kind == kF16 }

#[inline]
pub unsafe fn unpacked(kind: ValueKind) -> ValueKind {
    if is_packed(kind) { if kind == kF16 { kF32 } else { kI32 } } else { kind }
}

const _: () =
    assert!(size_of::<ValueTypeBase>() <= kUInt32Size as usize, "ValueType is small and can be passed by value");

/// Output operator, useful for DCHECKS and others.
#[inline]
pub unsafe fn op_shl_ValueType(oss: *mut ostream, type_: ValueType) -> *mut ostream {
    rt::temp!(t_1, basic_string<i8>);
    ValueTypeBase::name(t_1.p(), &raw const type_.base);
    ostream::__Cr_op_shl_fn_912af(
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(
                ostream::__Cr_op_shl_fn_912af(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(oss, t_1.live()),
                        c" (raw=0x".as_ptr(),
                    ),
                    Some(hex),
                ),
                type_.base.raw_bit_field(),
            ),
            c")".as_ptr(),
        ),
        Some(dec),
    )
}

/// Precomputed primitive types.
pub const kWasmI32: IndependentValueType = IndependentValueType { base: ValueTypeBase { bit_field_: 11808 } };

pub static kWasmI32_: rt::Const<IndependentValueType> = rt::Const::new(kWasmI32);

pub const kWasmI64: IndependentValueType = IndependentValueType { base: ValueTypeBase { bit_field_: 12320 } };

pub static kWasmI64_: rt::Const<IndependentValueType> = rt::Const::new(kWasmI64);

pub const kWasmF32: IndependentValueType = IndependentValueType { base: ValueTypeBase { bit_field_: 12832 } };

pub static kWasmF32_: rt::Const<IndependentValueType> = rt::Const::new(kWasmF32);

pub const kWasmF64: IndependentValueType = IndependentValueType { base: ValueTypeBase { bit_field_: 13344 } };

pub static kWasmF64_: rt::Const<IndependentValueType> = rt::Const::new(kWasmF64);

pub const kWasmS128: IndependentValueType = IndependentValueType { base: ValueTypeBase { bit_field_: 13856 } };

pub static kWasmS128_: rt::Const<IndependentValueType> = rt::Const::new(kWasmS128);

pub const kWasmI8: IndependentValueType = IndependentValueType { base: ValueTypeBase { bit_field_: 14368 } };

pub const kWasmI16: IndependentValueType = IndependentValueType { base: ValueTypeBase { bit_field_: 14880 } };

pub const kWasmVoid: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 2 } } };

/// The abstract top type (super type of all other types).
pub const kWasmTop: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 518 } } };

pub static kWasmTop_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmTop);

pub const kWasmBottom: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 1026 } } };

pub static kWasmBottom_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmBottom);

/// Established reference-type and wasm-gc proposal shorthands.
pub const kWasmFuncRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 5189 } } };

pub static kWasmFuncRef_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmFuncRef);

pub const kWasmAnyRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 5653 } } };

pub static kWasmAnyRef_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmAnyRef);

pub const kWasmSharedAnyRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 5685 } } };

pub const kWasmExternRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 6149 } } };

pub static kWasmExternRef_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmExternRef);

pub const kWasmSharedExternRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 6181 } } };

pub const kWasmExnRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 6661 } } };

pub static kWasmExnRef_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmExnRef);

pub const kWasmEqRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 8213 } } };

pub static kWasmEqRef_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmEqRef);

pub const kWasmSharedEqRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 8245 } } };

pub static kWasmSharedEqRef_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmSharedEqRef);

pub const kWasmI31Ref: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 4629 } } };

pub static kWasmI31Ref_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmI31Ref);

pub const kWasmRefI31: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 4625 } } };

pub static kWasmRefI31_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmRefI31);

pub const kWasmStructRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 8837 } } };

pub static kWasmStructRef_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmStructRef);

pub const kWasmArrayRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 9413 } } };

pub static kWasmArrayRef_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmArrayRef);

/// Exceptionally, the default waitqueue type is shared, because unshared
/// waitqueues do not exist.
pub const kWasmWaitqueueRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 7717 } } };

pub static kWasmWaitqueueRef_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmWaitqueueRef);

pub const kWasmNullWaitqueueRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 4133 } } };

pub static kWasmNullWaitqueueRef_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmNullWaitqueueRef);

pub const kWasmStringRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 9733 } } };

pub const kWasmRefString: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 9729 } } };

pub const kWasmRefNullExternString: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 1541 } } };

pub static kWasmRefNullExternString_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmRefNullExternString);

pub const kWasmRefExternString: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 1537 } } };

pub static kWasmRefExternString_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmRefExternString);

pub const kWasmRefNullSharedExternString: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 1573 } } };

pub static kWasmRefNullSharedExternString_: rt::Const<IndependentHeapType> =
    rt::Const::new(kWasmRefNullSharedExternString);

pub const kWasmRefSharedExternString: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 1569 } } };

pub static kWasmRefSharedExternString_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmRefSharedExternString);

pub const kWasmStringViewWtf8: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 10241 } } };

pub const kWasmStringViewWtf16: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 10753 } } };

pub const kWasmStringViewIter: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 11265 } } };

pub const kWasmNullRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 4613 } } };

pub static kWasmNullRef_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmNullRef);

pub const kWasmSharedNullRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 4645 } } };

pub const kWasmRefNone: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 4609 } } };

pub static kWasmRefNone_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmRefNone);

pub const kWasmNullExternRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 3077 } } };

pub static kWasmNullExternRef_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmNullExternRef);

pub const kWasmNullExnRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 2565 } } };

pub const kWasmNullFuncRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 3653 } } };

pub static kWasmNullFuncRef_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmNullFuncRef);

pub const kWasmContRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 7429 } } };

pub static kWasmContRef_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmContRef);

pub const kWasmNullContRef: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field_: 2309 } } };

pub static kWasmNullContRef_: rt::Const<IndependentHeapType> = rt::Const::new(kWasmNullContRef);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalSig {
    pub base: Signature<CanonicalValueType>,
    /// These fields are initialized by `Builder::Get()` and never modified
    /// afterwards. We cannot make them `const` for technical reasons (this would
    /// require a `const_cast` which would be UB).
    pub signature_hash_: usize,
    pub index_: CanonicalTypeIndex,
}

impl CanonicalSig {
    #[inline]
    pub unsafe fn new(return_count: usize, parameter_count: usize, reps: *const CanonicalValueType) -> Self {
        Self {
            base: Signature::<CanonicalValueType>::new(return_count, parameter_count, reps),
            signature_hash_: 0,
            index_: rt::room!(CanonicalTypeIndex),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalSig_Builder {
    pub base: SignatureBuilder<CanonicalSig, CanonicalValueType>,
}

impl CanonicalSig_Builder {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, return_count: usize, parameter_count: usize) -> Self {
        Self {
            base: SignatureBuilder::<CanonicalSig, CanonicalValueType>::internal_new_Zone_Zone_ptr_usize_usize_24_022aa(
                zone,
                return_count,
                parameter_count,
            ),
        }
    }
}

impl CanonicalSig {
    #[inline]
    pub unsafe fn signature_hash(this: *const Self) -> usize { (*this).signature_hash_ }

    #[inline]
    pub unsafe fn index(this: *const Self) -> CanonicalTypeIndex { (*this).index_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadType {
    pub val_: LoadType_LoadTypeValue,
}

pub type LoadType_LoadTypeValue = u8;
impl LoadType {
    pub const kI32Load: LoadType_LoadTypeValue = 0;
    pub const kI32Load8S: LoadType_LoadTypeValue = 1;
    pub const kI32Load8U: LoadType_LoadTypeValue = 2;
    pub const kI32Load16S: LoadType_LoadTypeValue = 3;
    pub const kI32Load16U: LoadType_LoadTypeValue = 4;
    pub const kI64Load: LoadType_LoadTypeValue = 5;
    pub const kI64Load8S: LoadType_LoadTypeValue = 6;
    pub const kI64Load8U: LoadType_LoadTypeValue = 7;
    pub const kI64Load16S: LoadType_LoadTypeValue = 8;
    pub const kI64Load16U: LoadType_LoadTypeValue = 9;
    pub const kI64Load32S: LoadType_LoadTypeValue = 10;
    pub const kI64Load32U: LoadType_LoadTypeValue = 11;
    pub const kF32LoadF16: LoadType_LoadTypeValue = 12;
    pub const kF32Load: LoadType_LoadTypeValue = 13;
    pub const kF64Load: LoadType_LoadTypeValue = 14;
    pub const kS128Load: LoadType_LoadTypeValue = 15;

    /// Allow implicit conversion of the enum value to this wrapper.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new(val: LoadType_LoadTypeValue) -> Self { Self { val_: val } }

    #[inline]
    pub unsafe fn value(self) -> LoadType_LoadTypeValue { self.val_ }

    #[inline]
    pub unsafe fn size_log_2(self) -> u8 { *(LoadType_kLoadSizeLog2.p() as *const u8).offset(self.val_ as isize) }

    #[inline]
    pub unsafe fn size(self) -> u8 { *(LoadType_kLoadSize.p() as *const u8).offset(self.val_ as isize) }

    #[inline]
    pub unsafe fn value_type(self) -> ValueType {
        *(LoadType_kValueType.p() as *const ValueType).offset(self.val_ as isize)
    }

    #[inline]
    pub unsafe fn mem_type(self) -> MachineType {
        *(LoadType_kMemType.p() as *const MachineType).offset(self.val_ as isize)
    }

    #[inline]
    pub unsafe fn ForValueKind(kind: ValueKind, is_signed: bool) -> Self {
        match kind {
            kI32 => return Self::new(Self::kI32Load),
            kI64 => return Self::new(Self::kI64Load),
            kF32 => return Self::new(Self::kF32Load),
            kF64 => return Self::new(Self::kF64Load),
            kS128 => return Self::new(Self::kS128Load),
            kI8 => return Self::new(if is_signed { Self::kI32Load8S } else { Self::kI32Load8U }),
            kI16 => return Self::new(if is_signed { Self::kI32Load16S } else { Self::kI32Load16U }),
            kF16 => return Self::new(Self::kF32LoadF16),
            kVoid | kRef | kRefNull | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub static LoadType_kLoadSize: rt::Const<[u8; 16]> = rt::Const::new([4, 1, 1, 2, 2, 8, 1, 1, 2, 2, 4, 4, 2, 4, 8, 16]);

pub static LoadType_kLoadSizeLog2: rt::Const<[u8; 16]> =
    rt::Const::new([2, 0, 0, 1, 1, 3, 0, 0, 1, 1, 2, 2, 1, 2, 3, 4]);

pub static LoadType_kValueType: rt::Const<[ValueType; 16]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
]);

pub static LoadType_kMemType: rt::Const<[MachineType; 16]> = rt::Const::new([
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 },
    MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: 16, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kSimd128, semantic_: machine_semantic::kNone },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreType {
    pub val_: StoreType_StoreTypeValue,
}

pub type StoreType_StoreTypeValue = u8;
impl StoreType {
    pub const kI32Store: StoreType_StoreTypeValue = 0;
    pub const kI32Store8: StoreType_StoreTypeValue = 1;
    pub const kI32Store16: StoreType_StoreTypeValue = 2;
    pub const kI64Store: StoreType_StoreTypeValue = 3;
    pub const kI64Store8: StoreType_StoreTypeValue = 4;
    pub const kI64Store16: StoreType_StoreTypeValue = 5;
    pub const kI64Store32: StoreType_StoreTypeValue = 6;
    pub const kF32StoreF16: StoreType_StoreTypeValue = 7;
    pub const kF32Store: StoreType_StoreTypeValue = 8;
    pub const kF64Store: StoreType_StoreTypeValue = 9;
    pub const kS128Store: StoreType_StoreTypeValue = 10;

    /// Allow implicit conversion of the enum value to this wrapper.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new(val: StoreType_StoreTypeValue) -> Self { Self { val_: val } }

    #[inline]
    pub unsafe fn value(self) -> StoreType_StoreTypeValue { self.val_ }

    #[inline]
    pub unsafe fn size_log_2(self) -> u32 {
        *(StoreType_kStoreSizeLog2.p() as *const u8).offset(self.val_ as isize) as u32
    }

    #[inline]
    pub unsafe fn size(self) -> u32 { 1i32.wrapping_shl(self.size_log_2()) as u32 }

    #[inline]
    pub unsafe fn value_type(self) -> ValueType {
        *(StoreType_kValueType.p() as *const ValueType).offset(self.val_ as isize)
    }

    #[inline]
    pub unsafe fn mem_rep(self) -> MachineRepresentation {
        *(StoreType_kMemRep.p() as *const MachineRepresentation).offset(self.val_ as isize)
    }

    #[inline]
    pub unsafe fn ForValueKind(kind: ValueKind) -> Self {
        match kind {
            kI32 => return Self::new(Self::kI32Store),
            kI64 => return Self::new(Self::kI64Store),
            kF32 => return Self::new(Self::kF32Store),
            kF64 => return Self::new(Self::kF64Store),
            kS128 => return Self::new(Self::kS128Store),
            kI8 => return Self::new(Self::kI32Store8),
            kI16 => return Self::new(Self::kI32Store16),
            kF16 => return Self::new(Self::kF32StoreF16),
            kVoid | kRef | kRefNull | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub static StoreType_kStoreSizeLog2: rt::Const<[u8; 11]> = rt::Const::new([2, 0, 1, 3, 0, 1, 2, 1, 2, 3, 4]);

pub static StoreType_kValueType: rt::Const<[ValueType; 11]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
]);

pub static StoreType_kMemRep: rt::Const<[MachineRepresentation; 11]> = rt::Const::new([
    machine_representation::kWord32,
    machine_representation::kWord8,
    machine_representation::kWord16,
    machine_representation::kWord64,
    machine_representation::kWord8,
    machine_representation::kWord16,
    machine_representation::kWord32,
    machine_representation::kFloat16,
    machine_representation::kFloat32,
    machine_representation::kFloat64,
    machine_representation::kSimd128,
]);
