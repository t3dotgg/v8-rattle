// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/casting.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::copies::src::objects::casting::UncheckedCast_Object_HeapObject;
use crate::src::handles::handles::{DirectHandle, Handle, UncheckedCast, UncheckedCast_128};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, UncheckedCast_172};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::read_only_spaces::ReadOnlyPage;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    CastTraits, CastTraitsImpl_ClearedWeakValue, CastTraitsImpl_Number, CastTraitsImpl_Union_FixedArray_ByteArray,
    CastTraitsImpl_Union_Smi_FixedArray, CastTraits_HeapObject, CastTraits_Object, CastTraits_Smi, Is_BigInt_Object,
    Is_Boolean_Object, Is_FixedArray_Object, Is_HeapNumber_HeapObject, Is_HeapNumber_Object, Is_HeapObject_HeapObject,
    Is_HeapObject_Object, Is_HeapObject_Smi, Is_JSAny_Object, Is_Null_HeapObject, Is_Null_Object, Is_Smi_Object,
    Is_String__HeapObject, Is_String__Object, Is_Symbol_HeapObject, Is_Symbol_Object, Is_TrustedByteArray_Object,
    Is_Undefined_HeapObject, Is_Undefined_Object, UncheckedCast_HeapObject_HeapObject, UncheckedCast_HeapObject_Object,
    UncheckedCast_HeapObject_Smi, UncheckedCast_Object_Object, UncheckedCast_Smi_Smi, internal_CastTraitsImpl_6e083,
    internal_CastTraitsImpl_c3f95, internal_CastTraitsImpl_c5fcf, internal_Is_BasePage_ptr_237_04d71,
    internal_Is_BasePage_ptr_237_089b7, internal_Is_BasePage_ptr_237_4429b, internal_Is_BasePage_ptr_237_4530b,
    internal_Is_BasePage_ref_222_0b559, internal_Is_BasePage_ref_222_2ddc9, internal_Is_BasePage_ref_222_83bb5,
    internal_Is_BasePage_ref_222_8c2e7, internal_Is_BasePage_ref_227_3a6e3, internal_Is_BasePage_ref_227_64c2d,
    internal_Is_BasePage_ref_227_6d2e5, internal_Is_BasePage_ref_227_b7f29, internal_Is_T_202_22d3d,
    internal_Is_T_202_3d653, internal_Is_T_202_4e93d, internal_Is_T_202_51d3d, internal_Is_T_202_5c1a5,
    internal_Is_T_202_67b8d, internal_Is_T_202_7a517, internal_Is_T_202_8f3e1, internal_Is_T_202_905e7,
    internal_Is_T_202_98d49, internal_Is_T_202_aa0d9, internal_Is_T_202_d0317, internal_Is_T_202_d31bb,
    internal_Is_T_202_d4289, internal_Is_T_202_e23b9, internal_Is_T_202_e5513, internal_Is_T_202_e82f9,
    internal_Is_T_202_f305f, internal_Is_T_202_fc17d, internal_Is_T_202_fcde9,
    internal_Is_Tagged_ClearedWeakValue_202_846eb, internal_NullOrIs_BasePage_ptr_356_7a8f5,
    internal_NullOrIs_BasePage_ptr_356_94d3b, internal_NullOrIs_BasePage_ptr_356_ae57f,
    internal_NullOrIs_BasePage_ptr_356_cbac3, internal_NullOrIs_BasePage_ref_352_16bcd,
    internal_NullOrIs_BasePage_ref_352_76d3d, internal_NullOrIs_BasePage_ref_352_d2701, internal_NullOrIs_T_329_08fcd,
    internal_NullOrIs_T_329_969ff, internal_NullOrIs_T_329_bcaef, internal_NullOrIs_Tagged_ClearedWeakValue_329_d39cb,
    internal_UncheckedCast_T_244_2c27b, internal_UncheckedCast_T_244_2e9d3, internal_UncheckedCast_T_244_36835,
    internal_UncheckedCast_T_244_3f9b3, internal_UncheckedCast_T_244_43efd, internal_UncheckedCast_T_244_45601,
    internal_UncheckedCast_T_244_4cac1, internal_UncheckedCast_T_244_53fdb, internal_UncheckedCast_T_244_581f7,
    internal_UncheckedCast_T_244_5d641, internal_UncheckedCast_T_244_64927, internal_UncheckedCast_T_244_7bf55,
    internal_UncheckedCast_T_244_93bb3, internal_UncheckedCast_T_244_9502f, internal_UncheckedCast_T_244_a746d,
    internal_UncheckedCast_T_244_b508f, internal_UncheckedCast_T_244_bf3e3, internal_UncheckedCast_T_244_e8fe1,
    internal_UncheckedCast_T_244_f51f7, internal_UncheckedCast_Tagged_ClearedWeakValue_244_0b6e9,
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_163bd, internal_UncheckedCast_Tagged_HeapObject_244_7da1b,
    internal_UncheckedCast_Tagged_HeapObject_244_c5a15, internal_UncheckedCast_Tagged_HeapObject_244_eea31,
    internal_UncheckedCast_Tagged_HeapObject_244_f03b9, internal_UncheckedCast_Tagged_HeapObject_244_f6b67,
    internal_UncheckedCast_Tagged_Object_244_56155, internal_UncheckedCast_Tagged_Object_244_822fb,
    internal_UncheckedCast_Tagged_Object_244_8da91, internal_UncheckedCast_Tagged_Object_244_cfdf5,
    internal_UncheckedCast_Tagged_Object_244_d91a7, internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2abf1,
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2b889,
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_6e633,
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_d7d99,
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_ead9b, internal_UncheckedCast_Tagged_Smi_244_27123,
    internal_UncheckedCast_Tagged_Smi_244_3bf1d, internal_UncheckedCast_Tagged_Smi_244_3e463,
    internal_UncheckedCast_Tagged_Smi_244_56211, internal_UncheckedCast_Tagged_Smi_244_fd9d3,
    internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_b5aa3,
    internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_d768f,
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_2c159, internal_UncheckedCast_Tagged_Weak_HeapObject_244_440ef,
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_4b2d1, internal_UncheckedCast_Tagged_Weak_HeapObject_244_6901f,
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_91ea7, internal_UncheckedCast_Tagged_Weak_HeapObject_244_c2bbd,
};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    CastTraits_ByteArray, CastTraits_FixedArray, CastTraits_HeapNumber, CastTraits_String_, CastTraits_Symbol,
    HeapObject,
};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_regexp::{IrRegExpData, RegExpData};
use crate::src::objects::map::Map;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{
    CastTraits_AllocationSite, CastTraits_BigInt, CastTraits_Boolean, CastTraits_FieldType, CastTraits_JSReceiver,
    CastTraits_TrustedByteArray, Object,
};
use crate::src::objects::oddball::{Boolean, CastTraits_Null, CastTraits_Undefined, Null, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    MakeStrong, ReadOnly, Tagged_5b2e, Tagged_6c12, Tagged_ClearedWeakValue, Tagged_HeapObject,
    Tagged_HeapObjectReference, Tagged_MaybeObject, Tagged_Number, Tagged_Object, Tagged_ReadOnly_ByteArray,
    Tagged_ReadOnly_FixedArray, Tagged_ReadOnly_HeapObject, Tagged_Smi, Tagged_Union_FixedArray_ByteArray,
    Tagged_Union_FixedArray_Weak_ByteArray, Tagged_Union_FixedArray_Weak_FixedArray, Tagged_Union_Smi_FixedArray,
    Tagged_Union_Smi_Map_Weak_Map, Tagged_Union_Smi_Weak_FixedArray, Tagged_Union_Weak_FixedArray_ByteArray,
    Tagged_Weak_HeapObject, Weak, internal_Tagged_351e1, internal_Tagged_91371, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{
    HeapObjectReference, JSAny, JSPrimitive, MaybeObject, Union_2cbb, Union_FixedArray_Weak_ByteArray,
    Union_FixedArray_Weak_FixedArray, Union_ReadOnly_FixedArray_ByteArray, Union_Smi_Map_Weak_Map,
    Union_Smi_ReadOnly_FixedArray, Union_Smi_Weak_FixedArray, Union_Weak_FixedArray_ByteArray,
    Union_Weak_FixedArray_Weak_ByteArray, internal_Union_e13b5,
};
use crate::src::sandbox::sandbox::OutsideSandbox;
use crate::test_::unittests::copies::src::handles::handles::{
    Is_TrustedByteArray_TrustedObject, Is_TrustedByteArray_TrustedObject_DirectHandle_TrustedObject,
};
use crate::test_::unittests::copies::src::objects::tagged::{MakeStrong_Weak_HeapObject, MakeStrong_b80c};

impl internal_CastTraitsImpl_c3f95<AllocationSite> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_f1f47(value: Tagged_HeapObject) -> bool {
        CastTraits_AllocationSite::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<BigInt> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_02f89(value: Tagged_HeapObject) -> bool {
        CastTraits_BigInt::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_f9304(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits_BigInt::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_eb297(value: Tagged_Smi) -> bool {
        CastTraits_BigInt::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_b2e0e(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_BigInt::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_4581a(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_BigInt::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_f9885(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        CastTraits_BigInt::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_53d77(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_BigInt::AllowFrom(internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_705c5(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_BigInt::AllowFrom(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
                value,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_9cfb7(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_BigInt::AllowFrom_Tagged_HeapObject(UncheckedCast_HeapObject_Weak_HeapObject(value))
    }
}

impl internal_CastTraitsImpl_c3f95<Boolean> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_4a771(value: Tagged_HeapObject) -> bool {
        CastTraits_Boolean::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_3318c(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits_Boolean::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_c3d56(value: Tagged_Smi) -> bool {
        CastTraits_Boolean::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_dbf08(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Boolean::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_6e776(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Boolean::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(
            value,
        ))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_a9d31(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        CastTraits_Boolean::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_c634f(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Boolean::AllowFrom(internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_f1e95(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Boolean::AllowFrom(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
                value,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_5c0eb(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Boolean::AllowFrom_Tagged_HeapObject(UncheckedCast_HeapObject_Weak_HeapObject(value))
    }
}

impl internal_CastTraitsImpl_c3f95<ByteArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_fefad(value: Tagged_HeapObject) -> bool {
        CastTraits_ByteArray::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_ff2fd(value: Tagged_Object) -> bool {
        CastTraits_ByteArray::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_9168e(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits_ByteArray::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_62ca5(value: Tagged_Smi) -> bool {
        CastTraits_ByteArray::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_4d19c(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_ByteArray::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_ef333(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_ByteArray::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(
            value,
        ))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_e8d75(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        CastTraits_ByteArray::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_b6c0c(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_ByteArray::AllowFrom(internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_b86a0(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_ByteArray::AllowFrom(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
                value,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_e4ba1(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_ByteArray::AllowFrom_Tagged_HeapObject(UncheckedCast_HeapObject_Weak_HeapObject(value))
    }
}

impl internal_CastTraitsImpl_c3f95<FieldType> {
    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_b82d7(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_FieldType::AllowFrom(internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value))
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_Map_Weak_Map(value: Tagged_Union_Smi_Map_Weak_Map) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_FieldType::AllowFrom(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Map_Weak_Map, internal_Union_e13b5<Smi, Map>>(value).base,
        )
    }
}

impl internal_CastTraitsImpl_c3f95<FixedArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_9b536(value: Tagged_HeapObject) -> bool {
        CastTraits_FixedArray::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_7ab7c(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits_FixedArray::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_e348b(value: Tagged_Smi) -> bool {
        CastTraits_FixedArray::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_bcf9e(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_FixedArray::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_780bb(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_FixedArray::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(
            value,
        ))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_417cd(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        CastTraits_FixedArray::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_83bc4(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_FixedArray::AllowFrom(internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_92793(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_FixedArray::AllowFrom(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
                value,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_9a62d(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_FixedArray::AllowFrom_Tagged_HeapObject(UncheckedCast_HeapObject_Weak_HeapObject(value))
    }
}

impl internal_CastTraitsImpl_c3f95<HeapNumber> {
    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_9f1f5(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits_HeapNumber::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_66312(value: Tagged_Smi) -> bool {
        CastTraits_HeapNumber::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_0782d(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_HeapNumber::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_3a1ea(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_HeapNumber::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(
            value,
        ))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_0998c(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_HeapNumber::AllowFrom(internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_e38c3(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_HeapNumber::AllowFrom(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
                value,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_b1a93(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_HeapNumber::AllowFrom_Tagged_HeapObject(UncheckedCast_HeapObject_Weak_HeapObject(value))
    }
}

impl internal_CastTraitsImpl_c3f95<HeapObject> {
    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_dc016(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_4888f(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_19bc1(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(
            value,
        ))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_6e888(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_HeapObject::AllowFrom(internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_a5514(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_HeapObject::AllowFrom(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
                value,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_f78c5(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(UncheckedCast_HeapObject_Weak_HeapObject(value))
    }
}

impl internal_CastTraitsImpl_c3f95<JSReceiver> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_43fad(value: Tagged_HeapObject) -> bool {
        CastTraits_JSReceiver::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_46f7f(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits_JSReceiver::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_67a54(value: Tagged_Smi) -> bool {
        CastTraits_JSReceiver::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_a9796(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_JSReceiver::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_759ec(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_JSReceiver::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(
            value,
        ))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_ecf2f(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_JSReceiver::AllowFrom(internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_d86be(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_JSReceiver::AllowFrom(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
                value,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_fc96f(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_JSReceiver::AllowFrom_Tagged_HeapObject(UncheckedCast_HeapObject_Weak_HeapObject(value))
    }
}

impl internal_CastTraitsImpl_c3f95<Null> {
    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_ec80f(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits_Null::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_9e71b(value: Tagged_Smi) -> bool {
        CastTraits_Null::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_df538(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Null::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_a6688(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Null::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_11ffb(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        CastTraits_Null::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_5390f(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Null::AllowFrom(internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_a2026(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Null::AllowFrom(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
                value,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_1f784(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Null::AllowFrom_Tagged_HeapObject(UncheckedCast_HeapObject_Weak_HeapObject(value))
    }
}

impl internal_CastTraitsImpl_c3f95<Object> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_63a7f(value: Tagged_HeapObject) -> bool {
        CastTraits_Object::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_e7e9c(value: Tagged_Object) -> bool {
        CastTraits_Object::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_2d4f4(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits_Object::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_86137(value: Tagged_Smi) -> bool {
        CastTraits_Object::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_a0505(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Object::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(
            internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value).base.base,
        ))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_de8ef(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Object::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(
            internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(value).base,
        ))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_623dc(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        CastTraits_Object::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_60cb5(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Object::AllowFrom(internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_33772(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Object::AllowFrom(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
                value,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_f6f6b(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Object::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(
            UncheckedCast_HeapObject_Weak_HeapObject(value).base,
        ))
    }
}

impl internal_CastTraitsImpl_c3f95<ReadOnly<ByteArray>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_63e9a(value: Tagged_HeapObject) -> bool {
        CastTraits::<ReadOnly<ByteArray>>::internal_AllowFrom_Tagged_HeapObject_d039b(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_af776(value: Tagged_Object) -> bool {
        CastTraits::<ReadOnly<ByteArray>>::internal_AllowFrom_Tagged_Object_2124e(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_0ffc7(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits::<ReadOnly<ByteArray>>::internal_AllowFrom_Tagged_HeapObject_d039b(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_483c1(value: Tagged_Smi) -> bool {
        CastTraits::<ReadOnly<ByteArray>>::internal_AllowFrom_Tagged_Object_2124e(
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_ce59d(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<ByteArray>>::internal_AllowFrom_Tagged_HeapObject_d039b(
            internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_cd0d5(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<ByteArray>>::internal_AllowFrom_Tagged_HeapObject_d039b(
            internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(value),
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_58a76(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        CastTraits::<ReadOnly<ByteArray>>::internal_AllowFrom_Tagged_Object_2124e(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_29c58(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<ByteArray>>::internal_AllowFrom_Tagged_Object_2124e(internal_UncheckedCast_T_244_93bb3::<
            MaybeObject,
        >(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_29b63(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<ByteArray>>::internal_AllowFrom_Tagged_Object_2124e(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
                value,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_492d5(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<ByteArray>>::internal_AllowFrom_Tagged_HeapObject_d039b(
            UncheckedCast_HeapObject_Weak_HeapObject(value),
        )
    }
}

impl internal_CastTraitsImpl_c3f95<ReadOnly<FixedArray>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_5428f(value: Tagged_HeapObject) -> bool {
        CastTraits::<ReadOnly<FixedArray>>::internal_AllowFrom_Tagged_HeapObject_24d74(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_c69c1(value: Tagged_Object) -> bool {
        CastTraits::<ReadOnly<FixedArray>>::internal_AllowFrom_Tagged_Object_1dc2d(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_a2a2e(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits::<ReadOnly<FixedArray>>::internal_AllowFrom_Tagged_HeapObject_24d74(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_e3244(value: Tagged_Smi) -> bool {
        CastTraits::<ReadOnly<FixedArray>>::internal_AllowFrom_Tagged_Object_1dc2d(
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_7e4f3(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<FixedArray>>::internal_AllowFrom_Tagged_HeapObject_24d74(
            internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_3093e(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<FixedArray>>::internal_AllowFrom_Tagged_HeapObject_24d74(
            internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(value),
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_02bfb(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        CastTraits::<ReadOnly<FixedArray>>::internal_AllowFrom_Tagged_Object_1dc2d(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_406da(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<FixedArray>>::internal_AllowFrom_Tagged_Object_1dc2d(
            internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value),
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_9376c(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<FixedArray>>::internal_AllowFrom_Tagged_Object_1dc2d(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
                value,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_12a1c(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<FixedArray>>::internal_AllowFrom_Tagged_HeapObject_24d74(
            UncheckedCast_HeapObject_Weak_HeapObject(value),
        )
    }
}

impl internal_CastTraitsImpl_c3f95<ReadOnly<HeapObject>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_b2f72(value: Tagged_HeapObject) -> bool {
        CastTraits::<ReadOnly<HeapObject>>::internal_AllowFrom_Tagged_HeapObject_b1059(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_f03df(value: Tagged_Object) -> bool {
        CastTraits::<ReadOnly<HeapObject>>::internal_AllowFrom_Tagged_Object_94f9f(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_8c410(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits::<ReadOnly<HeapObject>>::internal_AllowFrom_Tagged_HeapObject_b1059(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_65f44(value: Tagged_Smi) -> bool {
        CastTraits::<ReadOnly<HeapObject>>::internal_AllowFrom_Tagged_Object_94f9f(
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_eb0a0(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<HeapObject>>::internal_AllowFrom_Tagged_HeapObject_b1059(
            internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_3dc21(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<HeapObject>>::internal_AllowFrom_Tagged_HeapObject_b1059(
            internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(value),
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_e6eab(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        CastTraits::<ReadOnly<HeapObject>>::internal_AllowFrom_Tagged_Object_94f9f(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_79cb3(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<HeapObject>>::internal_AllowFrom_Tagged_Object_94f9f(
            internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value),
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_29a7c(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<HeapObject>>::internal_AllowFrom_Tagged_Object_94f9f(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
                value,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_d91f3(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<HeapObject>>::internal_AllowFrom_Tagged_HeapObject_b1059(
            UncheckedCast_HeapObject_Weak_HeapObject(value),
        )
    }
}

impl internal_CastTraitsImpl_c3f95<Smi> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_a1ab0(value: Tagged_HeapObject) -> bool {
        CastTraits_Smi::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_ec797(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits_Smi::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_25797(value: Tagged_Smi) -> bool {
        CastTraits_Smi::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_36fd4(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        // A weak-tagged word is never Smi-tagged, so no strength check needed.
        value.IsSmi()
    }
}

impl internal_CastTraitsImpl_c3f95<String_> {
    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_6404b(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits_String_::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_e3d76(value: Tagged_Smi) -> bool {
        CastTraits_String_::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_c1e23(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_String_::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_4b3bd(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_String_::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(
            value,
        ))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_e259d(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        CastTraits_String_::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_be4df(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_String_::AllowFrom(internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_5dd8f(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_String_::AllowFrom(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
                value,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_1e87d(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_String_::AllowFrom_Tagged_HeapObject(UncheckedCast_HeapObject_Weak_HeapObject(value))
    }
}

impl internal_CastTraitsImpl_c3f95<Symbol> {
    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_361c9(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits_Symbol::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_f0688(value: Tagged_Smi) -> bool {
        CastTraits_Symbol::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_6b79a(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Symbol::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_77e94(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Symbol::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_4ca91(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        CastTraits_Symbol::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_7c3bc(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Symbol::AllowFrom(internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_743cc(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Symbol::AllowFrom(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
                value,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_dee9a(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Symbol::AllowFrom_Tagged_HeapObject(UncheckedCast_HeapObject_Weak_HeapObject(value))
    }
}

impl internal_CastTraitsImpl_c3f95<TrustedByteArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_61425(value: Tagged_HeapObject) -> bool {
        CastTraits_TrustedByteArray::AllowFrom_Tagged_HeapObject(value)
    }
}

impl internal_CastTraitsImpl_c3f95<Undefined> {
    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_dbbeb(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        CastTraits_Undefined::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_d984e(value: Tagged_Smi) -> bool {
        CastTraits_Undefined::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_e7bfb(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Undefined::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_cd2ca(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Undefined::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(
            value,
        ))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_eea6c(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        CastTraits_Undefined::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_64d07(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Undefined::AllowFrom(internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_a612a(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Undefined::AllowFrom(
            internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
                value,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_e9149(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Undefined::AllowFrom_Tagged_HeapObject(UncheckedCast_HeapObject_Weak_HeapObject(value))
    }
}

/// `Is<T>(value)` checks membership in T, including reference strength.
#[inline]
pub unsafe fn Is_AllocationSite_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<AllocationSite>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_f1f47(value)
}

#[inline]
pub unsafe fn Is_BigInt_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<BigInt>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_02f89(value)
}

#[inline]
pub unsafe fn Is_BigInt_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<BigInt>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_f9304(
        value,
    )
}

#[inline]
pub unsafe fn Is_BigInt_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<BigInt>::internal_AllowFrom_Smi_Tagged_Smi_166_eb297(value)
}

#[inline]
pub unsafe fn Is_BigInt_2e58(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<BigInt>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_b2e0e(value)
}

#[inline]
pub unsafe fn Is_BigInt_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_c3f95::<BigInt>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_4581a(
        value,
    )
}

#[inline]
pub unsafe fn Is_BigInt_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<BigInt>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_f9885(value)
}

#[inline]
pub unsafe fn Is_BigInt_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<BigInt>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_53d77(value)
}

#[inline]
pub unsafe fn Is_BigInt_Union_Smi_Weak_FixedArray(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<BigInt>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_705c5(value)
}

#[inline]
pub unsafe fn Is_BigInt_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<BigInt>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_9cfb7(value)
}

#[inline]
pub unsafe fn Is_Boolean_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Boolean>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_4a771(value)
}

#[inline]
pub unsafe fn Is_Boolean_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Boolean>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_3318c(value)
}

#[inline]
pub unsafe fn Is_Boolean_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<Boolean>::internal_AllowFrom_Smi_Tagged_Smi_166_c3d56(value)
}

#[inline]
pub unsafe fn Is_Boolean_7309(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<Boolean>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_dbf08(value)
}

#[inline]
pub unsafe fn Is_Boolean_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_c3f95::<Boolean>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_6e776(value)
}

#[inline]
pub unsafe fn Is_Boolean_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<Boolean>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_a9d31(value)
}

#[inline]
pub unsafe fn Is_Boolean_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Boolean>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_c634f(value)
}

#[inline]
pub unsafe fn Is_Boolean_4a89(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<Boolean>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_f1e95(value)
}

#[inline]
pub unsafe fn Is_Boolean_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Boolean>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_5c0eb(value)
}

#[inline]
pub unsafe fn Is_ByteArray_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ByteArray>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_fefad(value)
}

#[inline]
pub unsafe fn Is_ByteArray_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<ByteArray>::internal_AllowFrom_Object_Tagged_Object_166_ff2fd(value)
}

#[inline]
pub unsafe fn Is_ByteArray_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ByteArray>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_9168e(value)
}

#[inline]
pub unsafe fn Is_ByteArray_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<ByteArray>::internal_AllowFrom_Smi_Tagged_Smi_166_62ca5(value)
}

#[inline]
pub unsafe fn Is_ByteArray_679b(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<ByteArray>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_4d19c(value)
}

#[inline]
pub unsafe fn Is_ByteArray_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_c3f95::<ByteArray>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_ef333(value)
}

#[inline]
pub unsafe fn Is_ByteArray_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<ByteArray>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_e8d75(value)
}

#[inline]
pub unsafe fn Is_ByteArray_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ByteArray>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_b6c0c(value)
}

#[inline]
pub unsafe fn Is_ByteArray_168a(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<ByteArray>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_b86a0(value)
}

#[inline]
pub unsafe fn Is_ByteArray_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ByteArray>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_e4ba1(
        value,
    )
}

#[inline]
pub unsafe fn Is_ClearedWeakValue_718e(value: Tagged_ClearedWeakValue) -> bool {
    CastTraitsImpl_ClearedWeakValue::AllowFrom_ClearedWeakValue(value)
}

#[inline]
pub unsafe fn Is_ClearedWeakValue_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_ClearedWeakValue::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_ClearedWeakValue_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_ClearedWeakValue::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_ClearedWeakValue_1295(value: Tagged_ReadOnly_HeapObject) -> bool {
    CastTraitsImpl_ClearedWeakValue::AllowFrom_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn Is_ClearedWeakValue_Smi(value: Tagged_Smi) -> bool {
    CastTraitsImpl_ClearedWeakValue::AllowFrom_Smi(value)
}

#[inline]
pub unsafe fn Is_ClearedWeakValue_fc88(value: Tagged_Union_Smi_FixedArray) -> bool {
    CastTraitsImpl_ClearedWeakValue::AllowFrom_Union_Smi_FixedArray(value)
}

#[inline]
pub unsafe fn Is_ClearedWeakValue_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    CastTraitsImpl_ClearedWeakValue::AllowFrom_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn Is_FieldType_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<FieldType>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_b82d7(value)
}

#[inline]
pub unsafe fn Is_FieldType_Union_Smi_Map_Weak_Map(value: Tagged_Union_Smi_Map_Weak_Map) -> bool {
    internal_CastTraitsImpl_c3f95::<FieldType>::AllowFrom_Union_Smi_Map_Weak_Map(value)
}

#[inline]
pub unsafe fn Is_FixedArray_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<FixedArray>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_9b536(value)
}

#[inline]
pub unsafe fn Is_FixedArray_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<FixedArray>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_7ab7c(value)
}

#[inline]
pub unsafe fn Is_FixedArray_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<FixedArray>::internal_AllowFrom_Smi_Tagged_Smi_166_e348b(value)
}

#[inline]
pub unsafe fn Is_FixedArray_1b5a(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<FixedArray>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_bcf9e(value)
}

#[inline]
pub unsafe fn Is_FixedArray_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_c3f95::<FixedArray>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_780bb(value)
}

#[inline]
pub unsafe fn Is_FixedArray_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<FixedArray>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_417cd(value)
}

#[inline]
pub unsafe fn Is_FixedArray_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<FixedArray>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_83bc4(value)
}

#[inline]
pub unsafe fn Is_FixedArray_7554(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<FixedArray>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_92793(value)
}

#[inline]
pub unsafe fn Is_FixedArray_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<FixedArray>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_9a62d(
        value,
    )
}

#[inline]
pub unsafe fn Is_HeapNumber_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapNumber>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_9f1f5(value)
}

#[inline]
pub unsafe fn Is_HeapNumber_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapNumber>::internal_AllowFrom_Smi_Tagged_Smi_166_66312(value)
}

#[inline]
pub unsafe fn Is_HeapNumber_bfde(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapNumber>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_0782d(value)
}

#[inline]
pub unsafe fn Is_HeapNumber_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapNumber>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_3a1ea(value)
}

#[inline]
pub unsafe fn Is_HeapNumber_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapNumber>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_0998c(value)
}

#[inline]
pub unsafe fn Is_HeapNumber_c240(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapNumber>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_e38c3(value)
}

#[inline]
pub unsafe fn Is_HeapNumber_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapNumber>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_b1a93(
        value,
    )
}

#[inline]
pub unsafe fn Is_HeapObject_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_dc016(value)
}

#[inline]
pub unsafe fn Is_HeapObject_fb03(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_4888f(value)
}

#[inline]
pub unsafe fn Is_HeapObject_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_19bc1(value)
}

#[inline]
pub unsafe fn Is_HeapObject_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_6e888(value)
}

#[inline]
pub unsafe fn Is_HeapObject_2835(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_a5514(value)
}

#[inline]
pub unsafe fn Is_HeapObject_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_f78c5(
        value,
    )
}

#[inline]
pub unsafe fn Is_JSReceiver_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSReceiver>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_43fad(value)
}

#[inline]
pub unsafe fn Is_JSReceiver_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSReceiver>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_46f7f(value)
}

#[inline]
pub unsafe fn Is_JSReceiver_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<JSReceiver>::internal_AllowFrom_Smi_Tagged_Smi_166_67a54(value)
}

#[inline]
pub unsafe fn Is_JSReceiver_1dc9(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<JSReceiver>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_a9796(value)
}

#[inline]
pub unsafe fn Is_JSReceiver_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_c3f95::<JSReceiver>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_759ec(value)
}

#[inline]
pub unsafe fn Is_JSReceiver_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSReceiver>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_ecf2f(value)
}

#[inline]
pub unsafe fn Is_JSReceiver_cbd0(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<JSReceiver>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_d86be(value)
}

#[inline]
pub unsafe fn Is_JSReceiver_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSReceiver>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_fc96f(
        value,
    )
}

#[inline]
pub unsafe fn Is_Null_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Null>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_ec80f(
        value,
    )
}

#[inline]
pub unsafe fn Is_Null_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<Null>::internal_AllowFrom_Smi_Tagged_Smi_166_9e71b(value)
}

#[inline]
pub unsafe fn Is_Null_6b92(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<Null>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_df538(value)
}

#[inline]
pub unsafe fn Is_Null_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_c3f95::<Null>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_a6688(
        value,
    )
}

#[inline]
pub unsafe fn Is_Null_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<Null>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_11ffb(
        value,
    )
}

#[inline]
pub unsafe fn Is_Null_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Null>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_5390f(value)
}

#[inline]
pub unsafe fn Is_Null_Union_Smi_Weak_FixedArray(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<Null>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_a2026(value)
}

#[inline]
pub unsafe fn Is_Null_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Null>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_1f784(value)
}

#[inline]
pub unsafe fn Is_Object_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Object>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_63a7f(value)
}

#[inline]
pub unsafe fn Is_Object_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<Object>::internal_AllowFrom_Object_Tagged_Object_166_e7e9c(value)
}

#[inline]
pub unsafe fn Is_Object_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Object>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_2d4f4(
        value,
    )
}

#[inline]
pub unsafe fn Is_Object_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<Object>::internal_AllowFrom_Smi_Tagged_Smi_166_86137(value)
}

#[inline]
pub unsafe fn Is_Object_3585(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<Object>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_a0505(value)
}

#[inline]
pub unsafe fn Is_Object_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_c3f95::<Object>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_de8ef(
        value,
    )
}

#[inline]
pub unsafe fn Is_Object_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<Object>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_623dc(value)
}

#[inline]
pub unsafe fn Is_Object_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Object>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_60cb5(value)
}

#[inline]
pub unsafe fn Is_Object_Union_Smi_Weak_FixedArray(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<Object>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_33772(value)
}

#[inline]
pub unsafe fn Is_Object_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Object>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_f6f6b(value)
}

#[inline]
pub unsafe fn Is_ReadOnly_ByteArray_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<ByteArray>>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_63e9a(
        value,
    )
}

#[inline]
pub unsafe fn Is_ReadOnly_ByteArray_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<ByteArray>>::internal_AllowFrom_Object_Tagged_Object_166_af776(value)
}

#[inline]
pub unsafe fn Is_d13d(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<ByteArray>>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_0ffc7(value)
}

#[inline]
pub unsafe fn Is_ReadOnly_ByteArray_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<ByteArray>>::internal_AllowFrom_Smi_Tagged_Smi_166_483c1(value)
}

#[inline]
pub unsafe fn Is_6598(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<ByteArray>>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_ce59d(value)
}

#[inline]
pub unsafe fn Is_fb11(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<ByteArray>>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_cd0d5(value)
}

#[inline]
pub unsafe fn Is_cceb(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<ByteArray>>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_58a76(value)
}

#[inline]
pub unsafe fn Is_ReadOnly_ByteArray_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<ByteArray>>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_29c58(
        value,
    )
}

#[inline]
pub unsafe fn Is_d997(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<ByteArray>>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_29b63(value)
}

#[inline]
pub unsafe fn Is_d76c(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<ByteArray>>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_492d5(value)
}

#[inline]
pub unsafe fn Is_ReadOnly_FixedArray_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<FixedArray>>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_5428f(
        value,
    )
}

#[inline]
pub unsafe fn Is_ReadOnly_FixedArray_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<FixedArray>>::internal_AllowFrom_Object_Tagged_Object_166_c69c1(value)
}

#[inline]
pub unsafe fn Is_4725(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<FixedArray>>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_a2a2e(value)
}

#[inline]
pub unsafe fn Is_ReadOnly_FixedArray_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<FixedArray>>::internal_AllowFrom_Smi_Tagged_Smi_166_e3244(value)
}

#[inline]
pub unsafe fn Is_701d(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<FixedArray>>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_7e4f3(value)
}

#[inline]
pub unsafe fn Is_a4db(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<FixedArray>>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_3093e(value)
}

#[inline]
pub unsafe fn Is_0d47(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<FixedArray>>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_02bfb(value)
}

#[inline]
pub unsafe fn Is_ReadOnly_FixedArray_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<FixedArray>>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_406da(
        value,
    )
}

#[inline]
pub unsafe fn Is_ff08(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<FixedArray>>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_9376c(value)
}

#[inline]
pub unsafe fn Is_fbd9(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<FixedArray>>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_12a1c(value)
}

#[inline]
pub unsafe fn Is_ReadOnly_HeapObject_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<HeapObject>>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_b2f72(
        value,
    )
}

#[inline]
pub unsafe fn Is_ReadOnly_HeapObject_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<HeapObject>>::internal_AllowFrom_Object_Tagged_Object_166_f03df(value)
}

#[inline]
pub unsafe fn Is_c248(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<HeapObject>>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_8c410(value)
}

#[inline]
pub unsafe fn Is_ReadOnly_HeapObject_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<HeapObject>>::internal_AllowFrom_Smi_Tagged_Smi_166_65f44(value)
}

#[inline]
pub unsafe fn Is_3b6d(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<HeapObject>>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_eb0a0(value)
}

#[inline]
pub unsafe fn Is_57f8(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<HeapObject>>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_3dc21(value)
}

#[inline]
pub unsafe fn Is_4233(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<HeapObject>>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_e6eab(value)
}

#[inline]
pub unsafe fn Is_ReadOnly_HeapObject_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<HeapObject>>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_79cb3(
        value,
    )
}

#[inline]
pub unsafe fn Is_2bcc(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<HeapObject>>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_29a7c(value)
}

#[inline]
pub unsafe fn Is_0832(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<HeapObject>>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_d91f3(value)
}

#[inline]
pub unsafe fn Is_Smi_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Smi>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_a1ab0(value)
}

#[inline]
pub unsafe fn Is_Smi_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Smi>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_ec797(
        value,
    )
}

#[inline]
pub unsafe fn Is_Smi_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<Smi>::internal_AllowFrom_Smi_Tagged_Smi_166_25797(value)
}

#[inline]
pub unsafe fn Is_Smi_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Smi>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_36fd4(value)
}

#[inline]
pub unsafe fn Is_String__ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<String_>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_6404b(value)
}

#[inline]
pub unsafe fn Is_String__Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<String_>::internal_AllowFrom_Smi_Tagged_Smi_166_e3d76(value)
}

#[inline]
pub unsafe fn Is_String__cd38(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<String_>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_c1e23(value)
}

#[inline]
pub unsafe fn Is_String__HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_c3f95::<String_>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_4b3bd(value)
}

#[inline]
pub unsafe fn Is_String__Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<String_>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_e259d(value)
}

#[inline]
pub unsafe fn Is_String__MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<String_>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_be4df(value)
}

#[inline]
pub unsafe fn Is_String__9621(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<String_>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_5dd8f(value)
}

#[inline]
pub unsafe fn Is_String__Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<String_>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_1e87d(value)
}

#[inline]
pub unsafe fn Is_Symbol_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Symbol>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_361c9(
        value,
    )
}

#[inline]
pub unsafe fn Is_Symbol_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<Symbol>::internal_AllowFrom_Smi_Tagged_Smi_166_f0688(value)
}

#[inline]
pub unsafe fn Is_Symbol_6d18(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<Symbol>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_6b79a(value)
}

#[inline]
pub unsafe fn Is_Symbol_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_c3f95::<Symbol>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_77e94(
        value,
    )
}

#[inline]
pub unsafe fn Is_Symbol_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<Symbol>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_4ca91(value)
}

#[inline]
pub unsafe fn Is_Symbol_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Symbol>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_7c3bc(value)
}

#[inline]
pub unsafe fn Is_Symbol_Union_Smi_Weak_FixedArray(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<Symbol>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_743cc(value)
}

#[inline]
pub unsafe fn Is_Symbol_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Symbol>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_dee9a(value)
}

#[inline]
pub unsafe fn Is_TrustedByteArray_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<TrustedByteArray>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_61425(value)
}

#[inline]
pub unsafe fn Is_Undefined_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Undefined>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_166_dbbeb(value)
}

#[inline]
pub unsafe fn Is_Undefined_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<Undefined>::internal_AllowFrom_Smi_Tagged_Smi_166_d984e(value)
}

#[inline]
pub unsafe fn Is_Undefined_a9ff(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<Undefined>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_166_e7bfb(value)
}

#[inline]
pub unsafe fn Is_Undefined_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_c3f95::<Undefined>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_166_cd2ca(value)
}

#[inline]
pub unsafe fn Is_Undefined_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<Undefined>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_166_eea6c(value)
}

#[inline]
pub unsafe fn Is_Undefined_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Undefined>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_166_64d07(value)
}

#[inline]
pub unsafe fn Is_Undefined_a513(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<Undefined>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_166_a612a(value)
}

#[inline]
pub unsafe fn Is_Undefined_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Undefined>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_166_e9149(
        value,
    )
}

#[inline]
pub unsafe fn Is_e811(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_Union_FixedArray_ByteArray::internal_AllowFrom_HeapObject_Tagged_HeapObject_622_11162(value)
}

#[inline]
pub unsafe fn Is_24be(value: Tagged_Object) -> bool {
    CastTraitsImpl_Union_FixedArray_ByteArray::internal_AllowFrom_Object_Tagged_Object_622_518a8(value)
}

#[inline]
pub unsafe fn Is_ac1b(value: Tagged_ReadOnly_HeapObject) -> bool {
    CastTraitsImpl_Union_FixedArray_ByteArray::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_cb785(value)
}

#[inline]
pub unsafe fn Is_Union_FixedArray_ByteArray_Smi(value: Tagged_Smi) -> bool {
    CastTraitsImpl_Union_FixedArray_ByteArray::internal_AllowFrom_Smi_Tagged_Smi_622_9fd90(value)
}

#[inline]
pub unsafe fn Is_4c9c(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    CastTraitsImpl_Union_FixedArray_ByteArray::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_8d16d(value)
}

#[inline]
pub unsafe fn Is_eb29(value: Tagged_HeapObjectReference) -> bool {
    CastTraitsImpl_Union_FixedArray_ByteArray::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_b314a(value)
}

#[inline]
pub unsafe fn Is_b6be(value: Tagged_Union_Smi_FixedArray) -> bool {
    CastTraitsImpl_Union_FixedArray_ByteArray::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_37c1b(value)
}

#[inline]
pub unsafe fn Is_2502(value: Tagged_MaybeObject) -> bool {
    CastTraitsImpl_Union_FixedArray_ByteArray::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_234cd(value)
}

#[inline]
pub unsafe fn Is_4662(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    CastTraitsImpl_Union_FixedArray_ByteArray::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_a4a18(value)
}

#[inline]
pub unsafe fn Is_53c3(value: Tagged_Weak_HeapObject) -> bool {
    CastTraitsImpl_Union_FixedArray_ByteArray::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_523fd(
        value,
    )
}

#[inline]
pub unsafe fn Is_c4c9(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_ByteArray>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_d37f0(value)
}

#[inline]
pub unsafe fn Is_8e55(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_ByteArray>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_92746(value)
}

#[inline]
pub unsafe fn Is_cfb8(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_ByteArray>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_fbaa7(value)
}

#[inline]
pub unsafe fn Is_8c4a(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_ByteArray>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_e8b87(value)
}

#[inline]
pub unsafe fn Is_79e3(value: Tagged_6c12) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_ByteArray>::AllowFrom_1b6e(value)
}

#[inline]
pub unsafe fn Is_670b(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_ByteArray>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_75dbb(value)
}

#[inline]
pub unsafe fn Is_f75e(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_FixedArray>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_40158(value)
}

#[inline]
pub unsafe fn Is_584f(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_FixedArray>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_aa145(value)
}

#[inline]
pub unsafe fn Is_f95a(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_FixedArray>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_a4528(value)
}

#[inline]
pub unsafe fn Is_254a(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_FixedArray>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_5b32d(value)
}

#[inline]
pub unsafe fn Is_6f38(value: Tagged_6c12) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_FixedArray>::AllowFrom_72de(value)
}

#[inline]
pub unsafe fn Is_7708(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_FixedArray>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_a7c46(value)
}

#[inline]
pub unsafe fn Is_87de(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_ReadOnly_FixedArray_ByteArray>::internal_AllowFrom_HeapObject_Tagged_HeapObject_622_6e2fd(value)
}

#[inline]
pub unsafe fn Is_c81e(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_6e083::<Union_ReadOnly_FixedArray_ByteArray>::internal_AllowFrom_Object_Tagged_Object_622_41af7(value)
}

#[inline]
pub unsafe fn Is_c8d1(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_ReadOnly_FixedArray_ByteArray>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_aa8fe(value)
}

#[inline]
pub unsafe fn Is_9e05(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_6e083::<Union_ReadOnly_FixedArray_ByteArray>::internal_AllowFrom_Smi_Tagged_Smi_622_3b8c7(
        value,
    )
}

#[inline]
pub unsafe fn Is_eed5(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_ReadOnly_FixedArray_ByteArray>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_d9a6c(value)
}

#[inline]
pub unsafe fn Is_a3fb(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_6e083::<Union_ReadOnly_FixedArray_ByteArray>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_86c94(value)
}

#[inline]
pub unsafe fn Is_9d62(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_ReadOnly_FixedArray_ByteArray>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_14109(value)
}

#[inline]
pub unsafe fn Is_60ee(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_ReadOnly_FixedArray_ByteArray>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_aaeb6(value)
}

#[inline]
pub unsafe fn Is_ddc7(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_ReadOnly_FixedArray_ByteArray>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_db282(value)
}

#[inline]
pub unsafe fn Is_f8fd(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_ReadOnly_FixedArray_ByteArray>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_69b0a(value)
}

#[inline]
pub unsafe fn Is_af0c(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_2cbb>::internal_AllowFrom_HeapObject_Tagged_HeapObject_622_ec0cc(value)
}

#[inline]
pub unsafe fn Is_a64a(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_6e083::<Union_2cbb>::internal_AllowFrom_Object_Tagged_Object_622_b10ba(value)
}

#[inline]
pub unsafe fn Is_c4d5(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_2cbb>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_cf175(value)
}

#[inline]
pub unsafe fn Is_4185(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_6e083::<Union_2cbb>::internal_AllowFrom_Smi_Tagged_Smi_622_a981d(value)
}

#[inline]
pub unsafe fn Is_ad43(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_2cbb>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_dfc64(value)
}

#[inline]
pub unsafe fn Is_405b(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_6e083::<Union_2cbb>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_0a0d5(value)
}

#[inline]
pub unsafe fn Is_5794(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_2cbb>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_71b5e(value)
}

#[inline]
pub unsafe fn Is_dca0(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_2cbb>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_82d62(value)
}

#[inline]
pub unsafe fn Is_1c0e(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_2cbb>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_5982d(value)
}

#[inline]
pub unsafe fn Is_c1e1(value: Tagged_6c12) -> bool { internal_CastTraitsImpl_6e083::<Union_2cbb>::AllowFrom_56ec(value) }

#[inline]
pub unsafe fn Is_a740(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_2cbb>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_f1c6c(
        value,
    )
}

#[inline]
pub unsafe fn Is_Union_Smi_FixedArray_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_Union_Smi_FixedArray::internal_AllowFrom_HeapObject_Tagged_HeapObject_622_8b24d(value)
}

#[inline]
pub unsafe fn Is_Union_Smi_FixedArray_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_Union_Smi_FixedArray::internal_AllowFrom_Object_Tagged_Object_622_bd0a1(value)
}

#[inline]
pub unsafe fn Is_5559(value: Tagged_ReadOnly_HeapObject) -> bool {
    CastTraitsImpl_Union_Smi_FixedArray::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_993ff(
        value,
    )
}

#[inline]
pub unsafe fn Is_Union_Smi_FixedArray_Smi(value: Tagged_Smi) -> bool {
    CastTraitsImpl_Union_Smi_FixedArray::internal_AllowFrom_Smi_Tagged_Smi_622_8c4b9(value)
}

#[inline]
pub unsafe fn Is_46b6(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    CastTraitsImpl_Union_Smi_FixedArray::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_3a168(value)
}

#[inline]
pub unsafe fn Is_dc98(value: Tagged_HeapObjectReference) -> bool {
    CastTraitsImpl_Union_Smi_FixedArray::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_2769a(
        value,
    )
}

#[inline]
pub unsafe fn Is_703d(value: Tagged_Union_Smi_FixedArray) -> bool {
    CastTraitsImpl_Union_Smi_FixedArray::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_d74e7(
        value,
    )
}

#[inline]
pub unsafe fn Is_Union_Smi_FixedArray_MaybeObject(value: Tagged_MaybeObject) -> bool {
    CastTraitsImpl_Union_Smi_FixedArray::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_ded44(value)
}

#[inline]
pub unsafe fn Is_f818(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    CastTraitsImpl_Union_Smi_FixedArray::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_02603(value)
}

#[inline]
pub unsafe fn Is_d00c(value: Tagged_Weak_HeapObject) -> bool {
    CastTraitsImpl_Union_Smi_FixedArray::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_254fd(value)
}

#[inline]
pub unsafe fn Is_JSAny_ClearedWeakValue(value: Tagged_ClearedWeakValue) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_ClearedWeakValue_Tagged_ClearedWeakValue_622_60b91(value)
}

#[inline]
pub unsafe fn Is_JSAny_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_HeapObject_Tagged_HeapObject_622_1cd6c(value)
}

#[inline]
pub unsafe fn Is_JSAny_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_6eccc(
        value,
    )
}

#[inline]
pub unsafe fn Is_JSAny_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_Smi_Tagged_Smi_622_4e7cc(value)
}

#[inline]
pub unsafe fn Is_JSAny_1c3d(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_1b5f1(value)
}

#[inline]
pub unsafe fn Is_JSAny_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_10755(
        value,
    )
}

#[inline]
pub unsafe fn Is_JSAny_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_bf58b(value)
}

#[inline]
pub unsafe fn Is_JSAny_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_b787d(value)
}

#[inline]
pub unsafe fn Is_JSAny_Union_Smi_Weak_FixedArray(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_607b2(value)
}

#[inline]
pub unsafe fn Is_JSAny_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_de8fd(value)
}

#[inline]
pub unsafe fn Is_JSPrimitive_ClearedWeakValue(value: Tagged_ClearedWeakValue) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_ClearedWeakValue_Tagged_ClearedWeakValue_622_0a00d(
        value,
    )
}

#[inline]
pub unsafe fn Is_JSPrimitive_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_HeapObject_Tagged_HeapObject_622_5dccf(value)
}

#[inline]
pub unsafe fn Is_JSPrimitive_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_Object_Tagged_Object_622_4bedf(value)
}

#[inline]
pub unsafe fn Is_JSPrimitive_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_9e4db(value)
}

#[inline]
pub unsafe fn Is_JSPrimitive_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_Smi_Tagged_Smi_622_522c7(value)
}

#[inline]
pub unsafe fn Is_JSPrimitive_180b(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_8f2eb(value)
}

#[inline]
pub unsafe fn Is_JSPrimitive_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_a9d56(value)
}

#[inline]
pub unsafe fn Is_JSPrimitive_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_977f8(value)
}

#[inline]
pub unsafe fn Is_JSPrimitive_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_e8578(value)
}

#[inline]
pub unsafe fn Is_JSPrimitive_d939(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_480b0(value)
}

#[inline]
pub unsafe fn Is_JSPrimitive_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_22529(
        value,
    )
}

#[inline]
pub unsafe fn Is_Number_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_Number::internal_AllowFrom_HeapObject_Tagged_HeapObject_622_e9a18(value)
}

#[inline]
pub unsafe fn Is_Number_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_Number::internal_AllowFrom_Object_Tagged_Object_622_59746(value)
}

#[inline]
pub unsafe fn Is_Number_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    CastTraitsImpl_Number::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_182ab(value)
}

#[inline]
pub unsafe fn Is_Number_Smi(value: Tagged_Smi) -> bool {
    CastTraitsImpl_Number::internal_AllowFrom_Smi_Tagged_Smi_622_bf20d(value)
}

#[inline]
pub unsafe fn Is_Number_c215(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    CastTraitsImpl_Number::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_b8e4d(value)
}

#[inline]
pub unsafe fn Is_Number_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    CastTraitsImpl_Number::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_f67c5(value)
}

#[inline]
pub unsafe fn Is_Number_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    CastTraitsImpl_Number::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_27d81(value)
}

#[inline]
pub unsafe fn Is_Number_MaybeObject(value: Tagged_MaybeObject) -> bool {
    CastTraitsImpl_Number::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_9985d(value)
}

#[inline]
pub unsafe fn Is_Number_Union_Smi_Weak_FixedArray(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    CastTraitsImpl_Number::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_6f671(
        value,
    )
}

#[inline]
pub unsafe fn Is_Number_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    CastTraitsImpl_Number::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_11036(value)
}

#[inline]
pub unsafe fn Is_MaybeObject_ClearedWeakValue(value: Tagged_ClearedWeakValue) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_ClearedWeakValue_Tagged_ClearedWeakValue_622_94ae9(
        value,
    )
}

#[inline]
pub unsafe fn Is_MaybeObject_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_HeapObject_Tagged_HeapObject_622_7362c(value)
}

#[inline]
pub unsafe fn Is_MaybeObject_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_Object_Tagged_Object_622_fc2f3(value)
}

#[inline]
pub unsafe fn Is_MaybeObject_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_84876(value)
}

#[inline]
pub unsafe fn Is_MaybeObject_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_Smi_Tagged_Smi_622_d28f7(value)
}

#[inline]
pub unsafe fn Is_MaybeObject_5e51(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_13a72(value)
}

#[inline]
pub unsafe fn Is_MaybeObject_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_74f5b(value)
}

#[inline]
pub unsafe fn Is_MaybeObject_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_a6496(value)
}

#[inline]
pub unsafe fn Is_MaybeObject_MaybeObject(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_19a88(value)
}

#[inline]
pub unsafe fn Is_MaybeObject_486f(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_ab767(value)
}

#[inline]
pub unsafe fn Is_MaybeObject_250c(value: Tagged_6c12) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::AllowFrom_2df2(value)
}

#[inline]
pub unsafe fn Is_MaybeObject_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_ebcca(
        value,
    )
}

#[inline]
pub unsafe fn Is_8643(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_ReadOnly_FixedArray>::internal_AllowFrom_HeapObject_Tagged_HeapObject_622_b2769(value)
}

#[inline]
pub unsafe fn Is_9eca(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_ReadOnly_FixedArray>::internal_AllowFrom_Object_Tagged_Object_622_20263(
        value,
    )
}

#[inline]
pub unsafe fn Is_cd0e(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_ReadOnly_FixedArray>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_06bb7(value)
}

#[inline]
pub unsafe fn Is_62e8(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_ReadOnly_FixedArray>::internal_AllowFrom_Smi_Tagged_Smi_622_b9fbc(value)
}

#[inline]
pub unsafe fn Is_3aa1(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_ReadOnly_FixedArray>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_a1400(value)
}

#[inline]
pub unsafe fn Is_d225(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_ReadOnly_FixedArray>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_69da7(value)
}

#[inline]
pub unsafe fn Is_66a6(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_ReadOnly_FixedArray>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_8e8e4(value)
}

#[inline]
pub unsafe fn Is_61ef(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_ReadOnly_FixedArray>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_e5512(value)
}

#[inline]
pub unsafe fn Is_0335(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_ReadOnly_FixedArray>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_482e8(value)
}

#[inline]
pub unsafe fn Is_243f(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_ReadOnly_FixedArray>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_867ee(value)
}

#[inline]
pub unsafe fn Is_bee3(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_Weak_FixedArray>::internal_AllowFrom_HeapObject_Tagged_HeapObject_622_fa2bb(value)
}

#[inline]
pub unsafe fn Is_Union_Smi_Weak_FixedArray_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_Weak_FixedArray>::internal_AllowFrom_Object_Tagged_Object_622_dea3d(value)
}

#[inline]
pub unsafe fn Is_6052(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_Weak_FixedArray>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_860a8(value)
}

#[inline]
pub unsafe fn Is_Union_Smi_Weak_FixedArray_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_Weak_FixedArray>::internal_AllowFrom_Smi_Tagged_Smi_622_09db7(value)
}

#[inline]
pub unsafe fn Is_1cab(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_Weak_FixedArray>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_e0144(value)
}

#[inline]
pub unsafe fn Is_b1ac(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_Weak_FixedArray>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_b0b87(value)
}

#[inline]
pub unsafe fn Is_97af(value: Tagged_6c12) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_Weak_FixedArray>::AllowFrom_f25c(value)
}

#[inline]
pub unsafe fn Is_22b9(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_Weak_FixedArray>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_58ac1(value)
}

#[inline]
pub unsafe fn Is_a3ce(value: Tagged_ClearedWeakValue) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_ClearedWeakValue_Tagged_ClearedWeakValue_622_77bdf(value)
}

#[inline]
pub unsafe fn Is_b786(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_HeapObject_Tagged_HeapObject_622_a9f62(value)
}

#[inline]
pub unsafe fn Is_96a0(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_Object_Tagged_Object_622_8576e(
        value,
    )
}

#[inline]
pub unsafe fn Is_dfe2(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_62718(value)
}

#[inline]
pub unsafe fn Is_f3d2(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_Smi_Tagged_Smi_622_61b59(value)
}

#[inline]
pub unsafe fn Is_2749(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_6eec9(value)
}

#[inline]
pub unsafe fn Is_26e1(value: Tagged_HeapObjectReference) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_5dfcb(value)
}

#[inline]
pub unsafe fn Is_9693(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_57115(value)
}

#[inline]
pub unsafe fn Is_e120(value: Tagged_MaybeObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_f4674(value)
}

#[inline]
pub unsafe fn Is_f1a0(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_8d76b(value)
}

#[inline]
pub unsafe fn Is_84fc(value: Tagged_6c12) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::AllowFrom_370e(value)
}

#[inline]
pub unsafe fn Is_f7af(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_545b1(value)
}

#[inline]
pub unsafe fn Is_9741(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_Weak_ByteArray>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_9e95b(value)
}

#[inline]
pub unsafe fn Is_b190(value: Tagged_6c12) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_Weak_ByteArray>::AllowFrom_8115(value)
}

#[inline]
pub unsafe fn Is_f58a(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_Weak_ByteArray>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_e60d6(value)
}

#[inline]
pub unsafe fn Is_Weak_ByteArray_7397(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<ByteArray>>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_596_cb9fb(value)
}

#[inline]
pub unsafe fn Is_Weak_ByteArray_554b(value: Tagged_6c12) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<ByteArray>>::AllowFrom_5476(value)
}

#[inline]
pub unsafe fn Is_Weak_ByteArray_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<ByteArray>>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_596_e26b4(value)
}

#[inline]
pub unsafe fn Is_Weak_FixedArray_c28a(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<FixedArray>>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_596_f996c(value)
}

#[inline]
pub unsafe fn Is_Weak_FixedArray_da6a(value: Tagged_6c12) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<FixedArray>>::AllowFrom_d186(value)
}

#[inline]
pub unsafe fn Is_Weak_FixedArray_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<FixedArray>>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_596_d86a8(value)
}

#[inline]
pub unsafe fn Is_Weak_HeapObject_0cc1(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<HeapObject>>::internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_596_bc88d(value)
}

#[inline]
pub unsafe fn Is_Weak_HeapObject_f06f(value: Tagged_6c12) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<HeapObject>>::AllowFrom_48d2(value)
}

#[inline]
pub unsafe fn Is_Weak_HeapObject_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<HeapObject>>::internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_596_cb319(value)
}

pub unsafe fn Is_const_LargePage_BasePage(value: *const BasePage) -> bool {
    !value.is_null() && internal_Is_BasePage_ref_222_8c2e7(value)
}

pub unsafe fn Is_const_MutablePage_BasePage(value: *const BasePage) -> bool {
    !value.is_null() && internal_Is_BasePage_ref_222_2ddc9(value)
}

pub unsafe fn Is_const_NormalPage_BasePage(value: *const BasePage) -> bool {
    !value.is_null() && internal_Is_BasePage_ref_222_83bb5(value)
}

pub unsafe fn Is_const_ReadOnlyPage_BasePage(value: *const BasePage) -> bool {
    !value.is_null() && internal_Is_BasePage_ref_222_0b559(value)
}

/// `UncheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
/// without checking the type of value.
#[inline]
pub unsafe fn UncheckedCast_ClearedWeakValue_663a(value: Tagged_ClearedWeakValue) -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ClearedWeakValue_HeapObject(value: Tagged_HeapObject) -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ClearedWeakValue_Object(value: Tagged_Object) -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ClearedWeakValue_0ec9(value: Tagged_ReadOnly_HeapObject) -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ClearedWeakValue_Smi(value: Tagged_Smi) -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ClearedWeakValue_95e3(value: Tagged_Union_Smi_FixedArray) -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ClearedWeakValue_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FieldType_Smi(value: Tagged_Smi) -> internal_Tagged_c3d49<FieldType, Tagged_Object> {
    internal_Tagged_c3d49::<FieldType, Tagged_Object>::internal_new_usize_4fbfc(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_ClearedWeakValue(value: Tagged_ClearedWeakValue) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Object_ClearedWeakValue(value: Tagged_ClearedWeakValue) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Object_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Object_Smi(value: Tagged_Smi) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Object_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_bc15(value: Tagged_ClearedWeakValue) -> Tagged_ReadOnly_HeapObject {
    Tagged_ReadOnly_HeapObject::internal_new_usize_555a8(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_HeapObject_HeapObject(value: Tagged_HeapObject) -> Tagged_ReadOnly_HeapObject {
    Tagged_ReadOnly_HeapObject::internal_new_usize_555a8(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_HeapObject_Object(value: Tagged_Object) -> Tagged_ReadOnly_HeapObject {
    Tagged_ReadOnly_HeapObject::internal_new_usize_555a8(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_fb4a(value: Tagged_ReadOnly_HeapObject) -> Tagged_ReadOnly_HeapObject {
    Tagged_ReadOnly_HeapObject::internal_new_usize_555a8(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_HeapObject_Smi(value: Tagged_Smi) -> Tagged_ReadOnly_HeapObject {
    Tagged_ReadOnly_HeapObject::internal_new_usize_555a8(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_93e5(value: Tagged_Union_Smi_FixedArray) -> Tagged_ReadOnly_HeapObject {
    Tagged_ReadOnly_HeapObject::internal_new_usize_555a8(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_f04b(value: Tagged_Weak_HeapObject) -> Tagged_ReadOnly_HeapObject {
    Tagged_ReadOnly_HeapObject::internal_new_usize_555a8(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Smi_ClearedWeakValue(value: Tagged_ClearedWeakValue) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Smi_HeapObject(value: Tagged_HeapObject) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Smi_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Smi_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_MaybeObject_ClearedWeakValue(value: Tagged_ClearedWeakValue) -> Tagged_MaybeObject {
    Tagged_MaybeObject::internal_new_usize_ac83d(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_MaybeObject_HeapObject(value: Tagged_HeapObject) -> Tagged_MaybeObject {
    Tagged_MaybeObject::internal_new_usize_ac83d(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_MaybeObject_Object(value: Tagged_Object) -> Tagged_MaybeObject {
    Tagged_MaybeObject::internal_new_usize_ac83d(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_MaybeObject_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> Tagged_MaybeObject {
    Tagged_MaybeObject::internal_new_usize_ac83d(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_MaybeObject_Smi(value: Tagged_Smi) -> Tagged_MaybeObject {
    Tagged_MaybeObject::internal_new_usize_ac83d(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_MaybeObject_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> Tagged_MaybeObject {
    Tagged_MaybeObject::internal_new_usize_ac83d(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_MaybeObject_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> Tagged_MaybeObject {
    Tagged_MaybeObject::internal_new_usize_ac83d(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Weak_HeapObject_ClearedWeakValue(value: Tagged_ClearedWeakValue) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Weak_HeapObject_HeapObject(value: Tagged_HeapObject) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Weak_HeapObject_Object(value: Tagged_Object) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Weak_HeapObject_e4ce(value: Tagged_ReadOnly_HeapObject) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Weak_HeapObject_Smi(value: Tagged_Smi) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Weak_HeapObject_a413(value: Tagged_Union_Smi_FixedArray) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Weak_HeapObject_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.ptr())
}

/// `TryCast<T>(value, &out)` casts `value` to a tagged object of type `T` and
/// writes the value to `out`, returning true if the cast succeeded and false if
/// it failed.
#[inline]
pub unsafe fn TryCast_AllocationSite_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<AllocationSite, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_AllocationSite_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<AllocationSite>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ByteArray_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ByteArray_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ByteArray_Object_Tagged(
    value: Tagged_Object,
    out: *mut internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ByteArray_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_56155::<ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ByteArray_bc61(
    value: Tagged_ReadOnly_HeapObject,
    out: *mut internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ByteArray_ReadOnly_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_d7d99::<ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ByteArray_Smi_Tagged(
    value: Tagged_Smi,
    out: *mut internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ByteArray_Smi(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_fd9d3::<ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ByteArray_cc0a(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ByteArray_679b(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ByteArray_ff62(
    value: Tagged_HeapObjectReference,
    out: *mut internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ByteArray_HeapObjectReference(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_bf3e3::<HeapObjectReference, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ByteArray_1ed5(
    value: Tagged_Union_Smi_FixedArray,
    out: *mut internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ByteArray_Union_Smi_FixedArray(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, FixedArray>, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ByteArray_MaybeObject_Tagged(
    value: Tagged_MaybeObject,
    out: *mut internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ByteArray_MaybeObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_bf3e3::<MaybeObject, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ByteArray_e976(
    value: Tagged_Union_Smi_Weak_FixedArray,
    out: *mut internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ByteArray_168a(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_bf3e3::<Union_Smi_Weak_FixedArray, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ByteArray_Weak_HeapObject_Tagged(
    value: Tagged_Weak_HeapObject,
    out: *mut internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ByteArray_Weak_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_440ef::<ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ClearedWeakValue_de11(value: Tagged_ClearedWeakValue, out: *mut Tagged_ClearedWeakValue) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ClearedWeakValue_718e(value) {
        return false;
    }
    *out = UncheckedCast_ClearedWeakValue_663a(value);
    true
}

#[inline]
pub unsafe fn TryCast_ClearedWeakValue_cde4(value: Tagged_HeapObject, out: *mut Tagged_ClearedWeakValue) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ClearedWeakValue_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_ClearedWeakValue_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_ClearedWeakValue_Object_Tagged(value: Tagged_Object, out: *mut Tagged_ClearedWeakValue) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ClearedWeakValue_Object(value) {
        return false;
    }
    *out = UncheckedCast_ClearedWeakValue_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_ClearedWeakValue_a53e(
    value: Tagged_ReadOnly_HeapObject,
    out: *mut Tagged_ClearedWeakValue,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ClearedWeakValue_1295(value) {
        return false;
    }
    *out = UncheckedCast_ClearedWeakValue_0ec9(value);
    true
}

#[inline]
pub unsafe fn TryCast_ClearedWeakValue_Smi_Tagged(value: Tagged_Smi, out: *mut Tagged_ClearedWeakValue) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ClearedWeakValue_Smi(value) {
        return false;
    }
    *out = UncheckedCast_ClearedWeakValue_Smi(value);
    true
}

#[inline]
pub unsafe fn TryCast_ClearedWeakValue_8784(
    value: Tagged_Union_Smi_FixedArray,
    out: *mut Tagged_ClearedWeakValue,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ClearedWeakValue_fc88(value) {
        return false;
    }
    *out = UncheckedCast_ClearedWeakValue_95e3(value);
    true
}

#[inline]
pub unsafe fn TryCast_ClearedWeakValue_63c2(value: Tagged_Weak_HeapObject, out: *mut Tagged_ClearedWeakValue) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ClearedWeakValue_Weak_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_ClearedWeakValue_Weak_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_FieldType_MaybeObject_Tagged(
    value: Tagged_MaybeObject,
    out: *mut internal_Tagged_c3d49<FieldType, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_FieldType_MaybeObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_2e9d3::<HeapObject>(value);
    true
}

#[inline]
pub unsafe fn TryCast_FieldType_b5a5(
    value: Tagged_Union_Smi_Map_Weak_Map,
    out: *mut internal_Tagged_c3d49<FieldType, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_FieldType_Union_Smi_Map_Weak_Map(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_2e9d3::<Map>(value);
    true
}

#[inline]
pub unsafe fn TryCast_FixedArray_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_FixedArray_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_FixedArray_Object_Tagged(
    value: Tagged_Object,
    out: *mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_FixedArray_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_56155::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_FixedArray_73a8(
    value: Tagged_ReadOnly_HeapObject,
    out: *mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_FixedArray_ReadOnly_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_d7d99::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_FixedArray_Smi_Tagged(
    value: Tagged_Smi,
    out: *mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_FixedArray_Smi(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_fd9d3::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_FixedArray_5755(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_FixedArray_1b5a(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_FixedArray_329b(
    value: Tagged_HeapObjectReference,
    out: *mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_FixedArray_HeapObjectReference(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_bf3e3::<HeapObjectReference, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_FixedArray_3bd8(
    value: Tagged_Union_Smi_FixedArray,
    out: *mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_FixedArray_Union_Smi_FixedArray(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, FixedArray>, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_FixedArray_MaybeObject_Tagged(
    value: Tagged_MaybeObject,
    out: *mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_FixedArray_MaybeObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_bf3e3::<MaybeObject, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_FixedArray_6dff(
    value: Tagged_Union_Smi_Weak_FixedArray,
    out: *mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_FixedArray_7554(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_bf3e3::<Union_Smi_Weak_FixedArray, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_FixedArray_4798(
    value: Tagged_Weak_HeapObject,
    out: *mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_FixedArray_Weak_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_440ef::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_4093(value: Tagged_ClearedWeakValue, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_Tagged_ClearedWeakValue_202_846eb::<HeapObject>(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_ClearedWeakValue(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_4def(value: Tagged_ReadOnly_HeapObject, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_ReadOnly_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_ReadOnly_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_918a(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_fb03(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e8fe1::<Union_FixedArray_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_56e9(value: Tagged_HeapObjectReference, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_HeapObjectReference(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_MaybeObject_Tagged(value: Tagged_MaybeObject, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_MaybeObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e8fe1::<MaybeObject>(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_4f8d(value: Tagged_Union_Smi_Weak_FixedArray, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_2835(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e8fe1::<Union_Smi_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_82f5(value: Tagged_Weak_HeapObject, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_Weak_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_Weak_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_Object_ClearedWeakValue_Tagged(value: Tagged_ClearedWeakValue, out: *mut Tagged_Object) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_Tagged_ClearedWeakValue_202_846eb::<Object>(value) {
        return false;
    }
    *out = UncheckedCast_Object_ClearedWeakValue(value);
    true
}

#[inline]
pub unsafe fn TryCast_Object_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_Object) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Object_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_Object_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_Object_Object_Tagged(value: Tagged_Object, out: *mut Tagged_Object) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Object_Object(value) {
        return false;
    }
    *out = UncheckedCast_Object_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_Object_c7cc(value: Tagged_ReadOnly_HeapObject, out: *mut Tagged_Object) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Object_ReadOnly_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_Object_ReadOnly_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_Object_Smi_Tagged(value: Tagged_Smi, out: *mut Tagged_Object) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Object_Smi(value) {
        return false;
    }
    *out = UncheckedCast_Object_Smi(value);
    true
}

#[inline]
pub unsafe fn TryCast_Object_64dc(value: Tagged_Union_FixedArray_Weak_FixedArray, out: *mut Tagged_Object) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Object_3585(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_93bb3::<Union_FixedArray_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Object_4478(value: Tagged_HeapObjectReference, out: *mut Tagged_Object) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Object_HeapObjectReference(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_93bb3::<HeapObjectReference>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Object_c7fd(value: Tagged_Union_Smi_FixedArray, out: *mut Tagged_Object) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Object_Union_Smi_FixedArray(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_64927::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Object_MaybeObject_Tagged(value: Tagged_MaybeObject, out: *mut Tagged_Object) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Object_MaybeObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Object_0ec5(value: Tagged_Union_Smi_Weak_FixedArray, out: *mut Tagged_Object) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Object_Union_Smi_Weak_FixedArray(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_93bb3::<Union_Smi_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Object_Weak_HeapObject_Tagged(value: Tagged_Weak_HeapObject, out: *mut Tagged_Object) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Object_Weak_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_Object_Weak_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_7180(value: Tagged_HeapObject, out: *mut Tagged_ReadOnly_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ReadOnly_ByteArray_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_f03b9::<ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ReadOnly_ByteArray_Object_Tagged(
    value: Tagged_Object,
    out: *mut Tagged_ReadOnly_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ReadOnly_ByteArray_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_d91a7::<ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_f095(value: Tagged_ReadOnly_HeapObject, out: *mut Tagged_ReadOnly_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_d13d(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_6e633::<ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ReadOnly_ByteArray_Smi_Tagged(value: Tagged_Smi, out: *mut Tagged_ReadOnly_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ReadOnly_ByteArray_Smi(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_3e463::<ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_112f(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut Tagged_ReadOnly_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_6598(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_45601::<Union_FixedArray_Weak_FixedArray, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_6bdb(value: Tagged_HeapObjectReference, out: *mut Tagged_ReadOnly_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_fb11(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_45601::<HeapObjectReference, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_12d8(value: Tagged_Union_Smi_FixedArray, out: *mut Tagged_ReadOnly_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_cceb(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_b5aa3::<ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_b529(value: Tagged_MaybeObject, out: *mut Tagged_ReadOnly_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ReadOnly_ByteArray_MaybeObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_45601::<MaybeObject, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_46a6(value: Tagged_Union_Smi_Weak_FixedArray, out: *mut Tagged_ReadOnly_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_d997(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_45601::<Union_Smi_Weak_FixedArray, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_59b9(value: Tagged_Weak_HeapObject, out: *mut Tagged_ReadOnly_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_d76c(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_91ea7::<ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_5a60(value: Tagged_HeapObject, out: *mut Tagged_ReadOnly_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ReadOnly_FixedArray_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_f03b9::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_1bf7(value: Tagged_Object, out: *mut Tagged_ReadOnly_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ReadOnly_FixedArray_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_d91a7::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_95d5(value: Tagged_ReadOnly_HeapObject, out: *mut Tagged_ReadOnly_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_4725(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_6e633::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ReadOnly_FixedArray_Smi_Tagged(value: Tagged_Smi, out: *mut Tagged_ReadOnly_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ReadOnly_FixedArray_Smi(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_3e463::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_34d1(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut Tagged_ReadOnly_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_701d(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_45601::<Union_FixedArray_Weak_FixedArray, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_b854(value: Tagged_HeapObjectReference, out: *mut Tagged_ReadOnly_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_a4db(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_45601::<HeapObjectReference, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_27d6(value: Tagged_Union_Smi_FixedArray, out: *mut Tagged_ReadOnly_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_0d47(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_b5aa3::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_5792(value: Tagged_MaybeObject, out: *mut Tagged_ReadOnly_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ReadOnly_FixedArray_MaybeObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_45601::<MaybeObject, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_be31(value: Tagged_Union_Smi_Weak_FixedArray, out: *mut Tagged_ReadOnly_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ff08(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_45601::<Union_Smi_Weak_FixedArray, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_3068(value: Tagged_Weak_HeapObject, out: *mut Tagged_ReadOnly_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_fbd9(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_91ea7::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_e7d0(value: Tagged_ClearedWeakValue, out: *mut Tagged_ReadOnly_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_Tagged_ClearedWeakValue_202_846eb::<ReadOnly<HeapObject>>(value) {
        return false;
    }
    *out = UncheckedCast_bc15(value);
    true
}

#[inline]
pub unsafe fn TryCast_50f0(value: Tagged_HeapObject, out: *mut Tagged_ReadOnly_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ReadOnly_HeapObject_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_ReadOnly_HeapObject_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_bcc1(value: Tagged_Object, out: *mut Tagged_ReadOnly_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ReadOnly_HeapObject_Object(value) {
        return false;
    }
    *out = UncheckedCast_ReadOnly_HeapObject_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_e8bf(value: Tagged_ReadOnly_HeapObject, out: *mut Tagged_ReadOnly_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_c248(value) {
        return false;
    }
    *out = UncheckedCast_fb4a(value);
    true
}

#[inline]
pub unsafe fn TryCast_ReadOnly_HeapObject_Smi_Tagged(value: Tagged_Smi, out: *mut Tagged_ReadOnly_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ReadOnly_HeapObject_Smi(value) {
        return false;
    }
    *out = UncheckedCast_ReadOnly_HeapObject_Smi(value);
    true
}

#[inline]
pub unsafe fn TryCast_6313(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut Tagged_ReadOnly_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_3b6d(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_5d641::<Union_FixedArray_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_53cc(value: Tagged_HeapObjectReference, out: *mut Tagged_ReadOnly_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_57f8(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_5d641::<HeapObjectReference>(value);
    true
}

#[inline]
pub unsafe fn TryCast_a5cd(value: Tagged_Union_Smi_FixedArray, out: *mut Tagged_ReadOnly_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_4233(value) {
        return false;
    }
    *out = UncheckedCast_93e5(value);
    true
}

#[inline]
pub unsafe fn TryCast_c1ee(value: Tagged_MaybeObject, out: *mut Tagged_ReadOnly_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ReadOnly_HeapObject_MaybeObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_5d641::<MaybeObject>(value);
    true
}

#[inline]
pub unsafe fn TryCast_a5e9(value: Tagged_Union_Smi_Weak_FixedArray, out: *mut Tagged_ReadOnly_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_2bcc(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_5d641::<Union_Smi_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_a1da(value: Tagged_Weak_HeapObject, out: *mut Tagged_ReadOnly_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_0832(value) {
        return false;
    }
    *out = UncheckedCast_f04b(value);
    true
}

#[inline]
pub unsafe fn TryCast_Smi_ClearedWeakValue_Tagged(value: Tagged_ClearedWeakValue, out: *mut Tagged_Smi) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_Tagged_ClearedWeakValue_202_846eb::<Smi>(value) {
        return false;
    }
    *out = UncheckedCast_Smi_ClearedWeakValue(value);
    true
}

#[inline]
pub unsafe fn TryCast_Smi_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_Smi) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Smi_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_Smi_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_Smi_ReadOnly_HeapObject_Tagged(value: Tagged_ReadOnly_HeapObject, out: *mut Tagged_Smi) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Smi_ReadOnly_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_Smi_ReadOnly_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_Smi_Smi_Tagged(value: Tagged_Smi, out: *mut Tagged_Smi) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Smi_Smi(value) {
        return false;
    }
    *out = UncheckedCast_Smi_Smi(value);
    true
}

#[inline]
pub unsafe fn TryCast_Smi_Union_Smi_FixedArray_Tagged(
    value: Tagged_Union_Smi_FixedArray,
    out: *mut Tagged_Smi,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_e82f9::<internal_Union_e13b5<Smi, FixedArray>>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_581f7::<internal_Union_e13b5<Smi, FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Smi_Weak_HeapObject_Tagged(value: Tagged_Weak_HeapObject, out: *mut Tagged_Smi) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Smi_Weak_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_Smi_Weak_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_afb0(value: Tagged_HeapObject, out: *mut Tagged_Union_FixedArray_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_e811(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_c5a15::<internal_Union_e13b5<FixedArray, ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_68a7(value: Tagged_Object, out: *mut Tagged_Union_FixedArray_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_24be(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_8da91::<internal_Union_e13b5<FixedArray, ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_b3fc(value: Tagged_ReadOnly_HeapObject, out: *mut Tagged_Union_FixedArray_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ac1b(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2b889::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_34b1(value: Tagged_Smi, out: *mut Tagged_Union_FixedArray_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Union_FixedArray_ByteArray_Smi(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_56211::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_2549(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut Tagged_Union_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_4c9c(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_9502f::<Union_FixedArray_Weak_FixedArray, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_b7d4(value: Tagged_HeapObjectReference, out: *mut Tagged_Union_FixedArray_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_eb29(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_9502f::<HeapObjectReference, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_96f8(value: Tagged_Union_Smi_FixedArray, out: *mut Tagged_Union_FixedArray_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_b6be(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_3f9b3::<
        internal_Union_e13b5<Smi, FixedArray>,
        internal_Union_e13b5<FixedArray, ByteArray>,
    >(value);
    true
}

#[inline]
pub unsafe fn TryCast_a345(value: Tagged_MaybeObject, out: *mut Tagged_Union_FixedArray_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_2502(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_9502f::<MaybeObject, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_5016(
    value: Tagged_Union_Smi_Weak_FixedArray,
    out: *mut Tagged_Union_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_4662(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_9502f::<Union_Smi_Weak_FixedArray, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_340b(value: Tagged_Weak_HeapObject, out: *mut Tagged_Union_FixedArray_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_53c3(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_4b2d1::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_8020(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut Tagged_Union_FixedArray_Weak_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_c4c9(value) {
        return false;
    }
    *out =
        internal_UncheckedCast_T_244_7bf55::<Union_FixedArray_Weak_FixedArray, Union_FixedArray_Weak_ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_2c26(
    value: Tagged_HeapObjectReference,
    out: *mut Tagged_Union_FixedArray_Weak_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_8e55(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<HeapObjectReference, Union_FixedArray_Weak_ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_f22f(value: Tagged_MaybeObject, out: *mut Tagged_Union_FixedArray_Weak_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_cfb8(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<MaybeObject, Union_FixedArray_Weak_ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_779b(
    value: Tagged_Union_Smi_Weak_FixedArray,
    out: *mut Tagged_Union_FixedArray_Weak_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_8c4a(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<Union_Smi_Weak_FixedArray, Union_FixedArray_Weak_ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_4dc0(value: Tagged_6c12, out: *mut Tagged_Union_FixedArray_Weak_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_79e3(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<Union_Weak_FixedArray_Weak_ByteArray, Union_FixedArray_Weak_ByteArray>(
        value,
    );
    true
}

#[inline]
pub unsafe fn TryCast_ff8b(value: Tagged_Weak_HeapObject, out: *mut Tagged_Union_FixedArray_Weak_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_670b(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_2c159::<FixedArray, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_193a(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut Tagged_Union_FixedArray_Weak_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_f75e(value) {
        return false;
    }
    *out =
        internal_UncheckedCast_T_244_7bf55::<Union_FixedArray_Weak_FixedArray, Union_FixedArray_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_bf13(
    value: Tagged_HeapObjectReference,
    out: *mut Tagged_Union_FixedArray_Weak_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_584f(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<HeapObjectReference, Union_FixedArray_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_296c(value: Tagged_MaybeObject, out: *mut Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_f95a(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<MaybeObject, Union_FixedArray_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_0225(
    value: Tagged_Union_Smi_Weak_FixedArray,
    out: *mut Tagged_Union_FixedArray_Weak_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_254a(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<Union_Smi_Weak_FixedArray, Union_FixedArray_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_c75e(value: Tagged_6c12, out: *mut Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_6f38(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<Union_Weak_FixedArray_Weak_ByteArray, Union_FixedArray_Weak_FixedArray>(
        value,
    );
    true
}

#[inline]
pub unsafe fn TryCast_8214(value: Tagged_Weak_HeapObject, out: *mut Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_7708(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_2c159::<FixedArray, Weak<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_2138(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_87de(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_c5a15::<Union_ReadOnly_FixedArray_ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_375e(
    value: Tagged_Object,
    out: *mut internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_c81e(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_8da91::<Union_ReadOnly_FixedArray_ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_5bf6(
    value: Tagged_ReadOnly_HeapObject,
    out: *mut internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_c8d1(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2b889::<ReadOnly<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_9bfc(
    value: Tagged_Smi,
    out: *mut internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_9e05(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_56211::<ReadOnly<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_c73e(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_eed5(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_9502f::<Union_FixedArray_Weak_FixedArray, ReadOnly<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_1d37(
    value: Tagged_HeapObjectReference,
    out: *mut internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_a3fb(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_9502f::<HeapObjectReference, ReadOnly<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_2ea9(
    value: Tagged_Union_Smi_FixedArray,
    out: *mut internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_9d62(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_3f9b3::<
        internal_Union_e13b5<Smi, FixedArray>,
        Union_ReadOnly_FixedArray_ByteArray,
    >(value);
    true
}

#[inline]
pub unsafe fn TryCast_6f65(
    value: Tagged_MaybeObject,
    out: *mut internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_60ee(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_9502f::<MaybeObject, ReadOnly<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_d441(
    value: Tagged_Union_Smi_Weak_FixedArray,
    out: *mut internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ddc7(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_9502f::<Union_Smi_Weak_FixedArray, ReadOnly<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_d239(
    value: Tagged_Weak_HeapObject,
    out: *mut internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_f8fd(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_4b2d1::<ReadOnly<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ea1a(value: Tagged_HeapObject, out: *mut Tagged_5b2e) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_af0c(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_7da1b::<ReadOnly<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_fcb8(value: Tagged_Object, out: *mut Tagged_5b2e) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_a64a(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_cfdf5::<ReadOnly<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_091b(value: Tagged_ReadOnly_HeapObject, out: *mut Tagged_5b2e) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_c4d5(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2abf1::<ReadOnly<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_3ec8(value: Tagged_Smi, out: *mut Tagged_5b2e) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_4185(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_3bf1d::<ReadOnly<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_eb2b(value: Tagged_Union_FixedArray_Weak_FixedArray, out: *mut Tagged_5b2e) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ad43(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<Union_FixedArray_Weak_FixedArray, Union_2cbb>(value);
    true
}

#[inline]
pub unsafe fn TryCast_2b02(value: Tagged_HeapObjectReference, out: *mut Tagged_5b2e) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_405b(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<HeapObjectReference, Union_2cbb>(value);
    true
}

#[inline]
pub unsafe fn TryCast_7563(value: Tagged_Union_Smi_FixedArray, out: *mut Tagged_5b2e) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_5794(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_d768f::<ReadOnly<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_3b09(value: Tagged_MaybeObject, out: *mut Tagged_5b2e) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_dca0(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<MaybeObject, Union_2cbb>(value);
    true
}

#[inline]
pub unsafe fn TryCast_db5e(value: Tagged_Union_Smi_Weak_FixedArray, out: *mut Tagged_5b2e) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_1c0e(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<Union_Smi_Weak_FixedArray, Union_2cbb>(value);
    true
}

#[inline]
pub unsafe fn TryCast_cd1f(value: Tagged_6c12, out: *mut Tagged_5b2e) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_c1e1(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<Union_Weak_FixedArray_Weak_ByteArray, Union_2cbb>(value);
    true
}

#[inline]
pub unsafe fn TryCast_02a4(value: Tagged_Weak_HeapObject, out: *mut Tagged_5b2e) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_a740(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_2c159::<ReadOnly<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_98bd(value: Tagged_HeapObject, out: *mut Tagged_Union_Smi_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Union_Smi_FixedArray_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_f6b67::<internal_Union_e13b5<Smi, FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_629b(value: Tagged_Object, out: *mut Tagged_Union_Smi_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Union_Smi_FixedArray_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_822fb::<internal_Union_e13b5<Smi, FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_0687(value: Tagged_ReadOnly_HeapObject, out: *mut Tagged_Union_Smi_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_5559(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_ead9b::<internal_Union_e13b5<Smi, FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Union_Smi_FixedArray_Smi_Tagged(
    value: Tagged_Smi,
    out: *mut Tagged_Union_Smi_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Union_Smi_FixedArray_Smi(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_27123::<internal_Union_e13b5<Smi, FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_82f8(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut Tagged_Union_Smi_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_46b6(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<Union_FixedArray_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(
        value,
    );
    true
}

#[inline]
pub unsafe fn TryCast_1c24(value: Tagged_HeapObjectReference, out: *mut Tagged_Union_Smi_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_dc98(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<HeapObjectReference, internal_Union_e13b5<Smi, FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_c236(value: Tagged_Union_Smi_FixedArray, out: *mut Tagged_Union_Smi_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_703d(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_4cac1::<
        internal_Union_e13b5<Smi, FixedArray>,
        internal_Union_e13b5<Smi, FixedArray>,
    >(value);
    true
}

#[inline]
pub unsafe fn TryCast_a263(value: Tagged_MaybeObject, out: *mut Tagged_Union_Smi_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Union_Smi_FixedArray_MaybeObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<MaybeObject, internal_Union_e13b5<Smi, FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_0442(value: Tagged_Union_Smi_Weak_FixedArray, out: *mut Tagged_Union_Smi_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_f818(value) {
        return false;
    }
    *out =
        internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_3254(value: Tagged_Weak_HeapObject, out: *mut Tagged_Union_Smi_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_d00c(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_c2bbd::<internal_Union_e13b5<Smi, FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSAny_ClearedWeakValue_Tagged(
    value: Tagged_ClearedWeakValue,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSAny_ClearedWeakValue(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ClearedWeakValue_244_0b6e9::<JSAny>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSAny_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSAny_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_f6b67::<JSAny>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSAny_Object_Tagged(
    value: Tagged_Object,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSAny_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_822fb::<JSAny>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSAny_ReadOnly_HeapObject_Tagged(
    value: Tagged_ReadOnly_HeapObject,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSAny_ReadOnly_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_ead9b::<JSAny>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSAny_Smi_Tagged(
    value: Tagged_Smi,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSAny_Smi(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_27123::<JSAny>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSAny_22ad(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSAny_1c3d(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<Union_FixedArray_Weak_FixedArray, JSAny>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSAny_HeapObjectReference_Tagged(
    value: Tagged_HeapObjectReference,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSAny_HeapObjectReference(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<HeapObjectReference, JSAny>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSAny_82e6(
    value: Tagged_Union_Smi_FixedArray,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSAny_Union_Smi_FixedArray(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_4cac1::<internal_Union_e13b5<Smi, FixedArray>, JSAny>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSAny_MaybeObject_Tagged(
    value: Tagged_MaybeObject,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSAny_MaybeObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<MaybeObject, JSAny>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSAny_731a(
    value: Tagged_Union_Smi_Weak_FixedArray,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSAny_Union_Smi_Weak_FixedArray(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, JSAny>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSAny_Weak_HeapObject_Tagged(
    value: Tagged_Weak_HeapObject,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSAny_Weak_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_c2bbd::<JSAny>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSPrimitive_dc86(
    value: Tagged_ClearedWeakValue,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSPrimitive_ClearedWeakValue(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ClearedWeakValue_244_0b6e9::<JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSPrimitive_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSPrimitive_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_f6b67::<JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSPrimitive_Object_Tagged(
    value: Tagged_Object,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSPrimitive_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_822fb::<JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSPrimitive_45c3(
    value: Tagged_ReadOnly_HeapObject,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSPrimitive_ReadOnly_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_ead9b::<JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSPrimitive_Smi_Tagged(
    value: Tagged_Smi,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSPrimitive_Smi(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_27123::<JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSPrimitive_3c15(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSPrimitive_180b(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<Union_FixedArray_Weak_FixedArray, JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSPrimitive_4d08(
    value: Tagged_HeapObjectReference,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSPrimitive_HeapObjectReference(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<HeapObjectReference, JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSPrimitive_3dab(
    value: Tagged_Union_Smi_FixedArray,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSPrimitive_Union_Smi_FixedArray(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_4cac1::<internal_Union_e13b5<Smi, FixedArray>, JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSPrimitive_MaybeObject_Tagged(
    value: Tagged_MaybeObject,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSPrimitive_MaybeObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<MaybeObject, JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSPrimitive_67f8(
    value: Tagged_Union_Smi_Weak_FixedArray,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSPrimitive_d939(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSPrimitive_b382(
    value: Tagged_Weak_HeapObject,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSPrimitive_Weak_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_c2bbd::<JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Number_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_Number) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Number_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_f6b67::<internal_Union_e13b5<Smi, HeapNumber>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Number_Object_Tagged(value: Tagged_Object, out: *mut Tagged_Number) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Number_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_822fb::<internal_Union_e13b5<Smi, HeapNumber>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Number_59e1(value: Tagged_ReadOnly_HeapObject, out: *mut Tagged_Number) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Number_ReadOnly_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_ead9b::<internal_Union_e13b5<Smi, HeapNumber>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Number_Smi_Tagged(value: Tagged_Smi, out: *mut Tagged_Number) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Number_Smi(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_27123::<internal_Union_e13b5<Smi, HeapNumber>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Number_4f9e(value: Tagged_Union_FixedArray_Weak_FixedArray, out: *mut Tagged_Number) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Number_c215(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<Union_FixedArray_Weak_FixedArray, internal_Union_e13b5<Smi, HeapNumber>>(
        value,
    );
    true
}

#[inline]
pub unsafe fn TryCast_Number_69b8(value: Tagged_HeapObjectReference, out: *mut Tagged_Number) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Number_HeapObjectReference(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<HeapObjectReference, internal_Union_e13b5<Smi, HeapNumber>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Number_d6c6(value: Tagged_Union_Smi_FixedArray, out: *mut Tagged_Number) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Number_Union_Smi_FixedArray(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_4cac1::<
        internal_Union_e13b5<Smi, FixedArray>,
        internal_Union_e13b5<Smi, HeapNumber>,
    >(value);
    true
}

#[inline]
pub unsafe fn TryCast_Number_MaybeObject_Tagged(value: Tagged_MaybeObject, out: *mut Tagged_Number) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Number_MaybeObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<MaybeObject, internal_Union_e13b5<Smi, HeapNumber>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Number_b3bc(value: Tagged_Union_Smi_Weak_FixedArray, out: *mut Tagged_Number) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Number_Union_Smi_Weak_FixedArray(value) {
        return false;
    }
    *out =
        internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, HeapNumber>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Number_Weak_HeapObject_Tagged(value: Tagged_Weak_HeapObject, out: *mut Tagged_Number) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Number_Weak_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_c2bbd::<internal_Union_e13b5<Smi, HeapNumber>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_MaybeObject_24fc(value: Tagged_ClearedWeakValue, out: *mut Tagged_MaybeObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_MaybeObject_ClearedWeakValue(value) {
        return false;
    }
    *out = UncheckedCast_MaybeObject_ClearedWeakValue(value);
    true
}

#[inline]
pub unsafe fn TryCast_MaybeObject_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_MaybeObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_MaybeObject_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_MaybeObject_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_MaybeObject_Object_Tagged(value: Tagged_Object, out: *mut Tagged_MaybeObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_MaybeObject_Object(value) {
        return false;
    }
    *out = UncheckedCast_MaybeObject_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_MaybeObject_b01f(value: Tagged_ReadOnly_HeapObject, out: *mut Tagged_MaybeObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_MaybeObject_ReadOnly_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_MaybeObject_ReadOnly_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_MaybeObject_Smi_Tagged(value: Tagged_Smi, out: *mut Tagged_MaybeObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_MaybeObject_Smi(value) {
        return false;
    }
    *out = UncheckedCast_MaybeObject_Smi(value);
    true
}

#[inline]
pub unsafe fn TryCast_MaybeObject_02ca(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut Tagged_MaybeObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_MaybeObject_5e51(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_2c27b::<Union_FixedArray_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_MaybeObject_e300(value: Tagged_HeapObjectReference, out: *mut Tagged_MaybeObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_MaybeObject_HeapObjectReference(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_2c27b::<HeapObjectReference>(value);
    true
}

#[inline]
pub unsafe fn TryCast_MaybeObject_5824(value: Tagged_Union_Smi_FixedArray, out: *mut Tagged_MaybeObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_MaybeObject_Union_Smi_FixedArray(value) {
        return false;
    }
    *out = UncheckedCast_MaybeObject_Union_Smi_FixedArray(value);
    true
}

#[inline]
pub unsafe fn TryCast_MaybeObject_MaybeObject_Tagged(value: Tagged_MaybeObject, out: *mut Tagged_MaybeObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_MaybeObject_MaybeObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_2c27b::<MaybeObject>(value);
    true
}

#[inline]
pub unsafe fn TryCast_MaybeObject_69aa(value: Tagged_Union_Smi_Weak_FixedArray, out: *mut Tagged_MaybeObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_MaybeObject_486f(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_2c27b::<Union_Smi_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_MaybeObject_add0(value: Tagged_6c12, out: *mut Tagged_MaybeObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_MaybeObject_250c(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_2c27b::<Union_Weak_FixedArray_Weak_ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_MaybeObject_bb55(value: Tagged_Weak_HeapObject, out: *mut Tagged_MaybeObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_MaybeObject_Weak_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_MaybeObject_Weak_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_60c7(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_8643(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_f6b67::<Union_Smi_ReadOnly_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_1993(
    value: Tagged_Object,
    out: *mut internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_9eca(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_822fb::<Union_Smi_ReadOnly_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_591d(
    value: Tagged_ReadOnly_HeapObject,
    out: *mut internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_cd0e(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_ead9b::<Union_Smi_ReadOnly_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_5511(
    value: Tagged_Smi,
    out: *mut internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_62e8(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_27123::<Union_Smi_ReadOnly_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_2219(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_3aa1(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<Union_FixedArray_Weak_FixedArray, Union_Smi_ReadOnly_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ec2e(
    value: Tagged_HeapObjectReference,
    out: *mut internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_d225(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<HeapObjectReference, Union_Smi_ReadOnly_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_4ca2(
    value: Tagged_Union_Smi_FixedArray,
    out: *mut internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_66a6(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_4cac1::<internal_Union_e13b5<Smi, FixedArray>, Union_Smi_ReadOnly_FixedArray>(
        value,
    );
    true
}

#[inline]
pub unsafe fn TryCast_5eaa(
    value: Tagged_MaybeObject,
    out: *mut internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_61ef(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<MaybeObject, Union_Smi_ReadOnly_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_a6fa(
    value: Tagged_Union_Smi_Weak_FixedArray,
    out: *mut internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_0335(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, Union_Smi_ReadOnly_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_cad0(
    value: Tagged_Weak_HeapObject,
    out: *mut internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_243f(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_c2bbd::<Union_Smi_ReadOnly_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_0ea3(value: Tagged_HeapObject, out: *mut Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_bee3(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_7da1b::<Smi, Weak<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_4406(value: Tagged_Object, out: *mut Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Union_Smi_Weak_FixedArray_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_cfdf5::<Smi, Weak<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_7c23(value: Tagged_ReadOnly_HeapObject, out: *mut Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_6052(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2abf1::<Smi, Weak<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_2b12(value: Tagged_Smi, out: *mut Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Union_Smi_Weak_FixedArray_Smi(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_3bf1d::<Smi, Weak<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_a1ed(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut Tagged_Union_Smi_Weak_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_1cab(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<Union_FixedArray_Weak_FixedArray, Union_Smi_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_4090(value: Tagged_Union_Smi_FixedArray, out: *mut Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_b1ac(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_d768f::<Smi, Weak<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_8b20(value: Tagged_6c12, out: *mut Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_97af(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<Union_Weak_FixedArray_Weak_ByteArray, Union_Smi_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_0e9b(value: Tagged_Weak_HeapObject, out: *mut Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_22b9(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_2c159::<Smi, Weak<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_1657(value: Tagged_ClearedWeakValue, out: *mut Tagged_Union_Weak_FixedArray_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_a3ce(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ClearedWeakValue_244_163bd::<Weak<FixedArray>, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_a5d6(value: Tagged_HeapObject, out: *mut Tagged_Union_Weak_FixedArray_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_b786(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_7da1b::<Weak<FixedArray>, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_0658(value: Tagged_Object, out: *mut Tagged_Union_Weak_FixedArray_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_96a0(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_cfdf5::<Weak<FixedArray>, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ce27(
    value: Tagged_ReadOnly_HeapObject,
    out: *mut Tagged_Union_Weak_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_dfe2(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2abf1::<Weak<FixedArray>, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_1d8b(value: Tagged_Smi, out: *mut Tagged_Union_Weak_FixedArray_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_f3d2(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_3bf1d::<Weak<FixedArray>, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_825c(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut Tagged_Union_Weak_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_2749(value) {
        return false;
    }
    *out =
        internal_UncheckedCast_T_244_7bf55::<Union_FixedArray_Weak_FixedArray, Union_Weak_FixedArray_ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_7f0e(
    value: Tagged_HeapObjectReference,
    out: *mut Tagged_Union_Weak_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_26e1(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<HeapObjectReference, Union_Weak_FixedArray_ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_b3ad(
    value: Tagged_Union_Smi_FixedArray,
    out: *mut Tagged_Union_Weak_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_9693(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_d768f::<Weak<FixedArray>, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_50aa(value: Tagged_MaybeObject, out: *mut Tagged_Union_Weak_FixedArray_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_e120(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<MaybeObject, Union_Weak_FixedArray_ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_1e69(
    value: Tagged_Union_Smi_Weak_FixedArray,
    out: *mut Tagged_Union_Weak_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_f1a0(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<Union_Smi_Weak_FixedArray, Union_Weak_FixedArray_ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_b27e(value: Tagged_6c12, out: *mut Tagged_Union_Weak_FixedArray_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_84fc(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<Union_Weak_FixedArray_Weak_ByteArray, Union_Weak_FixedArray_ByteArray>(
        value,
    );
    true
}

#[inline]
pub unsafe fn TryCast_7130(value: Tagged_Weak_HeapObject, out: *mut Tagged_Union_Weak_FixedArray_ByteArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_f7af(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_2c159::<Weak<FixedArray>, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_9d21(value: Tagged_ClearedWeakValue, out: *mut Tagged_6c12) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4e93d::<Tagged_ClearedWeakValue, true>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ClearedWeakValue_244_163bd::<Weak<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_e146(value: Tagged_HeapObject, out: *mut Tagged_6c12) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4e93d::<Tagged_HeapObject, false>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_7da1b::<Weak<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_6008(value: Tagged_Object, out: *mut Tagged_6c12) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4e93d::<Tagged_Object, false>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_cfdf5::<Weak<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_7a0b(value: Tagged_ReadOnly_HeapObject, out: *mut Tagged_6c12) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4e93d::<Tagged_ReadOnly_HeapObject, false>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2abf1::<Weak<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_023f(value: Tagged_Smi, out: *mut Tagged_6c12) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4e93d::<Tagged_Smi, false>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_3bf1d::<Weak<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_35fb(value: Tagged_Union_FixedArray_Weak_FixedArray, out: *mut Tagged_6c12) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_9741(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<Union_FixedArray_Weak_FixedArray, Union_Weak_FixedArray_Weak_ByteArray>(
        value,
    );
    true
}

#[inline]
pub unsafe fn TryCast_a6ad(value: Tagged_Union_Smi_FixedArray, out: *mut Tagged_6c12) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4e93d::<Tagged_Union_Smi_FixedArray, false>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_d768f::<Weak<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_11ff(value: Tagged_6c12, out: *mut Tagged_6c12) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_b190(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<
        Union_Weak_FixedArray_Weak_ByteArray,
        Union_Weak_FixedArray_Weak_ByteArray,
    >(value);
    true
}

#[inline]
pub unsafe fn TryCast_58cd(value: Tagged_Weak_HeapObject, out: *mut Tagged_6c12) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_f58a(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_2c159::<Weak<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Weak_ByteArray_8249(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut internal_Tagged_91371<Weak<ByteArray>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Weak_ByteArray_7397(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b508f::<Union_FixedArray_Weak_FixedArray, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Weak_ByteArray_1336(
    value: Tagged_6c12,
    out: *mut internal_Tagged_91371<Weak<ByteArray>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Weak_ByteArray_554b(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b508f::<Union_Weak_FixedArray_Weak_ByteArray, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Weak_ByteArray_9a35(
    value: Tagged_Weak_HeapObject,
    out: *mut internal_Tagged_91371<Weak<ByteArray>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Weak_ByteArray_Weak_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_6901f::<ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Weak_FixedArray_afc3(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut internal_Tagged_91371<Weak<FixedArray>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Weak_FixedArray_c28a(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b508f::<Union_FixedArray_Weak_FixedArray, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Weak_FixedArray_da2d(
    value: Tagged_6c12,
    out: *mut internal_Tagged_91371<Weak<FixedArray>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Weak_FixedArray_da6a(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b508f::<Union_Weak_FixedArray_Weak_ByteArray, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Weak_FixedArray_c646(
    value: Tagged_Weak_HeapObject,
    out: *mut internal_Tagged_91371<Weak<FixedArray>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Weak_FixedArray_Weak_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Weak_HeapObject_244_6901f::<FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Weak_HeapObject_f3ec(value: Tagged_ClearedWeakValue, out: *mut Tagged_Weak_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<Tagged_ClearedWeakValue, HeapObject, true>(value) {
        return false;
    }
    *out = UncheckedCast_Weak_HeapObject_ClearedWeakValue(value);
    true
}

#[inline]
pub unsafe fn TryCast_Weak_HeapObject_f37c(value: Tagged_HeapObject, out: *mut Tagged_Weak_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<Tagged_HeapObject, HeapObject, false>(value) {
        return false;
    }
    *out = UncheckedCast_Weak_HeapObject_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_Weak_HeapObject_Object_Tagged(value: Tagged_Object, out: *mut Tagged_Weak_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<Tagged_Object, HeapObject, false>(value) {
        return false;
    }
    *out = UncheckedCast_Weak_HeapObject_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_Weak_HeapObject_38fb(
    value: Tagged_ReadOnly_HeapObject,
    out: *mut Tagged_Weak_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<Tagged_ReadOnly_HeapObject, HeapObject, false>(value) {
        return false;
    }
    *out = UncheckedCast_Weak_HeapObject_e4ce(value);
    true
}

#[inline]
pub unsafe fn TryCast_Weak_HeapObject_Smi_Tagged(value: Tagged_Smi, out: *mut Tagged_Weak_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<Tagged_Smi, HeapObject, false>(value) {
        return false;
    }
    *out = UncheckedCast_Weak_HeapObject_Smi(value);
    true
}

#[inline]
pub unsafe fn TryCast_Weak_HeapObject_d163(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    out: *mut Tagged_Weak_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Weak_HeapObject_0cc1(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_53fdb::<Union_FixedArray_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Weak_HeapObject_9884(
    value: Tagged_Union_Smi_FixedArray,
    out: *mut Tagged_Weak_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<Tagged_Union_Smi_FixedArray, HeapObject, false>(value) {
        return false;
    }
    *out = UncheckedCast_Weak_HeapObject_a413(value);
    true
}

#[inline]
pub unsafe fn TryCast_Weak_HeapObject_e3a9(value: Tagged_6c12, out: *mut Tagged_Weak_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Weak_HeapObject_f06f(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_53fdb::<Union_Weak_FixedArray_Weak_ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Weak_HeapObject_0362(value: Tagged_Weak_HeapObject, out: *mut Tagged_Weak_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Weak_HeapObject_Weak_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_Weak_HeapObject_Weak_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_const_LargePage_const_BasePage_BasePage_ref(
    value: *const BasePage,
    out: *mut *const LargePage,
) -> bool {
    if !internal_Is_BasePage_ref_222_8c2e7(value) {
        return false;
    }
    *out = value as *const LargePage;
    true
}

#[inline]
pub unsafe fn TryCast_const_LargePage_BasePage_BasePage_ref(value: *mut BasePage, out: *mut *const LargePage) -> bool {
    if !internal_Is_BasePage_ref_227_6d2e5(value) {
        return false;
    }
    *out = value as *const LargePage;
    true
}

#[inline]
pub unsafe fn TryCast_const_MutablePage_const_BasePage_BasePage_ref(
    value: *const BasePage,
    out: *mut *const MutablePage,
) -> bool {
    if !internal_Is_BasePage_ref_222_2ddc9(value) {
        return false;
    }
    *out = value as *const MutablePage;
    true
}

#[inline]
pub unsafe fn TryCast_const_MutablePage_BasePage_BasePage_ref(
    value: *mut BasePage,
    out: *mut *const MutablePage,
) -> bool {
    if !internal_Is_BasePage_ref_227_64c2d(value) {
        return false;
    }
    *out = value as *const MutablePage;
    true
}

#[inline]
pub unsafe fn TryCast_const_NormalPage_const_BasePage_BasePage_ref(
    value: *const BasePage,
    out: *mut *const NormalPage,
) -> bool {
    if !internal_Is_BasePage_ref_222_83bb5(value) {
        return false;
    }
    *out = value as *const NormalPage;
    true
}

#[inline]
pub unsafe fn TryCast_const_NormalPage_BasePage_BasePage_ref(
    value: *mut BasePage,
    out: *mut *const NormalPage,
) -> bool {
    if !internal_Is_BasePage_ref_227_3a6e3(value) {
        return false;
    }
    *out = value as *const NormalPage;
    true
}

#[inline]
pub unsafe fn TryCast_95b6(value: *const BasePage, out: *mut *const ReadOnlyPage) -> bool {
    if !internal_Is_BasePage_ref_222_0b559(value) {
        return false;
    }
    *out = value as *const ReadOnlyPage;
    true
}

#[inline]
pub unsafe fn TryCast_const_ReadOnlyPage_BasePage_BasePage_ref(
    value: *mut BasePage,
    out: *mut *const ReadOnlyPage,
) -> bool {
    if !internal_Is_BasePage_ref_227_b7f29(value) {
        return false;
    }
    *out = value as *const ReadOnlyPage;
    true
}

#[inline]
pub unsafe fn TryCast_LargePage_BasePage(value: *mut BasePage, out: *mut *mut LargePage) -> bool {
    if !internal_Is_BasePage_ref_227_6d2e5(value) {
        return false;
    }
    *out = value as *mut LargePage;
    true
}

#[inline]
pub unsafe fn TryCast_MutablePage_BasePage(value: *mut BasePage, out: *mut *mut MutablePage) -> bool {
    if !internal_Is_BasePage_ref_227_64c2d(value) {
        return false;
    }
    *out = value as *mut MutablePage;
    true
}

#[inline]
pub unsafe fn TryCast_NormalPage_BasePage_BasePage_ref(value: *mut BasePage, out: *mut *mut NormalPage) -> bool {
    if !internal_Is_BasePage_ref_227_3a6e3(value) {
        return false;
    }
    *out = value as *mut NormalPage;
    true
}

#[inline]
pub unsafe fn TryCast_ReadOnlyPage_BasePage_BasePage_ref(value: *mut BasePage, out: *mut *mut ReadOnlyPage) -> bool {
    if !internal_Is_BasePage_ref_227_b7f29(value) {
        return false;
    }
    *out = value as *mut ReadOnlyPage;
    true
}

#[inline]
pub unsafe fn TryCast_const_LargePage_const_BasePage(value: *const BasePage, out: *mut *const LargePage) -> bool {
    if !Is_const_LargePage_BasePage(value) {
        return false;
    }
    *out = value as *const LargePage;
    true
}

#[inline]
pub unsafe fn TryCast_const_LargePage_BasePage(value: *mut BasePage, out: *mut *const LargePage) -> bool {
    if !internal_Is_BasePage_ptr_237_4530b(value) {
        return false;
    }
    *out = value as *const LargePage;
    true
}

#[inline]
pub unsafe fn TryCast_const_MutablePage_const_BasePage(value: *const BasePage, out: *mut *const MutablePage) -> bool {
    if !Is_const_MutablePage_BasePage(value) {
        return false;
    }
    *out = value as *const MutablePage;
    true
}

#[inline]
pub unsafe fn TryCast_const_MutablePage_BasePage(value: *mut BasePage, out: *mut *const MutablePage) -> bool {
    if !internal_Is_BasePage_ptr_237_04d71(value) {
        return false;
    }
    *out = value as *const MutablePage;
    true
}

#[inline]
pub unsafe fn TryCast_const_NormalPage_const_BasePage(value: *const BasePage, out: *mut *const NormalPage) -> bool {
    if !Is_const_NormalPage_BasePage(value) {
        return false;
    }
    *out = value as *const NormalPage;
    true
}

#[inline]
pub unsafe fn TryCast_const_NormalPage_BasePage(value: *mut BasePage, out: *mut *const NormalPage) -> bool {
    if !internal_Is_BasePage_ptr_237_4429b(value) {
        return false;
    }
    *out = value as *const NormalPage;
    true
}

#[inline]
pub unsafe fn TryCast_210f(value: *const BasePage, out: *mut *const ReadOnlyPage) -> bool {
    if !Is_const_ReadOnlyPage_BasePage(value) {
        return false;
    }
    *out = value as *const ReadOnlyPage;
    true
}

#[inline]
pub unsafe fn TryCast_const_ReadOnlyPage_BasePage(value: *mut BasePage, out: *mut *const ReadOnlyPage) -> bool {
    if !internal_Is_BasePage_ptr_237_089b7(value) {
        return false;
    }
    *out = value as *const ReadOnlyPage;
    true
}

#[inline]
pub unsafe fn TryCast_NormalPage_BasePage(value: *mut BasePage, out: *mut *mut NormalPage) -> bool {
    if !internal_Is_BasePage_ptr_237_4429b(value) {
        return false;
    }
    *out = value as *mut NormalPage;
    true
}

#[inline]
pub unsafe fn TryCast_ReadOnlyPage_BasePage(value: *mut BasePage, out: *mut *mut ReadOnlyPage) -> bool {
    if !internal_Is_BasePage_ptr_237_089b7(value) {
        return false;
    }
    *out = value as *mut ReadOnlyPage;
    true
}

/// Check if a value holder is null -- used for Cast DCHECKs, so that null
/// handles pass the check.
#[inline]
pub unsafe fn NullOrIs_ByteArray_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ByteArray_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_ByteArray_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ByteArray_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_ByteArray_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ByteArray_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_ByteArray_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ByteArray_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_ByteArray_89cf(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ByteArray_679b(value)
}

#[inline]
pub unsafe fn NullOrIs_ByteArray_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ByteArray_HeapObjectReference(value)
}

#[inline]
pub unsafe fn NullOrIs_ByteArray_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ByteArray_Union_Smi_FixedArray(value)
}

#[inline]
pub unsafe fn NullOrIs_ByteArray_MaybeObject(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ByteArray_MaybeObject(value)
}

#[inline]
pub unsafe fn NullOrIs_ByteArray_d85c(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ByteArray_168a(value)
}

#[inline]
pub unsafe fn NullOrIs_ByteArray_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ByteArray_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_ClearedWeakValue_07b2(value: Tagged_ClearedWeakValue) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ClearedWeakValue_718e(value)
}

#[inline]
pub unsafe fn NullOrIs_ClearedWeakValue_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ClearedWeakValue_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_ClearedWeakValue_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ClearedWeakValue_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_ClearedWeakValue_9808(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ClearedWeakValue_1295(value)
}

#[inline]
pub unsafe fn NullOrIs_ClearedWeakValue_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ClearedWeakValue_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_ClearedWeakValue_68df(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ClearedWeakValue_fc88(value)
}

#[inline]
pub unsafe fn NullOrIs_ClearedWeakValue_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ClearedWeakValue_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_FieldType_MaybeObject(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_FieldType_MaybeObject(value)
}

#[inline]
pub unsafe fn NullOrIs_FieldType_Union_Smi_Map_Weak_Map(value: Tagged_Union_Smi_Map_Weak_Map) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_FieldType_Union_Smi_Map_Weak_Map(value)
}

#[inline]
pub unsafe fn NullOrIs_FixedArray_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_FixedArray_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_FixedArray_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_FixedArray_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_FixedArray_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_FixedArray_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_FixedArray_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_FixedArray_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_FixedArray_e993(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_FixedArray_1b5a(value)
}

#[inline]
pub unsafe fn NullOrIs_FixedArray_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_FixedArray_HeapObjectReference(value)
}

#[inline]
pub unsafe fn NullOrIs_FixedArray_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_FixedArray_Union_Smi_FixedArray(value)
}

#[inline]
pub unsafe fn NullOrIs_FixedArray_MaybeObject(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_FixedArray_MaybeObject(value)
}

#[inline]
pub unsafe fn NullOrIs_FixedArray_db65(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_FixedArray_7554(value)
}

#[inline]
pub unsafe fn NullOrIs_FixedArray_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_FixedArray_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_HeapObject_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_HeapObject_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_HeapObject_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_HeapObject_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_HeapObject_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_HeapObject_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_HeapObject_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_HeapObject_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_HeapObject_8b51(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_HeapObject_fb03(value)
}

#[inline]
pub unsafe fn NullOrIs_HeapObject_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_HeapObject_HeapObjectReference(value)
}

#[inline]
pub unsafe fn NullOrIs_HeapObject_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_aa0d9::<internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn NullOrIs_HeapObject_MaybeObject(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_HeapObject_MaybeObject(value)
}

#[inline]
pub unsafe fn NullOrIs_HeapObject_909d(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_HeapObject_2835(value)
}

#[inline]
pub unsafe fn NullOrIs_HeapObject_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_HeapObject_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Object_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Object_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Object_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Object_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_Object_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Object_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Object_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Object_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_Object_031c(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Object_3585(value)
}

#[inline]
pub unsafe fn NullOrIs_Object_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Object_HeapObjectReference(value)
}

#[inline]
pub unsafe fn NullOrIs_Object_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Object_Union_Smi_FixedArray(value)
}

#[inline]
pub unsafe fn NullOrIs_Object_MaybeObject(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Object_MaybeObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Object_Union_Smi_Weak_FixedArray(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Object_Union_Smi_Weak_FixedArray(value)
}

#[inline]
pub unsafe fn NullOrIs_Object_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Object_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_ReadOnly_ByteArray_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ReadOnly_ByteArray_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_ReadOnly_ByteArray_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ReadOnly_ByteArray_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_cc65(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_d13d(value)
}

#[inline]
pub unsafe fn NullOrIs_ReadOnly_ByteArray_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ReadOnly_ByteArray_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_94a5(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_6598(value)
}

#[inline]
pub unsafe fn NullOrIs_a1d9(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_fb11(value)
}

#[inline]
pub unsafe fn NullOrIs_3bd4(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_cceb(value)
}

#[inline]
pub unsafe fn NullOrIs_ReadOnly_ByteArray_MaybeObject(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ReadOnly_ByteArray_MaybeObject(value)
}

#[inline]
pub unsafe fn NullOrIs_1a09(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_d997(value)
}

#[inline]
pub unsafe fn NullOrIs_b981(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_d76c(value)
}

#[inline]
pub unsafe fn NullOrIs_ReadOnly_FixedArray_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ReadOnly_FixedArray_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_ReadOnly_FixedArray_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ReadOnly_FixedArray_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_6ca1(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_4725(value)
}

#[inline]
pub unsafe fn NullOrIs_ReadOnly_FixedArray_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ReadOnly_FixedArray_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_4567(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_701d(value)
}

#[inline]
pub unsafe fn NullOrIs_ccd0(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_a4db(value)
}

#[inline]
pub unsafe fn NullOrIs_f8c5(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_0d47(value)
}

#[inline]
pub unsafe fn NullOrIs_ReadOnly_FixedArray_MaybeObject(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ReadOnly_FixedArray_MaybeObject(value)
}

#[inline]
pub unsafe fn NullOrIs_dc69(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ff08(value)
}

#[inline]
pub unsafe fn NullOrIs_41e5(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_fbd9(value)
}

#[inline]
pub unsafe fn NullOrIs_ReadOnly_HeapObject_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ReadOnly_HeapObject_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_ReadOnly_HeapObject_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ReadOnly_HeapObject_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_f43a(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_c248(value)
}

#[inline]
pub unsafe fn NullOrIs_ReadOnly_HeapObject_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ReadOnly_HeapObject_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_f53e(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_3b6d(value)
}

#[inline]
pub unsafe fn NullOrIs_633e(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_57f8(value)
}

#[inline]
pub unsafe fn NullOrIs_b124(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_4233(value)
}

#[inline]
pub unsafe fn NullOrIs_ReadOnly_HeapObject_MaybeObject(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ReadOnly_HeapObject_MaybeObject(value)
}

#[inline]
pub unsafe fn NullOrIs_d442(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_2bcc(value)
}

#[inline]
pub unsafe fn NullOrIs_da83(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_0832(value)
}

#[inline]
pub unsafe fn NullOrIs_Smi_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Smi_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Smi_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Smi_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Smi_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Smi_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_Smi_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_e82f9::<internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn NullOrIs_Smi_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Smi_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_3739(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_e811(value)
}

#[inline]
pub unsafe fn NullOrIs_e8b3(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_24be(value)
}

#[inline]
pub unsafe fn NullOrIs_404e(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ac1b(value)
}

#[inline]
pub unsafe fn NullOrIs_Union_FixedArray_ByteArray_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Union_FixedArray_ByteArray_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_f5e4(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_4c9c(value)
}

#[inline]
pub unsafe fn NullOrIs_ba5a(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_eb29(value)
}

#[inline]
pub unsafe fn NullOrIs_50e7(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_b6be(value)
}

#[inline]
pub unsafe fn NullOrIs_8a3d(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_2502(value)
}

#[inline]
pub unsafe fn NullOrIs_1d0e(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_4662(value)
}

#[inline]
pub unsafe fn NullOrIs_8100(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_53c3(value)
}

#[inline]
pub unsafe fn NullOrIs_7a7e(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_c4c9(value)
}

#[inline]
pub unsafe fn NullOrIs_85a7(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_8e55(value)
}

#[inline]
pub unsafe fn NullOrIs_7bbd(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_cfb8(value)
}

#[inline]
pub unsafe fn NullOrIs_50eb(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_8c4a(value)
}

#[inline]
pub unsafe fn NullOrIs_9da5(value: Tagged_6c12) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_79e3(value)
}

#[inline]
pub unsafe fn NullOrIs_36d6(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_670b(value)
}

#[inline]
pub unsafe fn NullOrIs_a2f5(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_f75e(value)
}

#[inline]
pub unsafe fn NullOrIs_6331(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_584f(value)
}

#[inline]
pub unsafe fn NullOrIs_a0a8(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_f95a(value)
}

#[inline]
pub unsafe fn NullOrIs_9c66(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_254a(value)
}

#[inline]
pub unsafe fn NullOrIs_872d(value: Tagged_6c12) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_6f38(value)
}

#[inline]
pub unsafe fn NullOrIs_f5dd(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_7708(value)
}

#[inline]
pub unsafe fn NullOrIs_a390(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_87de(value)
}

#[inline]
pub unsafe fn NullOrIs_9f47(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_c81e(value)
}

#[inline]
pub unsafe fn NullOrIs_933a(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_c8d1(value)
}

#[inline]
pub unsafe fn NullOrIs_277f(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_9e05(value)
}

#[inline]
pub unsafe fn NullOrIs_5bd4(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_eed5(value)
}

#[inline]
pub unsafe fn NullOrIs_bde2(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_a3fb(value)
}

#[inline]
pub unsafe fn NullOrIs_7b3b(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_9d62(value)
}

#[inline]
pub unsafe fn NullOrIs_d5fe(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_60ee(value)
}

#[inline]
pub unsafe fn NullOrIs_e2ec(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ddc7(value)
}

#[inline]
pub unsafe fn NullOrIs_94b7(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_f8fd(value)
}

#[inline]
pub unsafe fn NullOrIs_8043(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_af0c(value)
}

#[inline]
pub unsafe fn NullOrIs_3305(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_a64a(value)
}

#[inline]
pub unsafe fn NullOrIs_a669(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_c4d5(value)
}

#[inline]
pub unsafe fn NullOrIs_ad33(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_4185(value)
}

#[inline]
pub unsafe fn NullOrIs_0f49(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ad43(value)
}

#[inline]
pub unsafe fn NullOrIs_fbd7(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_405b(value)
}

#[inline]
pub unsafe fn NullOrIs_1649(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_5794(value)
}

#[inline]
pub unsafe fn NullOrIs_10cb(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_dca0(value)
}

#[inline]
pub unsafe fn NullOrIs_ec58(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_1c0e(value)
}

#[inline]
pub unsafe fn NullOrIs_7117(value: Tagged_6c12) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_c1e1(value)
}

#[inline]
pub unsafe fn NullOrIs_9984(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_a740(value)
}

#[inline]
pub unsafe fn NullOrIs_Union_Smi_FixedArray_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Union_Smi_FixedArray_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Union_Smi_FixedArray_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Union_Smi_FixedArray_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_06d2(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_5559(value)
}

#[inline]
pub unsafe fn NullOrIs_Union_Smi_FixedArray_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Union_Smi_FixedArray_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_82ac(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_46b6(value)
}

#[inline]
pub unsafe fn NullOrIs_8054(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_dc98(value)
}

#[inline]
pub unsafe fn NullOrIs_71c8(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_703d(value)
}

#[inline]
pub unsafe fn NullOrIs_Union_Smi_FixedArray_MaybeObject(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Union_Smi_FixedArray_MaybeObject(value)
}

#[inline]
pub unsafe fn NullOrIs_6e12(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_f818(value)
}

#[inline]
pub unsafe fn NullOrIs_bdf2(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_d00c(value)
}

#[inline]
pub unsafe fn NullOrIs_JSAny_ClearedWeakValue(value: Tagged_ClearedWeakValue) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSAny_ClearedWeakValue(value)
}

#[inline]
pub unsafe fn NullOrIs_JSAny_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSAny_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_JSAny_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSAny_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_JSAny_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSAny_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_JSAny_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSAny_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_JSAny_b8b9(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSAny_1c3d(value)
}

#[inline]
pub unsafe fn NullOrIs_JSAny_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSAny_HeapObjectReference(value)
}

#[inline]
pub unsafe fn NullOrIs_JSAny_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSAny_Union_Smi_FixedArray(value)
}

#[inline]
pub unsafe fn NullOrIs_JSAny_MaybeObject(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSAny_MaybeObject(value)
}

#[inline]
pub unsafe fn NullOrIs_JSAny_Union_Smi_Weak_FixedArray(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSAny_Union_Smi_Weak_FixedArray(value)
}

#[inline]
pub unsafe fn NullOrIs_JSAny_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSAny_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_JSPrimitive_ClearedWeakValue(value: Tagged_ClearedWeakValue) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSPrimitive_ClearedWeakValue(value)
}

#[inline]
pub unsafe fn NullOrIs_JSPrimitive_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSPrimitive_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_JSPrimitive_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSPrimitive_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_JSPrimitive_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSPrimitive_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_JSPrimitive_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSPrimitive_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_JSPrimitive_f442(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSPrimitive_180b(value)
}

#[inline]
pub unsafe fn NullOrIs_JSPrimitive_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSPrimitive_HeapObjectReference(value)
}

#[inline]
pub unsafe fn NullOrIs_JSPrimitive_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSPrimitive_Union_Smi_FixedArray(value)
}

#[inline]
pub unsafe fn NullOrIs_JSPrimitive_MaybeObject(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSPrimitive_MaybeObject(value)
}

#[inline]
pub unsafe fn NullOrIs_JSPrimitive_e78d(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSPrimitive_d939(value)
}

#[inline]
pub unsafe fn NullOrIs_JSPrimitive_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSPrimitive_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Number_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Number_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Number_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Number_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_Number_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Number_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Number_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Number_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_Number_3d11(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Number_c215(value)
}

#[inline]
pub unsafe fn NullOrIs_Number_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Number_HeapObjectReference(value)
}

#[inline]
pub unsafe fn NullOrIs_Number_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Number_Union_Smi_FixedArray(value)
}

#[inline]
pub unsafe fn NullOrIs_Number_MaybeObject(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Number_MaybeObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Number_Union_Smi_Weak_FixedArray(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Number_Union_Smi_Weak_FixedArray(value)
}

#[inline]
pub unsafe fn NullOrIs_Number_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Number_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_MaybeObject_ClearedWeakValue(value: Tagged_ClearedWeakValue) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_MaybeObject_ClearedWeakValue(value)
}

#[inline]
pub unsafe fn NullOrIs_MaybeObject_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_MaybeObject_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_MaybeObject_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_MaybeObject_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_MaybeObject_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_MaybeObject_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_MaybeObject_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_MaybeObject_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_MaybeObject_3e21(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_MaybeObject_5e51(value)
}

#[inline]
pub unsafe fn NullOrIs_MaybeObject_HeapObjectReference(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_MaybeObject_HeapObjectReference(value)
}

#[inline]
pub unsafe fn NullOrIs_MaybeObject_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_MaybeObject_Union_Smi_FixedArray(value)
}

#[inline]
pub unsafe fn NullOrIs_MaybeObject_MaybeObject(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_MaybeObject_MaybeObject(value)
}

#[inline]
pub unsafe fn NullOrIs_MaybeObject_802b(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_MaybeObject_486f(value)
}

#[inline]
pub unsafe fn NullOrIs_MaybeObject_aebe(value: Tagged_6c12) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_MaybeObject_250c(value)
}

#[inline]
pub unsafe fn NullOrIs_MaybeObject_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_MaybeObject_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_a6f0(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_8643(value)
}

#[inline]
pub unsafe fn NullOrIs_5dbb(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_9eca(value)
}

#[inline]
pub unsafe fn NullOrIs_9cce(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_cd0e(value)
}

#[inline]
pub unsafe fn NullOrIs_bf5e(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_62e8(value)
}

#[inline]
pub unsafe fn NullOrIs_a0ed(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_3aa1(value)
}

#[inline]
pub unsafe fn NullOrIs_aa4d(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_d225(value)
}

#[inline]
pub unsafe fn NullOrIs_5a1e(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_66a6(value)
}

#[inline]
pub unsafe fn NullOrIs_1e01(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_61ef(value)
}

#[inline]
pub unsafe fn NullOrIs_4e9e(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_0335(value)
}

#[inline]
pub unsafe fn NullOrIs_5ab3(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_243f(value)
}

#[inline]
pub unsafe fn NullOrIs_fab3(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_bee3(value)
}

#[inline]
pub unsafe fn NullOrIs_Union_Smi_Weak_FixedArray_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Union_Smi_Weak_FixedArray_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_3ec1(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_6052(value)
}

#[inline]
pub unsafe fn NullOrIs_Union_Smi_Weak_FixedArray_Smi(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Union_Smi_Weak_FixedArray_Smi(value)
}

#[inline]
pub unsafe fn NullOrIs_65f4(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_1cab(value)
}

#[inline]
pub unsafe fn NullOrIs_169c(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_b1ac(value)
}

#[inline]
pub unsafe fn NullOrIs_c9ee(value: Tagged_6c12) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_97af(value)
}

#[inline]
pub unsafe fn NullOrIs_7327(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_22b9(value)
}

#[inline]
pub unsafe fn NullOrIs_7a09(value: Tagged_ClearedWeakValue) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_a3ce(value)
}

#[inline]
pub unsafe fn NullOrIs_9060(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_b786(value)
}

#[inline]
pub unsafe fn NullOrIs_65ad(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_96a0(value)
}

#[inline]
pub unsafe fn NullOrIs_1ef3(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_dfe2(value)
}

#[inline]
pub unsafe fn NullOrIs_ab7f(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_f3d2(value)
}

#[inline]
pub unsafe fn NullOrIs_a66f(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_2749(value)
}

#[inline]
pub unsafe fn NullOrIs_c88f(value: Tagged_HeapObjectReference) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_26e1(value)
}

#[inline]
pub unsafe fn NullOrIs_91ce(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_9693(value)
}

#[inline]
pub unsafe fn NullOrIs_ce9c(value: Tagged_MaybeObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_e120(value)
}

#[inline]
pub unsafe fn NullOrIs_7425(value: Tagged_Union_Smi_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_f1a0(value)
}

#[inline]
pub unsafe fn NullOrIs_6fbe(value: Tagged_6c12) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_84fc(value)
}

#[inline]
pub unsafe fn NullOrIs_e456(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_f7af(value)
}

#[inline]
pub unsafe fn NullOrIs_6d16(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_9741(value)
}

#[inline]
pub unsafe fn NullOrIs_b563(value: Tagged_6c12) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_b190(value)
}

#[inline]
pub unsafe fn NullOrIs_759b(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_f58a(value)
}

#[inline]
pub unsafe fn NullOrIs_Weak_ByteArray_68f3(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Weak_ByteArray_7397(value)
}

#[inline]
pub unsafe fn NullOrIs_Weak_ByteArray_9a5f(value: Tagged_6c12) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Weak_ByteArray_554b(value)
}

#[inline]
pub unsafe fn NullOrIs_Weak_ByteArray_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Weak_ByteArray_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Weak_FixedArray_e4df(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Weak_FixedArray_c28a(value)
}

#[inline]
pub unsafe fn NullOrIs_Weak_FixedArray_cc26(value: Tagged_6c12) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Weak_FixedArray_da6a(value)
}

#[inline]
pub unsafe fn NullOrIs_Weak_FixedArray_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Weak_FixedArray_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Weak_HeapObject_c22c(value: Tagged_Union_FixedArray_Weak_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Weak_HeapObject_0cc1(value)
}

#[inline]
pub unsafe fn NullOrIs_Weak_HeapObject_154b(value: Tagged_6c12) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Weak_HeapObject_f06f(value)
}

#[inline]
pub unsafe fn NullOrIs_Weak_HeapObject_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Weak_HeapObject_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_TrustedByteArray_TrustedObject(value: Handle<TrustedObject>) -> bool {
    value.base.is_null() || Is_TrustedByteArray_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_TrustedByteArray_TrustedObject_DirectHandle_TrustedObject(
    value: DirectHandle<TrustedObject>,
) -> bool {
    value.is_null() || Is_TrustedByteArray_TrustedObject_DirectHandle_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_TrustedByteArray_TrustedObject_MaybeHandle_TrustedObject(
    value: MaybeHandle<TrustedObject>,
) -> bool {
    let mut handle = Handle::<TrustedObject>::new();
    !value.internal_ToHandle_T_const_64_1503d(&raw mut handle) || Is_TrustedByteArray_TrustedObject(handle)
}

#[inline]
pub unsafe fn NullOrIs_TrustedByteArray_TrustedObject_MaybeDirectHandle_TrustedObject(
    value: MaybeDirectHandle<TrustedObject>,
) -> bool {
    let mut handle = DirectHandle::<TrustedObject>::new();
    !value.internal_ToHandle_T_const_282_87837(&raw mut handle)
        || Is_TrustedByteArray_TrustedObject_DirectHandle_TrustedObject(handle)
}

pub unsafe fn NullOrIs_const_MutablePage_const_BasePage(value: *const BasePage) -> bool {
    internal_Is_BasePage_ref_222_2ddc9(value)
}

pub unsafe fn NullOrIs_const_NormalPage_const_BasePage_BasePage_ref(value: *const BasePage) -> bool {
    internal_Is_BasePage_ref_222_83bb5(value)
}

pub unsafe fn NullOrIs_a326(value: *const BasePage) -> bool { internal_Is_BasePage_ref_222_0b559(value) }

pub unsafe fn NullOrIs_const_LargePage_const_BasePage(value: *const BasePage) -> bool {
    value.is_null() || internal_Is_BasePage_ref_222_8c2e7(value)
}

pub unsafe fn NullOrIs_const_NormalPage_const_BasePage(value: *const BasePage) -> bool {
    value.is_null() || internal_Is_BasePage_ref_222_83bb5(value)
}

pub unsafe fn NullOrIs_58ab(value: *const BasePage) -> bool {
    value.is_null() || internal_Is_BasePage_ref_222_0b559(value)
}

/// `SbxCast<T>(value)` casts `value` to a tagged object of trusted type `T`,
/// with a sandbox-only dynamic type check ensuring that `value` is a tagged
/// object of type `T`. This is required for security when the object was
/// obtained from an untrusted source AND the TPT tag is shared among multiple
/// types (1:N mapping). Null-valued holders are allowed.
#[inline]
pub unsafe fn SbxCast_TrustedByteArray_905a(
    value: DirectHandle<TrustedObject>,
    loc: SourceLocation,
) -> DirectHandle<TrustedByteArray> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(
        NullOrIs_TrustedByteArray_TrustedObject_DirectHandle_TrustedObject(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    UncheckedCast_128::<TrustedObject, TrustedByteArray>(value)
}

#[inline]
pub unsafe fn SbxCast_TrustedByteArray_ed7f(
    value: Handle<TrustedObject>,
    loc: SourceLocation,
) -> Handle<TrustedByteArray> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(NullOrIs_TrustedByteArray_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast::<TrustedObject, TrustedByteArray>(value)
}

#[inline]
pub unsafe fn SbxCast_TrustedByteArray_a66b(
    value: MaybeDirectHandle<TrustedObject>,
    loc: SourceLocation,
) -> MaybeDirectHandle<TrustedByteArray> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(
        NullOrIs_TrustedByteArray_TrustedObject_MaybeDirectHandle_TrustedObject(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    UncheckedCast_172::<TrustedObject>(value)
}

#[inline]
pub unsafe fn SbxCast_TrustedByteArray_c5f6(
    value: MaybeHandle<TrustedObject>,
    loc: SourceLocation,
) -> MaybeHandle<TrustedByteArray> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(
        NullOrIs_TrustedByteArray_TrustedObject_MaybeHandle_TrustedObject(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    crate::src::handles::maybe_handles::UncheckedCast::<TrustedObject, TrustedByteArray>(value)
}

/// `OutsideSandboxCast<T>(value)` casts `value` from an untrusted static type to
/// a tagged object of trusted type `T`, with a sandbox-only check that `value`
/// lives outside of the sandbox followed by a dynamic type check ensuring that
/// `value` is of type `T`. Null-valued holders are allowed.
#[inline]
pub unsafe fn OutsideSandboxCast_TrustedByteArray_1f31(
    value: DirectHandle<HeapObject>,
    loc: SourceLocation,
) -> DirectHandle<TrustedByteArray> {
    // Dereference the handle before SBXCHECK's DisallowSandboxAccess scope: if
    // `value` points to an in-sandbox object, `operator*`'s slow-DCHECK
    // validation reads its in-sandbox MemoryChunk header.
    if !value.is_null() {
        OutsideSandboxCast_TrustedByteArray_554d(value.internal_op_deref_const_e170f(), loc);
    }
    UncheckedCast_128::<HeapObject, TrustedByteArray>(value)
}

#[inline]
pub unsafe fn OutsideSandboxCast_TrustedByteArray_774f(
    value: Handle<HeapObject>,
    loc: SourceLocation,
) -> Handle<TrustedByteArray> {
    // Dereference the handle before SBXCHECK's DisallowSandboxAccess scope: if
    // `value` points to an in-sandbox object, `operator*`'s slow-DCHECK
    // validation reads its in-sandbox MemoryChunk header.
    if !value.base.is_null() {
        OutsideSandboxCast_TrustedByteArray_554d(value.internal_op_deref_const_34859(), loc);
    }
    UncheckedCast::<HeapObject, TrustedByteArray>(value)
}

#[inline]
pub unsafe fn OutsideSandboxCast_TrustedByteArray_1022(
    value: MaybeDirectHandle<HeapObject>,
    loc: SourceLocation,
) -> MaybeDirectHandle<TrustedByteArray> {
    if !value.is_null() {
        OutsideSandboxCast_TrustedByteArray_554d(value.ToHandleChecked().internal_op_deref_const_e170f(), loc);
    }
    UncheckedCast_172::<HeapObject>(value)
}

#[inline]
pub unsafe fn OutsideSandboxCast_TrustedByteArray_12b8(
    value: MaybeHandle<HeapObject>,
    loc: SourceLocation,
) -> MaybeHandle<TrustedByteArray> {
    if !value.base.is_null() {
        OutsideSandboxCast_TrustedByteArray_554d(value.ToHandleChecked().internal_op_deref_const_34859(), loc);
    }
    crate::src::handles::maybe_handles::UncheckedCast::<HeapObject, TrustedByteArray>(value)
}

#[inline]
pub unsafe fn OutsideSandboxCast_TrustedByteArray_554d(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject> {
    // Verify that `value` lives outside the sandbox before trusting its Map.
    rt::check!(OutsideSandbox(value.base.ptr()), V8_Fatal, c"OutsideSandbox(value.ptr())");
    rt::check!(Is_TrustedByteArray_HeapObject(value), V8_Fatal, c"Is<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedByteArray>(value)
}

#[inline]
pub unsafe fn OutsideSandboxCast_TrustedByteArray_Object_Handle(
    value: Handle<Object>,
    loc: SourceLocation,
) -> Handle<TrustedByteArray> {
    // Dereference the handle before SBXCHECK's DisallowSandboxAccess scope: if
    // `value` points to an in-sandbox object, `operator*`'s slow-DCHECK
    // validation reads its in-sandbox MemoryChunk header.
    if !value.base.is_null() {
        OutsideSandboxCast_TrustedByteArray_Object_Tagged(value.internal_op_deref_const_2e33d(), loc);
    }
    UncheckedCast::<Object, TrustedByteArray>(value)
}

#[inline]
pub unsafe fn OutsideSandboxCast_TrustedByteArray_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject> {
    // Verify that `value` lives outside the sandbox before trusting its Map.
    rt::check!(OutsideSandbox(value.base.ptr()), V8_Fatal, c"OutsideSandbox(value.ptr())");
    rt::check!(Is_TrustedByteArray_Object(value), V8_Fatal, c"Is<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_56155::<TrustedByteArray>(value)
}

#[inline]
pub unsafe fn SbxCast_const_MutablePage_const_BasePage(
    from: *const BasePage,
    loc: SourceLocation,
) -> *const MutablePage {
    rt::check!(NullOrIs_const_MutablePage_const_BasePage(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const MutablePage
}

#[inline]
pub unsafe fn SbxCast_const_MutablePage_BasePage_BasePage_ref(
    from: *mut BasePage,
    loc: SourceLocation,
) -> *const MutablePage {
    rt::check!(internal_NullOrIs_BasePage_ref_352_76d3d(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const MutablePage
}

#[inline]
pub unsafe fn SbxCast_const_NormalPage_const_BasePage_BasePage_ref(
    from: *const BasePage,
    loc: SourceLocation,
) -> *const NormalPage {
    rt::check!(NullOrIs_const_NormalPage_const_BasePage_BasePage_ref(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const NormalPage
}

#[inline]
pub unsafe fn SbxCast_const_NormalPage_BasePage_BasePage_ref(
    from: *mut BasePage,
    loc: SourceLocation,
) -> *const NormalPage {
    rt::check!(internal_NullOrIs_BasePage_ref_352_16bcd(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const NormalPage
}

#[inline]
pub unsafe fn SbxCast_a0d8(from: *const BasePage, loc: SourceLocation) -> *const ReadOnlyPage {
    rt::check!(NullOrIs_a326(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const ReadOnlyPage
}

#[inline]
pub unsafe fn SbxCast_const_ReadOnlyPage_BasePage_BasePage_ref(
    from: *mut BasePage,
    loc: SourceLocation,
) -> *const ReadOnlyPage {
    rt::check!(internal_NullOrIs_BasePage_ref_352_d2701(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const ReadOnlyPage
}

#[inline]
pub unsafe fn SbxCast_MutablePage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *mut MutablePage {
    rt::check!(internal_NullOrIs_BasePage_ref_352_76d3d(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut MutablePage
}

#[inline]
pub unsafe fn SbxCast_NormalPage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *mut NormalPage {
    rt::check!(internal_NullOrIs_BasePage_ref_352_16bcd(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut NormalPage
}

#[inline]
pub unsafe fn SbxCast_ReadOnlyPage_BasePage_BasePage_ref(
    from: *mut BasePage,
    loc: SourceLocation,
) -> *mut ReadOnlyPage {
    rt::check!(internal_NullOrIs_BasePage_ref_352_d2701(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut ReadOnlyPage
}

#[inline]
pub unsafe fn SbxCast_const_LargePage_const_BasePage(from: *const BasePage, loc: SourceLocation) -> *const LargePage {
    rt::check!(NullOrIs_const_LargePage_const_BasePage(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const LargePage
}

#[inline]
pub unsafe fn SbxCast_const_LargePage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *const LargePage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_7a8f5(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const LargePage
}

#[inline]
pub unsafe fn SbxCast_const_MutablePage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *const MutablePage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_94d3b(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const MutablePage
}

#[inline]
pub unsafe fn SbxCast_const_NormalPage_const_BasePage(from: *const BasePage, loc: SourceLocation) -> *const NormalPage {
    rt::check!(NullOrIs_const_NormalPage_const_BasePage(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const NormalPage
}

#[inline]
pub unsafe fn SbxCast_const_NormalPage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *const NormalPage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_ae57f(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const NormalPage
}

#[inline]
pub unsafe fn SbxCast_1c84(from: *const BasePage, loc: SourceLocation) -> *const ReadOnlyPage {
    rt::check!(NullOrIs_58ab(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const ReadOnlyPage
}

#[inline]
pub unsafe fn SbxCast_const_ReadOnlyPage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *const ReadOnlyPage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_cbac3(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const ReadOnlyPage
}

#[inline]
pub unsafe fn SbxCast_ReadOnlyPage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *mut ReadOnlyPage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_cbac3(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut ReadOnlyPage
}

/// `CheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
/// with a always-on dynamic type check ensuring that `value` is a tagged object
/// of type `T`. Null-valued holders are allowed.
#[inline]
pub unsafe fn CheckedCast_ByteArray_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_ByteArray_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_ByteArray_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_ByteArray_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_56155::<ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_ByteArray_7ffb(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_ByteArray_ReadOnly_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_d7d99::<ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_ByteArray_Smi_Tagged(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_ByteArray_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_fd9d3::<ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_ByteArray_f1fc(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_ByteArray_89cf(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_ByteArray_1b91(
    value: Tagged_HeapObjectReference,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_ByteArray_HeapObjectReference(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_bf3e3::<HeapObjectReference, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_ByteArray_14e3(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_ByteArray_Union_Smi_FixedArray(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, FixedArray>, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_ByteArray_MaybeObject_Tagged(
    value: Tagged_MaybeObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_ByteArray_MaybeObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_bf3e3::<MaybeObject, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_ByteArray_3427(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_ByteArray_d85c(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_bf3e3::<Union_Smi_Weak_FixedArray, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_ByteArray_Weak_HeapObject_Tagged(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_ByteArray_Weak_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_440ef::<ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_ClearedWeakValue_cece(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    rt::check!(NullOrIs_ClearedWeakValue_07b2(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_ClearedWeakValue_663a(value)
}

#[inline]
pub unsafe fn CheckedCast_ClearedWeakValue_758d(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    rt::check!(NullOrIs_ClearedWeakValue_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_ClearedWeakValue_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_ClearedWeakValue_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    rt::check!(NullOrIs_ClearedWeakValue_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_ClearedWeakValue_Object(value)
}

#[inline]
pub unsafe fn CheckedCast_ClearedWeakValue_0c10(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    rt::check!(NullOrIs_ClearedWeakValue_9808(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_ClearedWeakValue_0ec9(value)
}

#[inline]
pub unsafe fn CheckedCast_ClearedWeakValue_Smi_Tagged(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    rt::check!(NullOrIs_ClearedWeakValue_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_ClearedWeakValue_Smi(value)
}

#[inline]
pub unsafe fn CheckedCast_ClearedWeakValue_458c(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    rt::check!(NullOrIs_ClearedWeakValue_68df(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_ClearedWeakValue_95e3(value)
}

#[inline]
pub unsafe fn CheckedCast_ClearedWeakValue_4d54(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    rt::check!(NullOrIs_ClearedWeakValue_Weak_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_ClearedWeakValue_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_FieldType_MaybeObject_Tagged(
    value: Tagged_MaybeObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FieldType, Tagged_Object> {
    rt::check!(NullOrIs_FieldType_MaybeObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_2e9d3::<HeapObject>(value)
}

#[inline]
pub unsafe fn CheckedCast_FieldType_c916(
    value: Tagged_Union_Smi_Map_Weak_Map,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FieldType, Tagged_Object> {
    rt::check!(NullOrIs_FieldType_Union_Smi_Map_Weak_Map(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_2e9d3::<Map>(value)
}

#[inline]
pub unsafe fn CheckedCast_FixedArray_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_FixedArray_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_FixedArray_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_FixedArray_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_56155::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_FixedArray_531f(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_FixedArray_ReadOnly_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_d7d99::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_FixedArray_Smi_Tagged(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_FixedArray_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_fd9d3::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_FixedArray_4da8(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_FixedArray_e993(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_bf3e3::<Union_FixedArray_Weak_FixedArray, FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_FixedArray_c121(
    value: Tagged_HeapObjectReference,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_FixedArray_HeapObjectReference(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_bf3e3::<HeapObjectReference, FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_FixedArray_5d72(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_FixedArray_Union_Smi_FixedArray(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, FixedArray>, FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_FixedArray_MaybeObject_Tagged(
    value: Tagged_MaybeObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_FixedArray_MaybeObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_bf3e3::<MaybeObject, FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_FixedArray_5a99(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_FixedArray_db65(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_bf3e3::<Union_Smi_Weak_FixedArray, FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_FixedArray_f47f(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_FixedArray_Weak_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_440ef::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_HeapObject_a185(value: Tagged_ClearedWeakValue, loc: SourceLocation) -> Tagged_HeapObject {
    rt::check!(
        internal_NullOrIs_Tagged_ClearedWeakValue_329_d39cb::<HeapObject>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    UncheckedCast_HeapObject_ClearedWeakValue(value)
}

#[inline]
pub unsafe fn CheckedCast_HeapObject_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    rt::check!(NullOrIs_HeapObject_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_HeapObject_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_HeapObject_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_HeapObject {
    rt::check!(NullOrIs_HeapObject_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_HeapObject_Object(value)
}

#[inline]
pub unsafe fn CheckedCast_HeapObject_5f33(value: Tagged_ReadOnly_HeapObject, loc: SourceLocation) -> Tagged_HeapObject {
    rt::check!(NullOrIs_HeapObject_ReadOnly_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_HeapObject_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_HeapObject_Smi_Tagged(value: Tagged_Smi, loc: SourceLocation) -> Tagged_HeapObject {
    rt::check!(NullOrIs_HeapObject_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_HeapObject_Smi(value)
}

#[inline]
pub unsafe fn CheckedCast_HeapObject_9d55(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    rt::check!(NullOrIs_HeapObject_8b51(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e8fe1::<Union_FixedArray_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_HeapObject_15e9(value: Tagged_HeapObjectReference, loc: SourceLocation) -> Tagged_HeapObject {
    rt::check!(NullOrIs_HeapObject_HeapObjectReference(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e8fe1::<HeapObjectReference>(value)
}

#[inline]
pub unsafe fn CheckedCast_HeapObject_6cd0(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    rt::check!(NullOrIs_HeapObject_Union_Smi_FixedArray(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_f51f7::<internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_HeapObject_MaybeObject_Tagged(
    value: Tagged_MaybeObject,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    rt::check!(NullOrIs_HeapObject_MaybeObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e8fe1::<MaybeObject>(value)
}

#[inline]
pub unsafe fn CheckedCast_HeapObject_21c2(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    rt::check!(NullOrIs_HeapObject_909d(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e8fe1::<Union_Smi_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_HeapObject_aca9(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_HeapObject {
    rt::check!(NullOrIs_HeapObject_Weak_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_HeapObject_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_IrRegExpData_RegExpData_Tagged(
    value: internal_Tagged_c3d49<RegExpData, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<IrRegExpData, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_969ff::<RegExpData>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<RegExpData, IrRegExpData>(value)
}

#[inline]
pub unsafe fn CheckedCast_Object_ClearedWeakValue_Tagged(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> Tagged_Object {
    rt::check!(internal_NullOrIs_Tagged_ClearedWeakValue_329_d39cb::<Object>(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Object_ClearedWeakValue(value)
}

#[inline]
pub unsafe fn CheckedCast_Object_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Object {
    rt::check!(NullOrIs_Object_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Object_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_Object_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Object {
    rt::check!(NullOrIs_Object_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Object_Object(value)
}

#[inline]
pub unsafe fn CheckedCast_Object_6b68(value: Tagged_ReadOnly_HeapObject, loc: SourceLocation) -> Tagged_Object {
    rt::check!(NullOrIs_Object_ReadOnly_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Object_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_Object_Smi_Tagged(value: Tagged_Smi, loc: SourceLocation) -> Tagged_Object {
    rt::check!(NullOrIs_Object_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Object_Smi(value)
}

#[inline]
pub unsafe fn CheckedCast_Object_9f3b(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_Object {
    rt::check!(NullOrIs_Object_031c(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_93bb3::<Union_FixedArray_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_Object_8f55(value: Tagged_HeapObjectReference, loc: SourceLocation) -> Tagged_Object {
    rt::check!(NullOrIs_Object_HeapObjectReference(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_93bb3::<HeapObjectReference>(value)
}

#[inline]
pub unsafe fn CheckedCast_Object_09f9(value: Tagged_Union_Smi_FixedArray, loc: SourceLocation) -> Tagged_Object {
    rt::check!(NullOrIs_Object_Union_Smi_FixedArray(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_64927::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_Object_MaybeObject_Tagged(value: Tagged_MaybeObject, loc: SourceLocation) -> Tagged_Object {
    rt::check!(NullOrIs_Object_MaybeObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_93bb3::<MaybeObject>(value)
}

#[inline]
pub unsafe fn CheckedCast_Object_58a3(value: Tagged_Union_Smi_Weak_FixedArray, loc: SourceLocation) -> Tagged_Object {
    rt::check!(NullOrIs_Object_Union_Smi_Weak_FixedArray(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_93bb3::<Union_Smi_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_Object_Weak_HeapObject_Tagged(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> Tagged_Object {
    rt::check!(NullOrIs_Object_Weak_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Object_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_5935(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ReadOnly_ByteArray {
    rt::check!(NullOrIs_ReadOnly_ByteArray_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_f03b9::<ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_ReadOnly_ByteArray_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_ReadOnly_ByteArray {
    rt::check!(NullOrIs_ReadOnly_ByteArray_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_d91a7::<ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_41ee(value: Tagged_ReadOnly_HeapObject, loc: SourceLocation) -> Tagged_ReadOnly_ByteArray {
    rt::check!(NullOrIs_cc65(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_6e633::<ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_ReadOnly_ByteArray_Smi_Tagged(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> Tagged_ReadOnly_ByteArray {
    rt::check!(NullOrIs_ReadOnly_ByteArray_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_3e463::<ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_b2af(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_ReadOnly_ByteArray {
    rt::check!(NullOrIs_94a5(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_45601::<Union_FixedArray_Weak_FixedArray, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_1412(value: Tagged_HeapObjectReference, loc: SourceLocation) -> Tagged_ReadOnly_ByteArray {
    rt::check!(NullOrIs_a1d9(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_45601::<HeapObjectReference, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_009c(value: Tagged_Union_Smi_FixedArray, loc: SourceLocation) -> Tagged_ReadOnly_ByteArray {
    rt::check!(NullOrIs_3bd4(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_b5aa3::<ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_a631(value: Tagged_MaybeObject, loc: SourceLocation) -> Tagged_ReadOnly_ByteArray {
    rt::check!(NullOrIs_ReadOnly_ByteArray_MaybeObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_45601::<MaybeObject, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_4db0(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_ReadOnly_ByteArray {
    rt::check!(NullOrIs_1a09(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_45601::<Union_Smi_Weak_FixedArray, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_4209(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_ReadOnly_ByteArray {
    rt::check!(NullOrIs_b981(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_91ea7::<ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_3bc5(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ReadOnly_FixedArray {
    rt::check!(NullOrIs_ReadOnly_FixedArray_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_f03b9::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_980e(value: Tagged_Object, loc: SourceLocation) -> Tagged_ReadOnly_FixedArray {
    rt::check!(NullOrIs_ReadOnly_FixedArray_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_d91a7::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_6162(value: Tagged_ReadOnly_HeapObject, loc: SourceLocation) -> Tagged_ReadOnly_FixedArray {
    rt::check!(NullOrIs_6ca1(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_6e633::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_ReadOnly_FixedArray_Smi_Tagged(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> Tagged_ReadOnly_FixedArray {
    rt::check!(NullOrIs_ReadOnly_FixedArray_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_3e463::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_b2fc(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_ReadOnly_FixedArray {
    rt::check!(NullOrIs_4567(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_45601::<Union_FixedArray_Weak_FixedArray, FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_3cee(value: Tagged_HeapObjectReference, loc: SourceLocation) -> Tagged_ReadOnly_FixedArray {
    rt::check!(NullOrIs_ccd0(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_45601::<HeapObjectReference, FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_d6ba(value: Tagged_Union_Smi_FixedArray, loc: SourceLocation) -> Tagged_ReadOnly_FixedArray {
    rt::check!(NullOrIs_f8c5(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_b5aa3::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_b064(value: Tagged_MaybeObject, loc: SourceLocation) -> Tagged_ReadOnly_FixedArray {
    rt::check!(NullOrIs_ReadOnly_FixedArray_MaybeObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_45601::<MaybeObject, FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_5b44(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_ReadOnly_FixedArray {
    rt::check!(NullOrIs_dc69(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_45601::<Union_Smi_Weak_FixedArray, FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_39a5(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_ReadOnly_FixedArray {
    rt::check!(NullOrIs_41e5(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_91ea7::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_97c5(value: Tagged_ClearedWeakValue, loc: SourceLocation) -> Tagged_ReadOnly_HeapObject {
    rt::check!(
        internal_NullOrIs_Tagged_ClearedWeakValue_329_d39cb::<ReadOnly<HeapObject>>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    UncheckedCast_bc15(value)
}

#[inline]
pub unsafe fn CheckedCast_7783(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ReadOnly_HeapObject {
    rt::check!(NullOrIs_ReadOnly_HeapObject_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_ReadOnly_HeapObject_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_787e(value: Tagged_Object, loc: SourceLocation) -> Tagged_ReadOnly_HeapObject {
    rt::check!(NullOrIs_ReadOnly_HeapObject_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_ReadOnly_HeapObject_Object(value)
}

#[inline]
pub unsafe fn CheckedCast_3491(value: Tagged_ReadOnly_HeapObject, loc: SourceLocation) -> Tagged_ReadOnly_HeapObject {
    rt::check!(NullOrIs_f43a(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_fb4a(value)
}

#[inline]
pub unsafe fn CheckedCast_ReadOnly_HeapObject_Smi_Tagged(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> Tagged_ReadOnly_HeapObject {
    rt::check!(NullOrIs_ReadOnly_HeapObject_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_ReadOnly_HeapObject_Smi(value)
}

#[inline]
pub unsafe fn CheckedCast_9b26(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_ReadOnly_HeapObject {
    rt::check!(NullOrIs_f53e(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_5d641::<Union_FixedArray_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_2f91(value: Tagged_HeapObjectReference, loc: SourceLocation) -> Tagged_ReadOnly_HeapObject {
    rt::check!(NullOrIs_633e(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_5d641::<HeapObjectReference>(value)
}

#[inline]
pub unsafe fn CheckedCast_2760(value: Tagged_Union_Smi_FixedArray, loc: SourceLocation) -> Tagged_ReadOnly_HeapObject {
    rt::check!(NullOrIs_b124(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_93e5(value)
}

#[inline]
pub unsafe fn CheckedCast_5e0c(value: Tagged_MaybeObject, loc: SourceLocation) -> Tagged_ReadOnly_HeapObject {
    rt::check!(NullOrIs_ReadOnly_HeapObject_MaybeObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_5d641::<MaybeObject>(value)
}

#[inline]
pub unsafe fn CheckedCast_0ebf(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_ReadOnly_HeapObject {
    rt::check!(NullOrIs_d442(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_5d641::<Union_Smi_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_d6f9(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_ReadOnly_HeapObject {
    rt::check!(NullOrIs_da83(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_f04b(value)
}

#[inline]
pub unsafe fn CheckedCast_Smi_ClearedWeakValue_Tagged(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> Tagged_Smi {
    rt::check!(internal_NullOrIs_Tagged_ClearedWeakValue_329_d39cb::<Smi>(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Smi_ClearedWeakValue(value)
}

#[inline]
pub unsafe fn CheckedCast_Smi_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Smi {
    rt::check!(NullOrIs_Smi_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Smi_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_Smi_ReadOnly_HeapObject_Tagged(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> Tagged_Smi {
    rt::check!(NullOrIs_Smi_ReadOnly_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Smi_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_Smi_Smi_Tagged(value: Tagged_Smi, loc: SourceLocation) -> Tagged_Smi {
    rt::check!(NullOrIs_Smi_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Smi_Smi(value)
}

#[inline]
pub unsafe fn CheckedCast_Smi_Union_Smi_FixedArray_Tagged(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> Tagged_Smi {
    rt::check!(NullOrIs_Smi_Union_Smi_FixedArray(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_581f7::<internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_Smi_Weak_HeapObject_Tagged(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_Smi {
    rt::check!(NullOrIs_Smi_Weak_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Smi_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_963d(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Union_FixedArray_ByteArray {
    rt::check!(NullOrIs_3739(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_c5a15::<internal_Union_e13b5<FixedArray, ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_b036(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_FixedArray_ByteArray {
    rt::check!(NullOrIs_e8b3(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_8da91::<internal_Union_e13b5<FixedArray, ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_b8f7(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_ByteArray {
    rt::check!(NullOrIs_404e(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2b889::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_d0f4(value: Tagged_Smi, loc: SourceLocation) -> Tagged_Union_FixedArray_ByteArray {
    rt::check!(NullOrIs_Union_FixedArray_ByteArray_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_56211::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_1060(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_ByteArray {
    rt::check!(NullOrIs_f5e4(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_9502f::<Union_FixedArray_Weak_FixedArray, FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_3fc7(
    value: Tagged_HeapObjectReference,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_ByteArray {
    rt::check!(NullOrIs_ba5a(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_9502f::<HeapObjectReference, FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_cab0(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_ByteArray {
    rt::check!(NullOrIs_50e7(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_3f9b3::<
        internal_Union_e13b5<Smi, FixedArray>,
        internal_Union_e13b5<FixedArray, ByteArray>,
    >(value)
}

#[inline]
pub unsafe fn CheckedCast_2edc(value: Tagged_MaybeObject, loc: SourceLocation) -> Tagged_Union_FixedArray_ByteArray {
    rt::check!(NullOrIs_8a3d(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_9502f::<MaybeObject, FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_3558(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_ByteArray {
    rt::check!(NullOrIs_1d0e(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_9502f::<Union_Smi_Weak_FixedArray, FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_5d05(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_ByteArray {
    rt::check!(NullOrIs_8100(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_4b2d1::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_247d(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_Weak_ByteArray {
    rt::check!(NullOrIs_7a7e(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_FixedArray_Weak_FixedArray, Union_FixedArray_Weak_ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_41e7(
    value: Tagged_HeapObjectReference,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_Weak_ByteArray {
    rt::check!(NullOrIs_85a7(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<HeapObjectReference, Union_FixedArray_Weak_ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_8e01(
    value: Tagged_MaybeObject,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_Weak_ByteArray {
    rt::check!(NullOrIs_7bbd(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<MaybeObject, Union_FixedArray_Weak_ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_dee6(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_Weak_ByteArray {
    rt::check!(NullOrIs_50eb(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_Smi_Weak_FixedArray, Union_FixedArray_Weak_ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_0205(value: Tagged_6c12, loc: SourceLocation) -> Tagged_Union_FixedArray_Weak_ByteArray {
    rt::check!(NullOrIs_9da5(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_Weak_FixedArray_Weak_ByteArray, Union_FixedArray_Weak_ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_cb74(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_Weak_ByteArray {
    rt::check!(NullOrIs_36d6(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_2c159::<FixedArray, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_c1b7(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_Weak_FixedArray {
    rt::check!(NullOrIs_a2f5(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_FixedArray_Weak_FixedArray, Union_FixedArray_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_8775(
    value: Tagged_HeapObjectReference,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_Weak_FixedArray {
    rt::check!(NullOrIs_6331(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<HeapObjectReference, Union_FixedArray_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_d6e2(
    value: Tagged_MaybeObject,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_Weak_FixedArray {
    rt::check!(NullOrIs_a0a8(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<MaybeObject, Union_FixedArray_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_c8f3(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_Weak_FixedArray {
    rt::check!(NullOrIs_9c66(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_Smi_Weak_FixedArray, Union_FixedArray_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_cf14(value: Tagged_6c12, loc: SourceLocation) -> Tagged_Union_FixedArray_Weak_FixedArray {
    rt::check!(NullOrIs_872d(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_Weak_FixedArray_Weak_ByteArray, Union_FixedArray_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_f575(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_Weak_FixedArray {
    rt::check!(NullOrIs_f5dd(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_2c159::<FixedArray, Weak<FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_8c71(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_a390(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_c5a15::<Union_ReadOnly_FixedArray_ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_07ca(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_9f47(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_8da91::<Union_ReadOnly_FixedArray_ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_3712(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_933a(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2b889::<ReadOnly<FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_f0b5(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_277f(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_56211::<ReadOnly<FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_6af5(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_5bd4(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_9502f::<Union_FixedArray_Weak_FixedArray, ReadOnly<FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_98d4(
    value: Tagged_HeapObjectReference,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_bde2(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_9502f::<HeapObjectReference, ReadOnly<FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_bb63(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_7b3b(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_3f9b3::<internal_Union_e13b5<Smi, FixedArray>, Union_ReadOnly_FixedArray_ByteArray>(
        value,
    )
}

#[inline]
pub unsafe fn CheckedCast_e8be(
    value: Tagged_MaybeObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_d5fe(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_9502f::<MaybeObject, ReadOnly<FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_c623(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_e2ec(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_9502f::<Union_Smi_Weak_FixedArray, ReadOnly<FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_88d0(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject> {
    rt::check!(NullOrIs_94b7(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_4b2d1::<ReadOnly<FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_c68f(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_5b2e {
    rt::check!(NullOrIs_8043(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_7da1b::<ReadOnly<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_c3b8(value: Tagged_Object, loc: SourceLocation) -> Tagged_5b2e {
    rt::check!(NullOrIs_3305(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_cfdf5::<ReadOnly<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_5392(value: Tagged_ReadOnly_HeapObject, loc: SourceLocation) -> Tagged_5b2e {
    rt::check!(NullOrIs_a669(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2abf1::<ReadOnly<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_23c5(value: Tagged_Smi, loc: SourceLocation) -> Tagged_5b2e {
    rt::check!(NullOrIs_ad33(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_3bf1d::<ReadOnly<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_492e(value: Tagged_Union_FixedArray_Weak_FixedArray, loc: SourceLocation) -> Tagged_5b2e {
    rt::check!(NullOrIs_0f49(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_FixedArray_Weak_FixedArray, Union_2cbb>(value)
}

#[inline]
pub unsafe fn CheckedCast_6a6f(value: Tagged_HeapObjectReference, loc: SourceLocation) -> Tagged_5b2e {
    rt::check!(NullOrIs_fbd7(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<HeapObjectReference, Union_2cbb>(value)
}

#[inline]
pub unsafe fn CheckedCast_e546(value: Tagged_Union_Smi_FixedArray, loc: SourceLocation) -> Tagged_5b2e {
    rt::check!(NullOrIs_1649(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_d768f::<ReadOnly<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_2096(value: Tagged_MaybeObject, loc: SourceLocation) -> Tagged_5b2e {
    rt::check!(NullOrIs_10cb(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<MaybeObject, Union_2cbb>(value)
}

#[inline]
pub unsafe fn CheckedCast_e589(value: Tagged_Union_Smi_Weak_FixedArray, loc: SourceLocation) -> Tagged_5b2e {
    rt::check!(NullOrIs_ec58(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_Smi_Weak_FixedArray, Union_2cbb>(value)
}

#[inline]
pub unsafe fn CheckedCast_59ca(value: Tagged_6c12, loc: SourceLocation) -> Tagged_5b2e {
    rt::check!(NullOrIs_7117(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_Weak_FixedArray_Weak_ByteArray, Union_2cbb>(value)
}

#[inline]
pub unsafe fn CheckedCast_0bf6(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_5b2e {
    rt::check!(NullOrIs_9984(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_2c159::<ReadOnly<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_f49c(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Union_Smi_FixedArray {
    rt::check!(NullOrIs_Union_Smi_FixedArray_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_f6b67::<internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_0d76(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Smi_FixedArray {
    rt::check!(NullOrIs_Union_Smi_FixedArray_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_822fb::<internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_0a9d(value: Tagged_ReadOnly_HeapObject, loc: SourceLocation) -> Tagged_Union_Smi_FixedArray {
    rt::check!(NullOrIs_06d2(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_ead9b::<internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_Union_Smi_FixedArray_Smi_Tagged(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> Tagged_Union_Smi_FixedArray {
    rt::check!(NullOrIs_Union_Smi_FixedArray_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_27123::<internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_ab0a(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_Union_Smi_FixedArray {
    rt::check!(NullOrIs_82ac(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<Union_FixedArray_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_00f6(value: Tagged_HeapObjectReference, loc: SourceLocation) -> Tagged_Union_Smi_FixedArray {
    rt::check!(NullOrIs_8054(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<HeapObjectReference, internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_e9c3(value: Tagged_Union_Smi_FixedArray, loc: SourceLocation) -> Tagged_Union_Smi_FixedArray {
    rt::check!(NullOrIs_71c8(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_4cac1::<internal_Union_e13b5<Smi, FixedArray>, internal_Union_e13b5<Smi, FixedArray>>(
        value,
    )
}

#[inline]
pub unsafe fn CheckedCast_d664(value: Tagged_MaybeObject, loc: SourceLocation) -> Tagged_Union_Smi_FixedArray {
    rt::check!(NullOrIs_Union_Smi_FixedArray_MaybeObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<MaybeObject, internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_44bf(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_Union_Smi_FixedArray {
    rt::check!(NullOrIs_6e12(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_1363(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_Union_Smi_FixedArray {
    rt::check!(NullOrIs_bdf2(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_c2bbd::<internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSAny_ClearedWeakValue_Tagged(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(NullOrIs_JSAny_ClearedWeakValue(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_0b6e9::<JSAny>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSAny_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(NullOrIs_JSAny_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_f6b67::<JSAny>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSAny_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(NullOrIs_JSAny_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_822fb::<JSAny>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSAny_ReadOnly_HeapObject_Tagged(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(NullOrIs_JSAny_ReadOnly_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_ead9b::<JSAny>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSAny_Smi_Tagged(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(NullOrIs_JSAny_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_27123::<JSAny>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSAny_0626(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(NullOrIs_JSAny_b8b9(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<Union_FixedArray_Weak_FixedArray, JSAny>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSAny_HeapObjectReference_Tagged(
    value: Tagged_HeapObjectReference,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(NullOrIs_JSAny_HeapObjectReference(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<HeapObjectReference, JSAny>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSAny_7b3d(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(NullOrIs_JSAny_Union_Smi_FixedArray(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_4cac1::<internal_Union_e13b5<Smi, FixedArray>, JSAny>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSAny_MaybeObject_Tagged(
    value: Tagged_MaybeObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(NullOrIs_JSAny_MaybeObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<MaybeObject, JSAny>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSAny_02f3(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(NullOrIs_JSAny_Union_Smi_Weak_FixedArray(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, JSAny>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSAny_Weak_HeapObject_Tagged(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(NullOrIs_JSAny_Weak_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_c2bbd::<JSAny>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSPrimitive_6889(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(NullOrIs_JSPrimitive_ClearedWeakValue(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_0b6e9::<JSPrimitive>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSPrimitive_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(NullOrIs_JSPrimitive_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_f6b67::<JSPrimitive>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSPrimitive_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(NullOrIs_JSPrimitive_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_822fb::<JSPrimitive>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSPrimitive_e679(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(NullOrIs_JSPrimitive_ReadOnly_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_ead9b::<JSPrimitive>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSPrimitive_Smi_Tagged(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(NullOrIs_JSPrimitive_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_27123::<JSPrimitive>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSPrimitive_c513(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(NullOrIs_JSPrimitive_f442(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<Union_FixedArray_Weak_FixedArray, JSPrimitive>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSPrimitive_6fbf(
    value: Tagged_HeapObjectReference,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(NullOrIs_JSPrimitive_HeapObjectReference(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<HeapObjectReference, JSPrimitive>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSPrimitive_a5fa(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(NullOrIs_JSPrimitive_Union_Smi_FixedArray(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_4cac1::<internal_Union_e13b5<Smi, FixedArray>, JSPrimitive>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSPrimitive_MaybeObject_Tagged(
    value: Tagged_MaybeObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(NullOrIs_JSPrimitive_MaybeObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<MaybeObject, JSPrimitive>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSPrimitive_3f92(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(NullOrIs_JSPrimitive_e78d(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, JSPrimitive>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSPrimitive_34a9(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(NullOrIs_JSPrimitive_Weak_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_c2bbd::<JSPrimitive>(value)
}

#[inline]
pub unsafe fn CheckedCast_Number_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Number {
    rt::check!(NullOrIs_Number_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_f6b67::<internal_Union_e13b5<Smi, HeapNumber>>(value)
}

#[inline]
pub unsafe fn CheckedCast_Number_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Number {
    rt::check!(NullOrIs_Number_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_822fb::<internal_Union_e13b5<Smi, HeapNumber>>(value)
}

#[inline]
pub unsafe fn CheckedCast_Number_d89d(value: Tagged_ReadOnly_HeapObject, loc: SourceLocation) -> Tagged_Number {
    rt::check!(NullOrIs_Number_ReadOnly_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_ead9b::<internal_Union_e13b5<Smi, HeapNumber>>(value)
}

#[inline]
pub unsafe fn CheckedCast_Number_Smi_Tagged(value: Tagged_Smi, loc: SourceLocation) -> Tagged_Number {
    rt::check!(NullOrIs_Number_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_27123::<internal_Union_e13b5<Smi, HeapNumber>>(value)
}

#[inline]
pub unsafe fn CheckedCast_Number_c88d(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_Number {
    rt::check!(NullOrIs_Number_3d11(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<Union_FixedArray_Weak_FixedArray, internal_Union_e13b5<Smi, HeapNumber>>(value)
}

#[inline]
pub unsafe fn CheckedCast_Number_8eff(value: Tagged_HeapObjectReference, loc: SourceLocation) -> Tagged_Number {
    rt::check!(NullOrIs_Number_HeapObjectReference(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<HeapObjectReference, internal_Union_e13b5<Smi, HeapNumber>>(value)
}

#[inline]
pub unsafe fn CheckedCast_Number_0b5c(value: Tagged_Union_Smi_FixedArray, loc: SourceLocation) -> Tagged_Number {
    rt::check!(NullOrIs_Number_Union_Smi_FixedArray(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_4cac1::<internal_Union_e13b5<Smi, FixedArray>, internal_Union_e13b5<Smi, HeapNumber>>(
        value,
    )
}

#[inline]
pub unsafe fn CheckedCast_Number_MaybeObject_Tagged(value: Tagged_MaybeObject, loc: SourceLocation) -> Tagged_Number {
    rt::check!(NullOrIs_Number_MaybeObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<MaybeObject, internal_Union_e13b5<Smi, HeapNumber>>(value)
}

#[inline]
pub unsafe fn CheckedCast_Number_a38d(value: Tagged_Union_Smi_Weak_FixedArray, loc: SourceLocation) -> Tagged_Number {
    rt::check!(NullOrIs_Number_Union_Smi_Weak_FixedArray(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, internal_Union_e13b5<Smi, HeapNumber>>(value)
}

#[inline]
pub unsafe fn CheckedCast_Number_Weak_HeapObject_Tagged(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> Tagged_Number {
    rt::check!(NullOrIs_Number_Weak_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_c2bbd::<internal_Union_e13b5<Smi, HeapNumber>>(value)
}

#[inline]
pub unsafe fn CheckedCast_MaybeObject_d3ab(value: Tagged_ClearedWeakValue, loc: SourceLocation) -> Tagged_MaybeObject {
    rt::check!(NullOrIs_MaybeObject_ClearedWeakValue(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_MaybeObject_ClearedWeakValue(value)
}

#[inline]
pub unsafe fn CheckedCast_MaybeObject_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    rt::check!(NullOrIs_MaybeObject_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_MaybeObject_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_MaybeObject_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_MaybeObject {
    rt::check!(NullOrIs_MaybeObject_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_MaybeObject_Object(value)
}

#[inline]
pub unsafe fn CheckedCast_MaybeObject_51d1(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    rt::check!(NullOrIs_MaybeObject_ReadOnly_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_MaybeObject_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_MaybeObject_Smi_Tagged(value: Tagged_Smi, loc: SourceLocation) -> Tagged_MaybeObject {
    rt::check!(NullOrIs_MaybeObject_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_MaybeObject_Smi(value)
}

#[inline]
pub unsafe fn CheckedCast_MaybeObject_fddd(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    rt::check!(NullOrIs_MaybeObject_3e21(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_2c27b::<Union_FixedArray_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_MaybeObject_2ca2(
    value: Tagged_HeapObjectReference,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    rt::check!(NullOrIs_MaybeObject_HeapObjectReference(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_2c27b::<HeapObjectReference>(value)
}

#[inline]
pub unsafe fn CheckedCast_MaybeObject_a22f(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    rt::check!(NullOrIs_MaybeObject_Union_Smi_FixedArray(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_MaybeObject_Union_Smi_FixedArray(value)
}

#[inline]
pub unsafe fn CheckedCast_MaybeObject_MaybeObject_Tagged(
    value: Tagged_MaybeObject,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    rt::check!(NullOrIs_MaybeObject_MaybeObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_2c27b::<MaybeObject>(value)
}

#[inline]
pub unsafe fn CheckedCast_MaybeObject_2ed9(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    rt::check!(NullOrIs_MaybeObject_802b(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_2c27b::<Union_Smi_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_MaybeObject_bfdb(value: Tagged_6c12, loc: SourceLocation) -> Tagged_MaybeObject {
    rt::check!(NullOrIs_MaybeObject_aebe(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_2c27b::<Union_Weak_FixedArray_Weak_ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_MaybeObject_e994(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_MaybeObject {
    rt::check!(NullOrIs_MaybeObject_Weak_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_MaybeObject_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_b07a(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object> {
    rt::check!(NullOrIs_a6f0(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_f6b67::<Union_Smi_ReadOnly_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_8f50(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object> {
    rt::check!(NullOrIs_5dbb(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_822fb::<Union_Smi_ReadOnly_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_9b12(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object> {
    rt::check!(NullOrIs_9cce(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_ead9b::<Union_Smi_ReadOnly_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_9988(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object> {
    rt::check!(NullOrIs_bf5e(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_27123::<Union_Smi_ReadOnly_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_897d(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object> {
    rt::check!(NullOrIs_a0ed(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<Union_FixedArray_Weak_FixedArray, Union_Smi_ReadOnly_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_e006(
    value: Tagged_HeapObjectReference,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object> {
    rt::check!(NullOrIs_aa4d(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<HeapObjectReference, Union_Smi_ReadOnly_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_0f15(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object> {
    rt::check!(NullOrIs_5a1e(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_4cac1::<internal_Union_e13b5<Smi, FixedArray>, Union_Smi_ReadOnly_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_9ba4(
    value: Tagged_MaybeObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object> {
    rt::check!(NullOrIs_1e01(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<MaybeObject, Union_Smi_ReadOnly_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_7f7e(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object> {
    rt::check!(NullOrIs_4e9e(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<Union_Smi_Weak_FixedArray, Union_Smi_ReadOnly_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_f7d7(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object> {
    rt::check!(NullOrIs_5ab3(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_c2bbd::<Union_Smi_ReadOnly_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_a230(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Union_Smi_Weak_FixedArray {
    rt::check!(NullOrIs_fab3(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_7da1b::<Smi, Weak<FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_aea6(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Smi_Weak_FixedArray {
    rt::check!(NullOrIs_Union_Smi_Weak_FixedArray_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_cfdf5::<Smi, Weak<FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_1332(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> Tagged_Union_Smi_Weak_FixedArray {
    rt::check!(NullOrIs_3ec1(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2abf1::<Smi, Weak<FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_55aa(value: Tagged_Smi, loc: SourceLocation) -> Tagged_Union_Smi_Weak_FixedArray {
    rt::check!(NullOrIs_Union_Smi_Weak_FixedArray_Smi(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_3bf1d::<Smi, Weak<FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_3b23(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_Union_Smi_Weak_FixedArray {
    rt::check!(NullOrIs_65f4(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_FixedArray_Weak_FixedArray, Union_Smi_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_b268(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> Tagged_Union_Smi_Weak_FixedArray {
    rt::check!(NullOrIs_169c(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_d768f::<Smi, Weak<FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_6905(value: Tagged_6c12, loc: SourceLocation) -> Tagged_Union_Smi_Weak_FixedArray {
    rt::check!(NullOrIs_c9ee(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_Weak_FixedArray_Weak_ByteArray, Union_Smi_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_d5a9(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_Union_Smi_Weak_FixedArray {
    rt::check!(NullOrIs_7327(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_2c159::<Smi, Weak<FixedArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_6b6b(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(NullOrIs_7a09(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_163bd::<Weak<FixedArray>, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_43f9(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(NullOrIs_9060(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_7da1b::<Weak<FixedArray>, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_82db(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(NullOrIs_65ad(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_cfdf5::<Weak<FixedArray>, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_05cd(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(NullOrIs_1ef3(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2abf1::<Weak<FixedArray>, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_1a99(value: Tagged_Smi, loc: SourceLocation) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(NullOrIs_ab7f(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_3bf1d::<Weak<FixedArray>, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_056b(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(NullOrIs_a66f(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_FixedArray_Weak_FixedArray, Union_Weak_FixedArray_ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_2010(
    value: Tagged_HeapObjectReference,
    loc: SourceLocation,
) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(NullOrIs_c88f(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<HeapObjectReference, Union_Weak_FixedArray_ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_39a0(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(NullOrIs_91ce(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_d768f::<Weak<FixedArray>, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_d949(
    value: Tagged_MaybeObject,
    loc: SourceLocation,
) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(NullOrIs_ce9c(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<MaybeObject, Union_Weak_FixedArray_ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_cc87(
    value: Tagged_Union_Smi_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(NullOrIs_7425(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_Smi_Weak_FixedArray, Union_Weak_FixedArray_ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_a201(value: Tagged_6c12, loc: SourceLocation) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(NullOrIs_6fbe(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_Weak_FixedArray_Weak_ByteArray, Union_Weak_FixedArray_ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_e993(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(NullOrIs_e456(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_2c159::<Weak<FixedArray>, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_56ad(value: Tagged_ClearedWeakValue, loc: SourceLocation) -> Tagged_6c12 {
    rt::check!(internal_NullOrIs_T_329_bcaef::<Tagged_ClearedWeakValue, true>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_163bd::<Weak<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_7047(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_6c12 {
    rt::check!(internal_NullOrIs_T_329_bcaef::<Tagged_HeapObject, false>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_7da1b::<Weak<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_8713(value: Tagged_Object, loc: SourceLocation) -> Tagged_6c12 {
    rt::check!(internal_NullOrIs_T_329_bcaef::<Tagged_Object, false>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_cfdf5::<Weak<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_b5ff(value: Tagged_ReadOnly_HeapObject, loc: SourceLocation) -> Tagged_6c12 {
    rt::check!(
        internal_NullOrIs_T_329_bcaef::<Tagged_ReadOnly_HeapObject, false>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2abf1::<Weak<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_6c99(value: Tagged_Smi, loc: SourceLocation) -> Tagged_6c12 {
    rt::check!(internal_NullOrIs_T_329_bcaef::<Tagged_Smi, false>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_3bf1d::<Weak<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_28ce(value: Tagged_Union_FixedArray_Weak_FixedArray, loc: SourceLocation) -> Tagged_6c12 {
    rt::check!(NullOrIs_6d16(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_FixedArray_Weak_FixedArray, Union_Weak_FixedArray_Weak_ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_dd8a(value: Tagged_Union_Smi_FixedArray, loc: SourceLocation) -> Tagged_6c12 {
    rt::check!(
        internal_NullOrIs_T_329_bcaef::<Tagged_Union_Smi_FixedArray, false>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_d768f::<Weak<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_a93d(value: Tagged_6c12, loc: SourceLocation) -> Tagged_6c12 {
    rt::check!(NullOrIs_b563(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<Union_Weak_FixedArray_Weak_ByteArray, Union_Weak_FixedArray_Weak_ByteArray>(
        value,
    )
}

#[inline]
pub unsafe fn CheckedCast_6849(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_6c12 {
    rt::check!(NullOrIs_759b(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_2c159::<Weak<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_Weak_ByteArray_052c(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<ByteArray>> {
    rt::check!(NullOrIs_Weak_ByteArray_68f3(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b508f::<Union_FixedArray_Weak_FixedArray, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_Weak_ByteArray_3fee(
    value: Tagged_6c12,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<ByteArray>> {
    rt::check!(NullOrIs_Weak_ByteArray_9a5f(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b508f::<Union_Weak_FixedArray_Weak_ByteArray, ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_Weak_ByteArray_274f(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<ByteArray>> {
    rt::check!(NullOrIs_Weak_ByteArray_Weak_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_6901f::<ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_Weak_FixedArray_1f94(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<FixedArray>> {
    rt::check!(NullOrIs_Weak_FixedArray_e4df(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b508f::<Union_FixedArray_Weak_FixedArray, FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_Weak_FixedArray_f9bd(
    value: Tagged_6c12,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<FixedArray>> {
    rt::check!(NullOrIs_Weak_FixedArray_cc26(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b508f::<Union_Weak_FixedArray_Weak_ByteArray, FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_Weak_FixedArray_c7e0(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<FixedArray>> {
    rt::check!(NullOrIs_Weak_FixedArray_Weak_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_6901f::<FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_Weak_HeapObject_3b75(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    rt::check!(
        internal_NullOrIs_T_329_08fcd::<Tagged_ClearedWeakValue, HeapObject, true>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    UncheckedCast_Weak_HeapObject_ClearedWeakValue(value)
}

#[inline]
pub unsafe fn CheckedCast_Weak_HeapObject_688f(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    rt::check!(
        internal_NullOrIs_T_329_08fcd::<Tagged_HeapObject, HeapObject, false>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    UncheckedCast_Weak_HeapObject_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_Weak_HeapObject_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    rt::check!(
        internal_NullOrIs_T_329_08fcd::<Tagged_Object, HeapObject, false>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    UncheckedCast_Weak_HeapObject_Object(value)
}

#[inline]
pub unsafe fn CheckedCast_Weak_HeapObject_0f57(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    rt::check!(
        internal_NullOrIs_T_329_08fcd::<Tagged_ReadOnly_HeapObject, HeapObject, false>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    UncheckedCast_Weak_HeapObject_e4ce(value)
}

#[inline]
pub unsafe fn CheckedCast_Weak_HeapObject_Smi_Tagged(value: Tagged_Smi, loc: SourceLocation) -> Tagged_Weak_HeapObject {
    rt::check!(internal_NullOrIs_T_329_08fcd::<Tagged_Smi, HeapObject, false>(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Weak_HeapObject_Smi(value)
}

#[inline]
pub unsafe fn CheckedCast_Weak_HeapObject_f98c(
    value: Tagged_Union_FixedArray_Weak_FixedArray,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    rt::check!(NullOrIs_Weak_HeapObject_c22c(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_53fdb::<Union_FixedArray_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_Weak_HeapObject_0d00(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    rt::check!(
        internal_NullOrIs_T_329_08fcd::<Tagged_Union_Smi_FixedArray, HeapObject, false>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    UncheckedCast_Weak_HeapObject_a413(value)
}

#[inline]
pub unsafe fn CheckedCast_Weak_HeapObject_a358(value: Tagged_6c12, loc: SourceLocation) -> Tagged_Weak_HeapObject {
    rt::check!(NullOrIs_Weak_HeapObject_154b(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_53fdb::<Union_Weak_FixedArray_Weak_ByteArray>(value)
}

#[inline]
pub unsafe fn CheckedCast_Weak_HeapObject_1335(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    rt::check!(NullOrIs_Weak_HeapObject_Weak_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Weak_HeapObject_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_const_MutablePage_const_BasePage_BasePage_ref(
    from: *const BasePage,
    loc: SourceLocation,
) -> *const MutablePage {
    rt::check!(NullOrIs_const_MutablePage_const_BasePage(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const MutablePage
}

#[inline]
pub unsafe fn CheckedCast_const_MutablePage_BasePage_BasePage_ref(
    from: *mut BasePage,
    loc: SourceLocation,
) -> *const MutablePage {
    rt::check!(internal_NullOrIs_BasePage_ref_352_76d3d(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const MutablePage
}

#[inline]
pub unsafe fn CheckedCast_const_NormalPage_const_BasePage_BasePage_ref(
    from: *const BasePage,
    loc: SourceLocation,
) -> *const NormalPage {
    rt::check!(NullOrIs_const_NormalPage_const_BasePage_BasePage_ref(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const NormalPage
}

#[inline]
pub unsafe fn CheckedCast_const_NormalPage_BasePage_BasePage_ref(
    from: *mut BasePage,
    loc: SourceLocation,
) -> *const NormalPage {
    rt::check!(internal_NullOrIs_BasePage_ref_352_16bcd(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const NormalPage
}

#[inline]
pub unsafe fn CheckedCast_efea(from: *const BasePage, loc: SourceLocation) -> *const ReadOnlyPage {
    rt::check!(NullOrIs_a326(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const ReadOnlyPage
}

#[inline]
pub unsafe fn CheckedCast_const_ReadOnlyPage_BasePage_BasePage_ref(
    from: *mut BasePage,
    loc: SourceLocation,
) -> *const ReadOnlyPage {
    rt::check!(internal_NullOrIs_BasePage_ref_352_d2701(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const ReadOnlyPage
}

#[inline]
pub unsafe fn CheckedCast_MutablePage_BasePage_BasePage_ref(
    from: *mut BasePage,
    loc: SourceLocation,
) -> *mut MutablePage {
    rt::check!(internal_NullOrIs_BasePage_ref_352_76d3d(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut MutablePage
}

#[inline]
pub unsafe fn CheckedCast_NormalPage_BasePage_BasePage_ref(
    from: *mut BasePage,
    loc: SourceLocation,
) -> *mut NormalPage {
    rt::check!(internal_NullOrIs_BasePage_ref_352_16bcd(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut NormalPage
}

#[inline]
pub unsafe fn CheckedCast_ReadOnlyPage_BasePage_BasePage_ref(
    from: *mut BasePage,
    loc: SourceLocation,
) -> *mut ReadOnlyPage {
    rt::check!(internal_NullOrIs_BasePage_ref_352_d2701(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut ReadOnlyPage
}

#[inline]
pub unsafe fn CheckedCast_const_LargePage_const_BasePage(
    from: *const BasePage,
    loc: SourceLocation,
) -> *const LargePage {
    rt::check!(NullOrIs_const_LargePage_const_BasePage(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const LargePage
}

#[inline]
pub unsafe fn CheckedCast_const_LargePage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *const LargePage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_7a8f5(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const LargePage
}

#[inline]
pub unsafe fn CheckedCast_const_MutablePage_const_BasePage(
    from: *const BasePage,
    loc: SourceLocation,
) -> *const MutablePage {
    rt::check!(
        crate::src::objects::casting::NullOrIs_const_MutablePage_const_BasePage(from),
        V8_Fatal,
        c"NullOrIs<Derived>(from)"
    );
    from as *const MutablePage
}

#[inline]
pub unsafe fn CheckedCast_const_MutablePage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *const MutablePage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_94d3b(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const MutablePage
}

#[inline]
pub unsafe fn CheckedCast_const_NormalPage_const_BasePage(
    from: *const BasePage,
    loc: SourceLocation,
) -> *const NormalPage {
    rt::check!(NullOrIs_const_NormalPage_const_BasePage(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const NormalPage
}

#[inline]
pub unsafe fn CheckedCast_const_NormalPage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *const NormalPage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_ae57f(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const NormalPage
}

#[inline]
pub unsafe fn CheckedCast_aa13(from: *const BasePage, loc: SourceLocation) -> *const ReadOnlyPage {
    rt::check!(NullOrIs_58ab(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const ReadOnlyPage
}

#[inline]
pub unsafe fn CheckedCast_const_ReadOnlyPage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *const ReadOnlyPage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_cbac3(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const ReadOnlyPage
}

#[inline]
pub unsafe fn CheckedCast_LargePage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *mut LargePage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_7a8f5(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut LargePage
}

#[inline]
pub unsafe fn CheckedCast_MutablePage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *mut MutablePage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_94d3b(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut MutablePage
}

#[inline]
pub unsafe fn CheckedCast_NormalPage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *mut NormalPage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_ae57f(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut NormalPage
}

#[inline]
pub unsafe fn CheckedCast_ReadOnlyPage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *mut ReadOnlyPage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_cbac3(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut ReadOnlyPage
}

/// `Cast<T>(value)` casts `value` to a tagged object of type `T`, with a debug
/// check that `value` is a tagged object of type `T`. Null-valued holders are
/// allowed. Down-casts to trusted objects are not allowed to prevent mistakes.
#[inline]
pub unsafe fn Cast_ClearedWeakValue_6d6a(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    UncheckedCast_ClearedWeakValue_663a(value)
}

#[inline]
pub unsafe fn Cast_ClearedWeakValue_feba(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ClearedWeakValue {
    UncheckedCast_ClearedWeakValue_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ClearedWeakValue_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    UncheckedCast_ClearedWeakValue_Object(value)
}

#[inline]
pub unsafe fn Cast_ClearedWeakValue_a31b(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    UncheckedCast_ClearedWeakValue_0ec9(value)
}

#[inline]
pub unsafe fn Cast_ClearedWeakValue_Smi_Tagged(value: Tagged_Smi, loc: SourceLocation) -> Tagged_ClearedWeakValue {
    UncheckedCast_ClearedWeakValue_Smi(value)
}

#[inline]
pub unsafe fn Cast_ClearedWeakValue_a50c(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    UncheckedCast_ClearedWeakValue_95e3(value)
}

#[inline]
pub unsafe fn Cast_ClearedWeakValue_8d02(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    UncheckedCast_ClearedWeakValue_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_eb44(value: Tagged_ClearedWeakValue, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_ClearedWeakValue(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_1561(value: Tagged_ReadOnly_HeapObject, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_Smi_Tagged(value: Tagged_Smi, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_Smi(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_7b3a(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Object_ClearedWeakValue_Tagged(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> Tagged_Object {
    UncheckedCast_Object_ClearedWeakValue(value)
}

#[inline]
pub unsafe fn Cast_Object_1b8f(value: Tagged_ReadOnly_HeapObject, loc: SourceLocation) -> Tagged_Object {
    UncheckedCast_Object_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Object_Smi_Tagged(value: Tagged_Smi, loc: SourceLocation) -> Tagged_Object {
    UncheckedCast_Object_Smi(value)
}

#[inline]
pub unsafe fn Cast_Object_Weak_HeapObject_Tagged(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_Object {
    UncheckedCast_Object_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_a1b5(value: Tagged_ClearedWeakValue, loc: SourceLocation) -> Tagged_ReadOnly_HeapObject {
    UncheckedCast_bc15(value)
}

#[inline]
pub unsafe fn Cast_f556(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ReadOnly_HeapObject {
    UncheckedCast_ReadOnly_HeapObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_a165(value: Tagged_Object, loc: SourceLocation) -> Tagged_ReadOnly_HeapObject {
    UncheckedCast_ReadOnly_HeapObject_Object(value)
}

#[inline]
pub unsafe fn Cast_6f24(value: Tagged_ReadOnly_HeapObject, loc: SourceLocation) -> Tagged_ReadOnly_HeapObject {
    UncheckedCast_fb4a(value)
}

#[inline]
pub unsafe fn Cast_ReadOnly_HeapObject_Smi_Tagged(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> Tagged_ReadOnly_HeapObject {
    UncheckedCast_ReadOnly_HeapObject_Smi(value)
}

#[inline]
pub unsafe fn Cast_f8eb(value: Tagged_Union_Smi_FixedArray, loc: SourceLocation) -> Tagged_ReadOnly_HeapObject {
    UncheckedCast_93e5(value)
}

#[inline]
pub unsafe fn Cast_4c8d(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_ReadOnly_HeapObject {
    UncheckedCast_f04b(value)
}

#[inline]
pub unsafe fn Cast_Smi_ClearedWeakValue_Tagged(value: Tagged_ClearedWeakValue, loc: SourceLocation) -> Tagged_Smi {
    UncheckedCast_Smi_ClearedWeakValue(value)
}

#[inline]
pub unsafe fn Cast_Smi_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Smi {
    UncheckedCast_Smi_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Smi_ReadOnly_HeapObject_Tagged(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> Tagged_Smi {
    UncheckedCast_Smi_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Smi_Weak_HeapObject_Tagged(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_Smi {
    UncheckedCast_Smi_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_MaybeObject_7a11(value: Tagged_ClearedWeakValue, loc: SourceLocation) -> Tagged_MaybeObject {
    UncheckedCast_MaybeObject_ClearedWeakValue(value)
}

#[inline]
pub unsafe fn Cast_MaybeObject_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_MaybeObject {
    UncheckedCast_MaybeObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_MaybeObject_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_MaybeObject {
    UncheckedCast_MaybeObject_Object(value)
}

#[inline]
pub unsafe fn Cast_MaybeObject_403c(value: Tagged_ReadOnly_HeapObject, loc: SourceLocation) -> Tagged_MaybeObject {
    UncheckedCast_MaybeObject_ReadOnly_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_MaybeObject_Smi_Tagged(value: Tagged_Smi, loc: SourceLocation) -> Tagged_MaybeObject {
    UncheckedCast_MaybeObject_Smi(value)
}

#[inline]
pub unsafe fn Cast_MaybeObject_28f1(value: Tagged_Union_Smi_FixedArray, loc: SourceLocation) -> Tagged_MaybeObject {
    UncheckedCast_MaybeObject_Union_Smi_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_MaybeObject_3426(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_MaybeObject {
    UncheckedCast_MaybeObject_Weak_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Weak_HeapObject_f7b9(value: Tagged_ClearedWeakValue, loc: SourceLocation) -> Tagged_Weak_HeapObject {
    UncheckedCast_Weak_HeapObject_ClearedWeakValue(value)
}

#[inline]
pub unsafe fn Cast_Weak_HeapObject_9fe0(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Weak_HeapObject {
    UncheckedCast_Weak_HeapObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Weak_HeapObject_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Weak_HeapObject {
    UncheckedCast_Weak_HeapObject_Object(value)
}

#[inline]
pub unsafe fn Cast_Weak_HeapObject_8aea(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    UncheckedCast_Weak_HeapObject_e4ce(value)
}

#[inline]
pub unsafe fn Cast_Weak_HeapObject_Smi_Tagged(value: Tagged_Smi, loc: SourceLocation) -> Tagged_Weak_HeapObject {
    UncheckedCast_Weak_HeapObject_Smi(value)
}

#[inline]
pub unsafe fn Cast_Weak_HeapObject_1d40(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    UncheckedCast_Weak_HeapObject_a413(value)
}

#[inline]
pub unsafe fn Cast_Weak_HeapObject_f3f2(value: Tagged_Weak_HeapObject, loc: SourceLocation) -> Tagged_Weak_HeapObject {
    UncheckedCast_Weak_HeapObject_Weak_HeapObject(value)
}

impl internal_CastTraitsImpl_c5fcf<Weak<ByteArray>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_596_cb9fb(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        internal_Is_T_202_f305f::<FixedArray>(MakeStrong::<FixedArray>(internal_UncheckedCast_T_244_b508f::<
            Union_FixedArray_Weak_FixedArray,
            FixedArray,
        >(value)))
    }

    #[inline]
    pub unsafe fn AllowFrom_5476(value: Tagged_6c12) -> bool {
        if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        internal_Is_T_202_e23b9::<FixedArray>(MakeStrong_b80c(internal_UncheckedCast_T_244_7bf55::<
            Union_Weak_FixedArray_Weak_ByteArray,
            Union_Weak_FixedArray_Weak_ByteArray,
        >(value)))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_596_e26b4(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        Is_ByteArray_HeapObject(MakeStrong_Weak_HeapObject(UncheckedCast_Weak_HeapObject_Weak_HeapObject(value)))
    }
}

impl internal_CastTraitsImpl_c5fcf<Weak<FixedArray>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_596_f996c(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        internal_Is_T_202_fc17d::<FixedArray>(MakeStrong::<FixedArray>(internal_UncheckedCast_T_244_b508f::<
            Union_FixedArray_Weak_FixedArray,
            FixedArray,
        >(value)))
    }

    #[inline]
    pub unsafe fn AllowFrom_d186(value: Tagged_6c12) -> bool {
        if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        internal_Is_T_202_7a517::<FixedArray>(MakeStrong_b80c(internal_UncheckedCast_T_244_7bf55::<
            Union_Weak_FixedArray_Weak_ByteArray,
            Union_Weak_FixedArray_Weak_ByteArray,
        >(value)))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_596_d86a8(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        Is_FixedArray_HeapObject(MakeStrong_Weak_HeapObject(UncheckedCast_Weak_HeapObject_Weak_HeapObject(value)))
    }
}

impl internal_CastTraitsImpl_c5fcf<Weak<HeapObject>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_596_bc88d(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        internal_Is_T_202_905e7::<FixedArray>(MakeStrong::<FixedArray>(internal_UncheckedCast_T_244_b508f::<
            Union_FixedArray_Weak_FixedArray,
            FixedArray,
        >(value)))
    }

    #[inline]
    pub unsafe fn AllowFrom_48d2(value: Tagged_6c12) -> bool {
        if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        internal_Is_T_202_8f3e1::<internal_Union_e13b5<FixedArray, ByteArray>>(MakeStrong_b80c(
            internal_UncheckedCast_T_244_7bf55::<
                Union_Weak_FixedArray_Weak_ByteArray,
                Union_Weak_FixedArray_Weak_ByteArray,
            >(value),
        ))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_596_cb319(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        Is_HeapObject_HeapObject(MakeStrong_Weak_HeapObject(UncheckedCast_Weak_HeapObject_Weak_HeapObject(value)))
    }
}

impl CastTraitsImpl_Union_FixedArray_ByteArray {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_622_11162(value: Tagged_HeapObject) -> bool {
        Is_FixedArray_HeapObject(value) || Is_ByteArray_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_622_518a8(value: Tagged_Object) -> bool {
        Is_FixedArray_Object(value) || Is_ByteArray_Object(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_cb785(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        Is_FixedArray_ReadOnly_HeapObject(value) || Is_ByteArray_ReadOnly_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_622_9fd90(value: Tagged_Smi) -> bool {
        Is_FixedArray_Smi(value) || Is_ByteArray_Smi(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_8d16d(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        Is_FixedArray_1b5a(value) || Is_ByteArray_679b(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_b314a(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        Is_FixedArray_HeapObjectReference(value) || Is_ByteArray_HeapObjectReference(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_37c1b(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        Is_FixedArray_Union_Smi_FixedArray(value) || Is_ByteArray_Union_Smi_FixedArray(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_234cd(value: Tagged_MaybeObject) -> bool {
        Is_FixedArray_MaybeObject(value) || Is_ByteArray_MaybeObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_a4a18(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        Is_FixedArray_7554(value) || Is_ByteArray_168a(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_523fd(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        Is_FixedArray_Weak_HeapObject(value) || Is_ByteArray_Weak_HeapObject(value)
    }
}

impl internal_CastTraitsImpl_6e083<Union_FixedArray_Weak_ByteArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_d37f0(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        Is_FixedArray_1b5a(value) || Is_Weak_ByteArray_7397(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_92746(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        Is_FixedArray_HeapObjectReference(value) || internal_Is_T_202_3d653::<HeapObjectReference>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_fbaa7(value: Tagged_MaybeObject) -> bool {
        Is_FixedArray_MaybeObject(value) || internal_Is_T_202_3d653::<MaybeObject>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_e8b87(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        Is_FixedArray_7554(value) || internal_Is_T_202_3d653::<Union_Smi_Weak_FixedArray>(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_1b6e(value: Tagged_6c12) -> bool {
        internal_Is_T_202_d0317::<Weak<FixedArray>, Weak<ByteArray>, FixedArray>(value) || Is_Weak_ByteArray_554b(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_75dbb(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        Is_FixedArray_Weak_HeapObject(value) || Is_Weak_ByteArray_Weak_HeapObject(value)
    }
}

impl internal_CastTraitsImpl_6e083<Union_FixedArray_Weak_FixedArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_40158(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        Is_FixedArray_1b5a(value) || Is_Weak_FixedArray_c28a(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_aa145(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        Is_FixedArray_HeapObjectReference(value) || internal_Is_T_202_5c1a5::<HeapObjectReference>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_a4528(value: Tagged_MaybeObject) -> bool {
        Is_FixedArray_MaybeObject(value) || internal_Is_T_202_5c1a5::<MaybeObject>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_5b32d(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        Is_FixedArray_7554(value) || internal_Is_T_202_5c1a5::<Union_Smi_Weak_FixedArray>(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_72de(value: Tagged_6c12) -> bool {
        internal_Is_T_202_d0317::<Weak<FixedArray>, Weak<ByteArray>, FixedArray>(value)
            || Is_Weak_FixedArray_da6a(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_a7c46(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        Is_FixedArray_Weak_HeapObject(value) || Is_Weak_FixedArray_Weak_HeapObject(value)
    }
}

impl internal_CastTraitsImpl_6e083<Union_ReadOnly_FixedArray_ByteArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_622_6e2fd(value: Tagged_HeapObject) -> bool {
        Is_ReadOnly_FixedArray_HeapObject(value) || Is_ByteArray_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_622_41af7(value: Tagged_Object) -> bool {
        Is_ReadOnly_FixedArray_Object(value) || Is_ByteArray_Object(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_aa8fe(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        Is_4725(value) || Is_ByteArray_ReadOnly_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_622_3b8c7(value: Tagged_Smi) -> bool {
        Is_ReadOnly_FixedArray_Smi(value) || Is_ByteArray_Smi(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_d9a6c(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        Is_701d(value) || Is_ByteArray_679b(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_86c94(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        Is_a4db(value) || Is_ByteArray_HeapObjectReference(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_14109(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        Is_0d47(value) || Is_ByteArray_Union_Smi_FixedArray(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_aaeb6(value: Tagged_MaybeObject) -> bool {
        Is_ReadOnly_FixedArray_MaybeObject(value) || Is_ByteArray_MaybeObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_db282(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        Is_ff08(value) || Is_ByteArray_168a(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_69b0a(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        Is_fbd9(value) || Is_ByteArray_Weak_HeapObject(value)
    }
}

impl internal_CastTraitsImpl_6e083<Union_2cbb> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_622_ec0cc(value: Tagged_HeapObject) -> bool {
        Is_ReadOnly_FixedArray_HeapObject(value)
            || internal_Is_T_202_67b8d::<Tagged_HeapObject, ByteArray, false>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_622_b10ba(value: Tagged_Object) -> bool {
        Is_ReadOnly_FixedArray_Object(value) || internal_Is_T_202_67b8d::<Tagged_Object, ByteArray, false>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_cf175(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        Is_4725(value) || internal_Is_T_202_67b8d::<Tagged_ReadOnly_HeapObject, ByteArray, false>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_622_a981d(value: Tagged_Smi) -> bool {
        Is_ReadOnly_FixedArray_Smi(value) || internal_Is_T_202_67b8d::<Tagged_Smi, ByteArray, false>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_dfc64(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        Is_701d(value) || Is_Weak_ByteArray_7397(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_0a0d5(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        Is_a4db(value) || internal_Is_T_202_3d653::<HeapObjectReference>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_71b5e(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        Is_0d47(value) || internal_Is_T_202_67b8d::<Tagged_Union_Smi_FixedArray, ByteArray, false>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_82d62(value: Tagged_MaybeObject) -> bool {
        Is_ReadOnly_FixedArray_MaybeObject(value) || internal_Is_T_202_3d653::<MaybeObject>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_5982d(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        Is_ff08(value) || internal_Is_T_202_3d653::<Union_Smi_Weak_FixedArray>(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_56ec(value: Tagged_6c12) -> bool {
        internal_Is_T_202_d4289::<Weak<FixedArray>, Weak<ByteArray>, FixedArray>(value) || Is_Weak_ByteArray_554b(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_f1c6c(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        Is_fbd9(value) || Is_Weak_ByteArray_Weak_HeapObject(value)
    }
}

impl CastTraitsImpl_Union_Smi_FixedArray {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_622_8b24d(value: Tagged_HeapObject) -> bool {
        Is_Smi_HeapObject(value) || Is_FixedArray_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_622_bd0a1(value: Tagged_Object) -> bool {
        Is_Smi_Object(value) || Is_FixedArray_Object(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_993ff(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        Is_Smi_ReadOnly_HeapObject(value) || Is_FixedArray_ReadOnly_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_622_8c4b9(value: Tagged_Smi) -> bool {
        Is_Smi_Smi(value) || Is_FixedArray_Smi(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_3a168(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        internal_Is_T_202_22d3d::<Union_FixedArray_Weak_FixedArray>(value) || Is_FixedArray_1b5a(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_2769a(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        internal_Is_T_202_22d3d::<HeapObjectReference>(value) || Is_FixedArray_HeapObjectReference(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_d74e7(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        internal_Is_T_202_e82f9::<internal_Union_e13b5<Smi, FixedArray>>(value)
            || Is_FixedArray_Union_Smi_FixedArray(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_ded44(value: Tagged_MaybeObject) -> bool {
        internal_Is_T_202_22d3d::<MaybeObject>(value) || Is_FixedArray_MaybeObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_02603(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        internal_Is_T_202_22d3d::<Union_Smi_Weak_FixedArray>(value) || Is_FixedArray_7554(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_254fd(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        Is_Smi_Weak_HeapObject(value) || Is_FixedArray_Weak_HeapObject(value)
    }
}

impl internal_CastTraitsImpl_6e083<JSAny> {
    #[inline]
    pub unsafe fn internal_AllowFrom_ClearedWeakValue_Tagged_ClearedWeakValue_622_60b91(
        value: Tagged_ClearedWeakValue,
    ) -> bool {
        internal_Is_Tagged_ClearedWeakValue_202_846eb::<Smi>(value)
            || (internal_Is_Tagged_ClearedWeakValue_202_846eb::<HeapNumber>(value)
                || (internal_Is_Tagged_ClearedWeakValue_202_846eb::<BigInt>(value)
                    || (internal_Is_Tagged_ClearedWeakValue_202_846eb::<String_>(value)
                        || (internal_Is_Tagged_ClearedWeakValue_202_846eb::<Symbol>(value)
                            || (internal_Is_Tagged_ClearedWeakValue_202_846eb::<Boolean>(value)
                                || (internal_Is_Tagged_ClearedWeakValue_202_846eb::<Null>(value)
                                    || (internal_Is_Tagged_ClearedWeakValue_202_846eb::<Undefined>(value)
                                        || internal_Is_Tagged_ClearedWeakValue_202_846eb::<JSReceiver>(value))))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_622_1cd6c(value: Tagged_HeapObject) -> bool {
        Is_Smi_HeapObject(value)
            || (Is_HeapNumber_HeapObject(value)
                || (Is_BigInt_HeapObject(value)
                    || (Is_String__HeapObject(value)
                        || (Is_Symbol_HeapObject(value)
                            || (Is_Boolean_HeapObject(value)
                                || (Is_Null_HeapObject(value)
                                    || (Is_Undefined_HeapObject(value) || Is_JSReceiver_HeapObject(value))))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_6eccc(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        Is_Smi_ReadOnly_HeapObject(value)
            || (Is_HeapNumber_ReadOnly_HeapObject(value)
                || (Is_BigInt_ReadOnly_HeapObject(value)
                    || (Is_String__ReadOnly_HeapObject(value)
                        || (Is_Symbol_ReadOnly_HeapObject(value)
                            || (Is_Boolean_ReadOnly_HeapObject(value)
                                || (Is_Null_ReadOnly_HeapObject(value)
                                    || (Is_Undefined_ReadOnly_HeapObject(value)
                                        || Is_JSReceiver_ReadOnly_HeapObject(value))))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_622_4e7cc(value: Tagged_Smi) -> bool {
        Is_Smi_Smi(value)
            || (Is_HeapNumber_Smi(value)
                || (Is_BigInt_Smi(value)
                    || (Is_String__Smi(value)
                        || (Is_Symbol_Smi(value)
                            || (Is_Boolean_Smi(value)
                                || (Is_Null_Smi(value) || (Is_Undefined_Smi(value) || Is_JSReceiver_Smi(value))))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_1b5f1(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        internal_Is_T_202_22d3d::<Union_FixedArray_Weak_FixedArray>(value)
            || (Is_HeapNumber_bfde(value)
                || (Is_BigInt_2e58(value)
                    || (Is_String__cd38(value)
                        || (Is_Symbol_6d18(value)
                            || (Is_Boolean_7309(value)
                                || (Is_Null_6b92(value) || (Is_Undefined_a9ff(value) || Is_JSReceiver_1dc9(value))))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_10755(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        internal_Is_T_202_22d3d::<HeapObjectReference>(value)
            || (Is_HeapNumber_HeapObjectReference(value)
                || (Is_BigInt_HeapObjectReference(value)
                    || (Is_String__HeapObjectReference(value)
                        || (Is_Symbol_HeapObjectReference(value)
                            || (Is_Boolean_HeapObjectReference(value)
                                || (Is_Null_HeapObjectReference(value)
                                    || (Is_Undefined_HeapObjectReference(value)
                                        || Is_JSReceiver_HeapObjectReference(value))))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_bf58b(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        internal_Is_T_202_e82f9::<internal_Union_e13b5<Smi, FixedArray>>(value)
            || (internal_Is_T_202_e5513::<internal_Union_e13b5<Smi, FixedArray>>(value)
                || (Is_BigInt_Union_Smi_FixedArray(value)
                    || (Is_String__Union_Smi_FixedArray(value)
                        || (Is_Symbol_Union_Smi_FixedArray(value)
                            || (Is_Boolean_Union_Smi_FixedArray(value)
                                || (Is_Null_Union_Smi_FixedArray(value)
                                    || (Is_Undefined_Union_Smi_FixedArray(value)
                                        || internal_Is_T_202_fcde9::<internal_Union_e13b5<Smi, FixedArray>>(
                                            value,
                                        ))))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_b787d(value: Tagged_MaybeObject) -> bool {
        internal_Is_T_202_22d3d::<MaybeObject>(value)
            || (Is_HeapNumber_MaybeObject(value)
                || (Is_BigInt_MaybeObject(value)
                    || (Is_String__MaybeObject(value)
                        || (Is_Symbol_MaybeObject(value)
                            || (Is_Boolean_MaybeObject(value)
                                || (Is_Null_MaybeObject(value)
                                    || (Is_Undefined_MaybeObject(value) || Is_JSReceiver_MaybeObject(value))))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_607b2(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        internal_Is_T_202_22d3d::<Union_Smi_Weak_FixedArray>(value)
            || (Is_HeapNumber_c240(value)
                || (Is_BigInt_Union_Smi_Weak_FixedArray(value)
                    || (Is_String__9621(value)
                        || (Is_Symbol_Union_Smi_Weak_FixedArray(value)
                            || (Is_Boolean_4a89(value)
                                || (Is_Null_Union_Smi_Weak_FixedArray(value)
                                    || (Is_Undefined_a513(value) || Is_JSReceiver_cbd0(value))))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_de8fd(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        Is_Smi_Weak_HeapObject(value)
            || (Is_HeapNumber_Weak_HeapObject(value)
                || (Is_BigInt_Weak_HeapObject(value)
                    || (Is_String__Weak_HeapObject(value)
                        || (Is_Symbol_Weak_HeapObject(value)
                            || (Is_Boolean_Weak_HeapObject(value)
                                || (Is_Null_Weak_HeapObject(value)
                                    || (Is_Undefined_Weak_HeapObject(value)
                                        || Is_JSReceiver_Weak_HeapObject(value))))))))
    }
}

impl internal_CastTraitsImpl_6e083<JSPrimitive> {
    #[inline]
    pub unsafe fn internal_AllowFrom_ClearedWeakValue_Tagged_ClearedWeakValue_622_0a00d(
        value: Tagged_ClearedWeakValue,
    ) -> bool {
        internal_Is_Tagged_ClearedWeakValue_202_846eb::<Smi>(value)
            || (internal_Is_Tagged_ClearedWeakValue_202_846eb::<HeapNumber>(value)
                || (internal_Is_Tagged_ClearedWeakValue_202_846eb::<BigInt>(value)
                    || (internal_Is_Tagged_ClearedWeakValue_202_846eb::<String_>(value)
                        || (internal_Is_Tagged_ClearedWeakValue_202_846eb::<Symbol>(value)
                            || (internal_Is_Tagged_ClearedWeakValue_202_846eb::<Boolean>(value)
                                || (internal_Is_Tagged_ClearedWeakValue_202_846eb::<Null>(value)
                                    || internal_Is_Tagged_ClearedWeakValue_202_846eb::<Undefined>(value)))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_622_5dccf(value: Tagged_HeapObject) -> bool {
        Is_Smi_HeapObject(value)
            || (Is_HeapNumber_HeapObject(value)
                || (Is_BigInt_HeapObject(value)
                    || (Is_String__HeapObject(value)
                        || (Is_Symbol_HeapObject(value)
                            || (Is_Boolean_HeapObject(value)
                                || (Is_Null_HeapObject(value) || Is_Undefined_HeapObject(value)))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_622_4bedf(value: Tagged_Object) -> bool {
        Is_Smi_Object(value)
            || (Is_HeapNumber_Object(value)
                || (Is_BigInt_Object(value)
                    || (Is_String__Object(value)
                        || (Is_Symbol_Object(value)
                            || (Is_Boolean_Object(value) || (Is_Null_Object(value) || Is_Undefined_Object(value)))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_9e4db(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        Is_Smi_ReadOnly_HeapObject(value)
            || (Is_HeapNumber_ReadOnly_HeapObject(value)
                || (Is_BigInt_ReadOnly_HeapObject(value)
                    || (Is_String__ReadOnly_HeapObject(value)
                        || (Is_Symbol_ReadOnly_HeapObject(value)
                            || (Is_Boolean_ReadOnly_HeapObject(value)
                                || (Is_Null_ReadOnly_HeapObject(value) || Is_Undefined_ReadOnly_HeapObject(value)))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_622_522c7(value: Tagged_Smi) -> bool {
        Is_Smi_Smi(value)
            || (Is_HeapNumber_Smi(value)
                || (Is_BigInt_Smi(value)
                    || (Is_String__Smi(value)
                        || (Is_Symbol_Smi(value)
                            || (Is_Boolean_Smi(value) || (Is_Null_Smi(value) || Is_Undefined_Smi(value)))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_8f2eb(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        internal_Is_T_202_22d3d::<Union_FixedArray_Weak_FixedArray>(value)
            || (Is_HeapNumber_bfde(value)
                || (Is_BigInt_2e58(value)
                    || (Is_String__cd38(value)
                        || (Is_Symbol_6d18(value)
                            || (Is_Boolean_7309(value) || (Is_Null_6b92(value) || Is_Undefined_a9ff(value)))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_a9d56(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        internal_Is_T_202_22d3d::<HeapObjectReference>(value)
            || (Is_HeapNumber_HeapObjectReference(value)
                || (Is_BigInt_HeapObjectReference(value)
                    || (Is_String__HeapObjectReference(value)
                        || (Is_Symbol_HeapObjectReference(value)
                            || (Is_Boolean_HeapObjectReference(value)
                                || (Is_Null_HeapObjectReference(value) || Is_Undefined_HeapObjectReference(value)))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_977f8(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        internal_Is_T_202_e82f9::<internal_Union_e13b5<Smi, FixedArray>>(value)
            || (internal_Is_T_202_e5513::<internal_Union_e13b5<Smi, FixedArray>>(value)
                || (Is_BigInt_Union_Smi_FixedArray(value)
                    || (Is_String__Union_Smi_FixedArray(value)
                        || (Is_Symbol_Union_Smi_FixedArray(value)
                            || (Is_Boolean_Union_Smi_FixedArray(value)
                                || (Is_Null_Union_Smi_FixedArray(value)
                                    || Is_Undefined_Union_Smi_FixedArray(value)))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_e8578(value: Tagged_MaybeObject) -> bool {
        internal_Is_T_202_22d3d::<MaybeObject>(value)
            || (Is_HeapNumber_MaybeObject(value)
                || (Is_BigInt_MaybeObject(value)
                    || (Is_String__MaybeObject(value)
                        || (Is_Symbol_MaybeObject(value)
                            || (Is_Boolean_MaybeObject(value)
                                || (Is_Null_MaybeObject(value) || Is_Undefined_MaybeObject(value)))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_480b0(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        internal_Is_T_202_22d3d::<Union_Smi_Weak_FixedArray>(value)
            || (Is_HeapNumber_c240(value)
                || (Is_BigInt_Union_Smi_Weak_FixedArray(value)
                    || (Is_String__9621(value)
                        || (Is_Symbol_Union_Smi_Weak_FixedArray(value)
                            || (Is_Boolean_4a89(value)
                                || (Is_Null_Union_Smi_Weak_FixedArray(value) || Is_Undefined_a513(value)))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_22529(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        Is_Smi_Weak_HeapObject(value)
            || (Is_HeapNumber_Weak_HeapObject(value)
                || (Is_BigInt_Weak_HeapObject(value)
                    || (Is_String__Weak_HeapObject(value)
                        || (Is_Symbol_Weak_HeapObject(value)
                            || (Is_Boolean_Weak_HeapObject(value)
                                || (Is_Null_Weak_HeapObject(value) || Is_Undefined_Weak_HeapObject(value)))))))
    }
}

impl CastTraitsImpl_Number {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_622_e9a18(value: Tagged_HeapObject) -> bool {
        Is_Smi_HeapObject(value) || Is_HeapNumber_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_622_59746(value: Tagged_Object) -> bool {
        Is_Smi_Object(value) || Is_HeapNumber_Object(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_182ab(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        Is_Smi_ReadOnly_HeapObject(value) || Is_HeapNumber_ReadOnly_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_622_bf20d(value: Tagged_Smi) -> bool {
        Is_Smi_Smi(value) || Is_HeapNumber_Smi(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_b8e4d(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        internal_Is_T_202_22d3d::<Union_FixedArray_Weak_FixedArray>(value) || Is_HeapNumber_bfde(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_f67c5(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        internal_Is_T_202_22d3d::<HeapObjectReference>(value) || Is_HeapNumber_HeapObjectReference(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_27d81(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        internal_Is_T_202_e82f9::<internal_Union_e13b5<Smi, FixedArray>>(value)
            || internal_Is_T_202_e5513::<internal_Union_e13b5<Smi, FixedArray>>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_9985d(value: Tagged_MaybeObject) -> bool {
        internal_Is_T_202_22d3d::<MaybeObject>(value) || Is_HeapNumber_MaybeObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_6f671(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        internal_Is_T_202_22d3d::<Union_Smi_Weak_FixedArray>(value) || Is_HeapNumber_c240(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_11036(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        Is_Smi_Weak_HeapObject(value) || Is_HeapNumber_Weak_HeapObject(value)
    }
}

impl internal_CastTraitsImpl_6e083<MaybeObject> {
    #[inline]
    pub unsafe fn internal_AllowFrom_ClearedWeakValue_Tagged_ClearedWeakValue_622_94ae9(
        value: Tagged_ClearedWeakValue,
    ) -> bool {
        internal_Is_Tagged_ClearedWeakValue_202_846eb::<Smi>(value)
            || (internal_Is_Tagged_ClearedWeakValue_202_846eb::<HeapObject>(value)
                || internal_Is_T_202_67b8d::<Tagged_ClearedWeakValue, HeapObject, true>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_622_7362c(value: Tagged_HeapObject) -> bool {
        Is_Smi_HeapObject(value)
            || (Is_HeapObject_HeapObject(value)
                || internal_Is_T_202_67b8d::<Tagged_HeapObject, HeapObject, false>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_622_fc2f3(value: Tagged_Object) -> bool {
        Is_Smi_Object(value)
            || (Is_HeapObject_Object(value) || internal_Is_T_202_67b8d::<Tagged_Object, HeapObject, false>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_84876(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        Is_Smi_ReadOnly_HeapObject(value)
            || (Is_HeapObject_ReadOnly_HeapObject(value)
                || internal_Is_T_202_67b8d::<Tagged_ReadOnly_HeapObject, HeapObject, false>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_622_d28f7(value: Tagged_Smi) -> bool {
        Is_Smi_Smi(value)
            || (Is_HeapObject_Smi(value) || internal_Is_T_202_67b8d::<Tagged_Smi, HeapObject, false>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_13a72(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        internal_Is_T_202_22d3d::<Union_FixedArray_Weak_FixedArray>(value)
            || (Is_HeapObject_fb03(value) || Is_Weak_HeapObject_0cc1(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_74f5b(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        internal_Is_T_202_22d3d::<HeapObjectReference>(value)
            || (Is_HeapObject_HeapObjectReference(value) || internal_Is_T_202_d31bb::<HeapObjectReference>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_a6496(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        internal_Is_T_202_e82f9::<internal_Union_e13b5<Smi, FixedArray>>(value)
            || (internal_Is_T_202_aa0d9::<internal_Union_e13b5<Smi, FixedArray>>(value)
                || internal_Is_T_202_67b8d::<Tagged_Union_Smi_FixedArray, HeapObject, false>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_19a88(value: Tagged_MaybeObject) -> bool {
        internal_Is_T_202_22d3d::<MaybeObject>(value)
            || (Is_HeapObject_MaybeObject(value) || internal_Is_T_202_d31bb::<MaybeObject>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_ab767(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        internal_Is_T_202_22d3d::<Union_Smi_Weak_FixedArray>(value)
            || (Is_HeapObject_2835(value) || internal_Is_T_202_d31bb::<Union_Smi_Weak_FixedArray>(value))
    }

    #[inline]
    pub unsafe fn AllowFrom_2df2(value: Tagged_6c12) -> bool {
        internal_Is_T_202_22d3d::<Union_Weak_FixedArray_Weak_ByteArray>(value)
            || (internal_Is_T_202_51d3d::<Weak<FixedArray>, Weak<ByteArray>, FixedArray>(value)
                || Is_Weak_HeapObject_f06f(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_ebcca(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        Is_Smi_Weak_HeapObject(value)
            || (Is_HeapObject_Weak_HeapObject(value) || Is_Weak_HeapObject_Weak_HeapObject(value))
    }
}

impl internal_CastTraitsImpl_6e083<Union_Smi_ReadOnly_FixedArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_622_b2769(value: Tagged_HeapObject) -> bool {
        Is_Smi_HeapObject(value) || Is_ReadOnly_FixedArray_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_622_20263(value: Tagged_Object) -> bool {
        Is_Smi_Object(value) || Is_ReadOnly_FixedArray_Object(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_06bb7(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        Is_Smi_ReadOnly_HeapObject(value) || Is_4725(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_622_b9fbc(value: Tagged_Smi) -> bool {
        Is_Smi_Smi(value) || Is_ReadOnly_FixedArray_Smi(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_a1400(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        internal_Is_T_202_22d3d::<Union_FixedArray_Weak_FixedArray>(value) || Is_701d(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_69da7(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        internal_Is_T_202_22d3d::<HeapObjectReference>(value) || Is_a4db(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_8e8e4(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        internal_Is_T_202_e82f9::<internal_Union_e13b5<Smi, FixedArray>>(value) || Is_0d47(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_e5512(value: Tagged_MaybeObject) -> bool {
        internal_Is_T_202_22d3d::<MaybeObject>(value) || Is_ReadOnly_FixedArray_MaybeObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_482e8(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        internal_Is_T_202_22d3d::<Union_Smi_Weak_FixedArray>(value) || Is_ff08(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_867ee(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        Is_Smi_Weak_HeapObject(value) || Is_fbd9(value)
    }
}

impl internal_CastTraitsImpl_6e083<Union_Smi_Weak_FixedArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_622_fa2bb(value: Tagged_HeapObject) -> bool {
        Is_Smi_HeapObject(value) || internal_Is_T_202_67b8d::<Tagged_HeapObject, FixedArray, false>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_622_dea3d(value: Tagged_Object) -> bool {
        Is_Smi_Object(value) || internal_Is_T_202_67b8d::<Tagged_Object, FixedArray, false>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_860a8(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        Is_Smi_ReadOnly_HeapObject(value)
            || internal_Is_T_202_67b8d::<Tagged_ReadOnly_HeapObject, FixedArray, false>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_622_09db7(value: Tagged_Smi) -> bool {
        Is_Smi_Smi(value) || internal_Is_T_202_67b8d::<Tagged_Smi, FixedArray, false>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_e0144(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        internal_Is_T_202_22d3d::<Union_FixedArray_Weak_FixedArray>(value) || Is_Weak_FixedArray_c28a(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_b0b87(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        internal_Is_T_202_e82f9::<internal_Union_e13b5<Smi, FixedArray>>(value)
            || internal_Is_T_202_67b8d::<Tagged_Union_Smi_FixedArray, FixedArray, false>(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_f25c(value: Tagged_6c12) -> bool {
        internal_Is_T_202_22d3d::<Union_Weak_FixedArray_Weak_ByteArray>(value) || Is_Weak_FixedArray_da6a(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_58ac1(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        Is_Smi_Weak_HeapObject(value) || Is_Weak_FixedArray_Weak_HeapObject(value)
    }
}

impl internal_CastTraitsImpl_6e083<Union_Weak_FixedArray_ByteArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_ClearedWeakValue_Tagged_ClearedWeakValue_622_77bdf(
        value: Tagged_ClearedWeakValue,
    ) -> bool {
        internal_Is_T_202_67b8d::<Tagged_ClearedWeakValue, FixedArray, true>(value)
            || internal_Is_Tagged_ClearedWeakValue_202_846eb::<ByteArray>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_622_a9f62(value: Tagged_HeapObject) -> bool {
        internal_Is_T_202_67b8d::<Tagged_HeapObject, FixedArray, false>(value) || Is_ByteArray_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_622_8576e(value: Tagged_Object) -> bool {
        internal_Is_T_202_67b8d::<Tagged_Object, FixedArray, false>(value) || Is_ByteArray_Object(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_ReadOnly_HeapObject_Tagged_ReadOnly_HeapObject_622_62718(
        value: Tagged_ReadOnly_HeapObject,
    ) -> bool {
        internal_Is_T_202_67b8d::<Tagged_ReadOnly_HeapObject, FixedArray, false>(value)
            || Is_ByteArray_ReadOnly_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_622_61b59(value: Tagged_Smi) -> bool {
        internal_Is_T_202_67b8d::<Tagged_Smi, FixedArray, false>(value) || Is_ByteArray_Smi(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_6eec9(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        Is_Weak_FixedArray_c28a(value) || Is_ByteArray_679b(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObjectReference_Tagged_HeapObjectReference_622_5dfcb(
        value: Tagged_HeapObjectReference,
    ) -> bool {
        internal_Is_T_202_5c1a5::<HeapObjectReference>(value) || Is_ByteArray_HeapObjectReference(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_FixedArray_Tagged_Union_Smi_FixedArray_622_57115(
        value: Tagged_Union_Smi_FixedArray,
    ) -> bool {
        internal_Is_T_202_67b8d::<Tagged_Union_Smi_FixedArray, FixedArray, false>(value)
            || Is_ByteArray_Union_Smi_FixedArray(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_MaybeObject_Tagged_MaybeObject_622_f4674(value: Tagged_MaybeObject) -> bool {
        internal_Is_T_202_5c1a5::<MaybeObject>(value) || Is_ByteArray_MaybeObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_Weak_FixedArray_Tagged_Union_Smi_Weak_FixedArray_622_8d76b(
        value: Tagged_Union_Smi_Weak_FixedArray,
    ) -> bool {
        internal_Is_T_202_5c1a5::<Union_Smi_Weak_FixedArray>(value) || Is_ByteArray_168a(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_370e(value: Tagged_6c12) -> bool {
        Is_Weak_FixedArray_da6a(value)
            || internal_Is_T_202_98d49::<Weak<FixedArray>, Weak<ByteArray>, FixedArray>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_545b1(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        Is_Weak_FixedArray_Weak_HeapObject(value) || Is_ByteArray_Weak_HeapObject(value)
    }
}

impl internal_CastTraitsImpl_6e083<Union_Weak_FixedArray_Weak_ByteArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Union_FixedArray_Weak_FixedArray_Tagged_Union_FixedArray_Weak_FixedArray_622_9e95b(
        value: Tagged_Union_FixedArray_Weak_FixedArray,
    ) -> bool {
        Is_Weak_FixedArray_c28a(value) || Is_Weak_ByteArray_7397(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_8115(value: Tagged_6c12) -> bool {
        Is_Weak_FixedArray_da6a(value) || Is_Weak_ByteArray_554b(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Weak_HeapObject_Tagged_Weak_HeapObject_622_e60d6(
        value: Tagged_Weak_HeapObject,
    ) -> bool {
        Is_Weak_FixedArray_Weak_HeapObject(value) || Is_Weak_ByteArray_Weak_HeapObject(value)
    }
}

impl CastTraitsImpl_ClearedWeakValue {
    #[inline]
    pub unsafe fn AllowFrom_ClearedWeakValue(value: Tagged_ClearedWeakValue) -> bool {
        value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
    }

    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        value.base.IsCleared::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool {
        value.base.IsCleared::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
    }

    #[inline]
    pub unsafe fn AllowFrom_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
        value.base.base.IsCleared::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
    }

    #[inline]
    pub unsafe fn AllowFrom_Smi(value: Tagged_Smi) -> bool {
        value.base.IsCleared::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
        value.base.base.IsCleared::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
    }

    #[inline]
    pub unsafe fn AllowFrom_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> bool {
        value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
    }
}

impl CastTraits<ReadOnly<ByteArray>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Tagged_Object_2124e(value: Tagged_Object) -> bool {
        value.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
            && Self::internal_AllowFrom_Tagged_HeapObject_d039b(UncheckedCast_HeapObject_Object(value))
    }
}

impl CastTraits<ReadOnly<FixedArray>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Tagged_Object_1dc2d(value: Tagged_Object) -> bool {
        value.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
            && Self::internal_AllowFrom_Tagged_HeapObject_24d74(UncheckedCast_HeapObject_Object(value))
    }
}

impl CastTraits<ReadOnly<HeapObject>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Tagged_Object_94f9f(value: Tagged_Object) -> bool {
        value.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
            && Self::internal_AllowFrom_Tagged_HeapObject_b1059(UncheckedCast_HeapObject_Object(value))
    }
}
