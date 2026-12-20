// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-impl-inl.h, src/objects/tagged-impl.cc, src/objects/tagged-impl.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::stdout;
use crate::include::v8_internal::{kHeapObjectTag, kHeapObjectTagMask, kSmiTag, kSmiTagMask, kWeakHeapObjectTag};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal};
use crate::src::common::globals::{
    HeapObjectReferenceType, heap_object_reference_type, kClearedWeakHeapObjectLower32, kSystemPointerSize,
    kWeakHeapObjectMask,
};
use crate::src::common::ptr_compr::{MainCage, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::objects::casting::{Cast_HeapObject_Object_Tagged, UncheckedCast_HeapObject_Object};
use crate::src::objects::objects::{Brief, op_shl};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi};
use crate::src::strings::string_stream::StringStream;
use crate::src::utils::ostreams::OFStream;

impl<const kRefType: i32> TaggedImpl<kRefType, usize> {
    // Include the non-inl header before the rest of the headers.

    /// Returns true if this tagged value is a pointer to an object in the given
    /// cage base.
    #[inline]
    pub unsafe fn IsInMainCageBase(this: *mut Self) -> bool {
        V8HeapCompressionSchemeImpl::<MainCage>::GetPtrComprCageBaseAddress((*this).ptr_)
            == V8HeapCompressionSchemeImpl::<MainCage>::internal_base_690a9()
    }

    #[inline]
    pub unsafe fn IsInTrustedCageBase(this: *mut Self) -> bool {
        V8HeapCompressionSchemeImpl::<TrustedCage>::GetPtrComprCageBaseAddress((*this).ptr_)
            == V8HeapCompressionSchemeImpl::<TrustedCage>::internal_base_f94eb()
    }

    #[inline]
    pub unsafe fn ToSmi_Tagged_Smi_ptr(self, value: *mut Tagged_Smi) -> bool {
        if (self.ptr_ as u32 as isize & kSmiTagMask) == kSmiTag as isize {
            *value = self.ToSmi();
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn ToSmi(self) -> Tagged_Smi { Tagged_Smi::new_usize(self.ptr_) }

    //
    // TaggedImpl::GetHeapObject(Tagged<HeapObject>* result) implementation.
    //

    /// If this tagged value is a strong or weak pointer to a HeapObject, returns
    /// true and sets *result. Otherwise returns false.
    #[inline]
    pub unsafe fn GetHeapObject_Tagged_HeapObject_ptr_const<const N: bool>(
        self,
        result: *mut Tagged_HeapObject,
    ) -> bool {
        rt::check!(kIsFull, V8_Fatal, c"kIsFull");
        if !self.IsStrongOrWeak::<N>() {
            return false;
        }
        *result = self.GetHeapObject::<N>();
        true
    }

    #[inline]
    pub unsafe fn GetHeapObject_Isolate_ptr_Tagged_HeapObject_ptr_const<const N: bool>(
        self,
        isolate: *mut Isolate,
        result: *mut Tagged_HeapObject,
    ) -> bool {
        if kIsFull {
            return self.GetHeapObject_Tagged_HeapObject_ptr_const::<N>(result);
        }
        // Implementation for compressed pointers.
        if !self.IsStrongOrWeak::<N>() {
            return false;
        }
        *result = self.GetHeapObject_Isolate_ptr_const::<N>(isolate);
        true
    }

    //
    // TaggedImpl::GetHeapObject(Tagged<HeapObject>* result,
    //                           HeapObjectReferenceType* reference_type)
    // implementation.
    //

    #[inline]
    pub unsafe fn GetHeapObject_Tagged_HeapObject_ptr_HeapObjectReferenceType_p<const N: bool>(
        this: *const Self,
        result: *mut Tagged_HeapObject,
        reference_type: *mut HeapObjectReferenceType,
    ) -> bool {
        rt::check!(kIsFull, V8_Fatal, c"kIsFull");
        if !(*this).IsStrongOrWeak::<N>() {
            return false;
        }
        *reference_type = if (*this).IsWeakOrCleared::<N>() {
            heap_object_reference_type::WEAK
        } else {
            heap_object_reference_type::STRONG
        };
        *result = (*this).GetHeapObject::<N>();
        true
    }

    #[inline]
    pub unsafe fn GetHeapObject_Isolate_ptr_Tagged_HeapObject_ptr_HeapObjectRef<const N: bool>(
        this: *const Self,
        isolate: *mut Isolate,
        result: *mut Tagged_HeapObject,
        reference_type: *mut HeapObjectReferenceType,
    ) -> bool {
        if kIsFull {
            return Self::GetHeapObject_Tagged_HeapObject_ptr_HeapObjectReferenceType_p::<N>(
                this,
                result,
                reference_type,
            );
        }
        // Implementation for compressed pointers.
        if !(*this).IsStrongOrWeak::<N>() {
            return false;
        }
        *reference_type = if (*this).IsWeakOrCleared::<N>() {
            heap_object_reference_type::WEAK
        } else {
            heap_object_reference_type::STRONG
        };
        *result = (*this).GetHeapObject_Isolate_ptr_const::<N>(isolate);
        true
    }

    //
    // The following set of methods get HeapObject out of the tagged value
    // which may involve decompression in which case the isolate root is required.
    // If the pointer compression is not enabled then the variants with
    // isolate parameter will be exactly the same as the ones witout isolate
    // parameter.
    //

    //
    // TaggedImpl::GetHeapObjectIfStrong(Tagged<HeapObject>* result) implementation.
    //

    /// If this tagged value is a strong pointer to a HeapObject, returns true and
    /// sets *result. Otherwise returns false.
    #[inline]
    pub unsafe fn GetHeapObjectIfStrong<const N: bool>(self, result: *mut Tagged_HeapObject) -> bool {
        rt::check!(kIsFull, V8_Fatal, c"kIsFull");
        if self.IsStrong::<N>() {
            *result =
                Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(self.ptr_), SourceLocation::CurrentIfDebug());
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn GetHeapObjectIfStrong_Isolate_ptr<const N: bool>(
        self,
        isolate: *mut Isolate,
        result: *mut Tagged_HeapObject,
    ) -> bool {
        if kIsFull {
            return self.GetHeapObjectIfStrong::<N>(result);
        }
        // Implementation for compressed pointers.
        if self.IsStrong::<N>() {
            *result = Cast_HeapObject_Object_Tagged(
                Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(
                    self.ptr_ as u32,
                )),
                SourceLocation::CurrentIfDebug(),
            );
            return true;
        }
        false
    }

    //
    // TaggedImpl::GetHeapObjectAssumeStrong() implementation.
    //

    /// DCHECKs that this tagged value is a strong pointer to a HeapObject and
    /// returns the HeapObject.
    #[inline]
    pub unsafe fn GetHeapObjectAssumeStrong(self) -> Tagged_HeapObject {
        rt::check!(kIsFull, V8_Fatal, c"kIsFull");
        Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(self.ptr_), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetHeapObjectAssumeStrong_Isolate_ptr(self, isolate: *mut Isolate) -> Tagged_HeapObject {
        if kIsFull {
            return self.GetHeapObjectAssumeStrong();
        }
        // Implementation for compressed pointers.
        Cast_HeapObject_Object_Tagged(
            Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(
                self.ptr_ as u32,
            )),
            SourceLocation::CurrentIfDebug(),
        )
    }

    //
    // TaggedImpl::GetHeapObjectIfWeak(Tagged<HeapObject>* result) implementation
    //

    /// If this tagged value is a weak pointer to a HeapObject, returns true and
    /// sets *result. Otherwise returns false.
    #[inline]
    pub unsafe fn GetHeapObjectIfWeak<const N: bool>(self, result: *mut Tagged_HeapObject) -> bool {
        rt::check!(kIsFull, V8_Fatal, c"kIsFull");
        if N {
            if self.IsWeak::<N>() {
                *result = self.GetHeapObject::<N>();
                return true;
            }
            false
        } else {
            false
        }
    }

    #[inline]
    pub unsafe fn GetHeapObjectIfWeak_Isolate_ptr<const N: bool>(
        self,
        isolate: *mut Isolate,
        result: *mut Tagged_HeapObject,
    ) -> bool {
        if kIsFull {
            return self.GetHeapObjectIfWeak::<N>(result);
        }
        // Implementation for compressed pointers.
        if N {
            if self.IsWeak::<N>() {
                *result = self.GetHeapObject_Isolate_ptr_const::<N>(isolate);
                return true;
            }
            false
        } else {
            false
        }
    }

    //
    // TaggedImpl::GetHeapObjectAssumeWeak() implementation.
    //

    /// DCHECKs that this tagged value is a weak pointer to a HeapObject and
    /// returns the HeapObject.
    #[inline]
    pub unsafe fn GetHeapObjectAssumeWeak<const N: bool>(self) -> Tagged_HeapObject {
        rt::check!(kIsFull, V8_Fatal, c"kIsFull");
        self.GetHeapObject::<N>()
    }

    #[inline]
    pub unsafe fn GetHeapObjectAssumeWeak_Isolate_ptr<const N: bool>(self, isolate: *mut Isolate) -> Tagged_HeapObject {
        if kIsFull {
            return self.GetHeapObjectAssumeWeak::<N>();
        }
        // Implementation for compressed pointers.
        self.GetHeapObject_Isolate_ptr_const::<N>(isolate)
    }

    //
    // TaggedImpl::GetHeapObject() implementation.
    //

    /// DCHECKs that this tagged value is a strong or a weak pointer to a
    /// HeapObject and returns the HeapObject.
    #[inline]
    pub unsafe fn GetHeapObject<const N: bool>(self) -> Tagged_HeapObject {
        rt::check!(kIsFull, V8_Fatal, c"kIsFull");
        if N {
            Cast_HeapObject_Object_Tagged(
                Tagged_Object::new_usize(self.ptr_ & !kWeakHeapObjectMask),
                SourceLocation::CurrentIfDebug(),
            )
        } else {
            Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(self.ptr_), SourceLocation::CurrentIfDebug())
        }
    }

    #[inline]
    pub unsafe fn GetHeapObject_Isolate_ptr_const<const N: bool>(self, isolate: *mut Isolate) -> Tagged_HeapObject {
        if kIsFull {
            return self.GetHeapObject::<N>();
        }
        // Implementation for compressed pointers.
        if N {
            Cast_HeapObject_Object_Tagged(
                Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(
                    (self.ptr_ as u32 as usize & !kWeakHeapObjectMask) as u32,
                )),
                SourceLocation::CurrentIfDebug(),
            )
        } else {
            Cast_HeapObject_Object_Tagged(
                Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(
                    self.ptr_ as u32,
                )),
                SourceLocation::CurrentIfDebug(),
            )
        }
    }

    //
    // TaggedImpl::GetHeapObjectOrSmi() implementation.
    //

    /// DCHECKs that this tagged value is a strong or a weak pointer to a
    /// HeapObject or a Smi and returns the HeapObject or Smi.
    #[inline]
    pub unsafe fn GetHeapObjectOrSmi<const N: bool>(self) -> Tagged_Object {
        rt::check!(kIsFull, V8_Fatal, c"kIsFull");
        if self.internal_IsSmi_const_be119() {
            return Tagged_Object::new_usize(self.ptr_);
        }
        Tagged_Object::new_TaggedImpl_1_usize(self.GetHeapObject::<N>().base)
    }

    #[inline]
    pub unsafe fn GetHeapObjectOrSmi_Isolate_ptr<const N: bool>(self, isolate: *mut Isolate) -> Tagged_Object {
        self.GetHeapObjectOrSmi::<N>()
    }

    #[inline(always)]
    pub unsafe fn internal_new_ad9d5() -> Self { Self { ptr_: 0 } }

    /// Don't use this operator for comparing with stale or invalid pointers
    /// because CheckObjectComparisonAllowed() might crash when trying to access
    /// the object's page header. Use SafeEquals() instead.
    #[inline]
    pub unsafe fn op_eq<const kOtherRefType: i32>(self, other: TaggedImpl<kOtherRefType, usize>) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        self.ptr_ as u32 == other.ptr() as u32
    }

    /// Don't use this operator for comparing with stale or invalid pointers
    /// because CheckObjectComparisonAllowed() might crash when trying to access
    /// the object's page header. Use SafeEquals() instead.
    #[inline]
    pub unsafe fn op_ne<const kOtherRefType: i32>(self, other: TaggedImpl<kOtherRefType, usize>) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        self.ptr_ as u32 != other.ptr() as u32
    }

    /// For using in std::set and std::map.
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        (self.ptr_ as u32) < other.ptr() as u32
    }

    /// Returns true if this tagged value is a strong pointer to a HeapObject or
    /// Smi.
    #[inline]
    pub unsafe fn IsObject<const N: bool>(self) -> bool { !self.IsWeakOrCleared::<N>() }

    /// Returns true if this tagged value is a Smi.
    #[inline]
    pub unsafe fn internal_IsSmi_const_be119(self) -> bool {
        (self.ptr_ as u32 as isize & kSmiTagMask) == kSmiTag as isize
    }

    /// Returns true if this tagged value is a strong pointer to a HeapObject.
    #[inline]
    pub unsafe fn IsHeapObject<const N: bool>(self) -> bool { self.IsStrong::<N>() }

    /// Returns true if this tagged value is a cleared weak reference.
    #[inline]
    pub unsafe fn IsCleared<const N: bool>(self) -> bool { N && self.ptr_ as u32 == kClearedWeakHeapObjectLower32 }

    /// Returns true if this tagged value is a strong or weak pointer to a
    /// HeapObject.
    #[inline]
    pub unsafe fn IsStrongOrWeak<const N: bool>(self) -> bool {
        !self.internal_IsSmi_const_be119() && !self.IsCleared::<N>()
    }

    /// Returns true if this tagged value is a strong pointer to a HeapObject.
    #[inline]
    pub unsafe fn IsStrong<const N: bool>(self) -> bool {
        if N {
            (self.ptr_ as u32 as isize & kHeapObjectTagMask) == kHeapObjectTag as isize
        } else {
            !self.internal_IsSmi_const_be119()
        }
    }

    /// Returns true if this tagged value is a strong pointer to a HeapObject, or a
    /// Smi.
    #[inline]
    pub unsafe fn IsStrongOrSmi<const N: bool>(self) -> bool {
        !N || (self.ptr_ as u32 as isize & kHeapObjectTagMask) != kWeakHeapObjectTag as isize
    }

    /// Returns true if this tagged value is a weak pointer to a HeapObject.
    #[inline]
    pub unsafe fn IsWeak<const N: bool>(self) -> bool { self.IsWeakOrCleared::<N>() && !self.IsCleared::<N>() }

    /// Returns true if this tagged value is a weak pointer to a HeapObject or
    /// cleared weak reference.
    #[inline]
    pub unsafe fn IsWeakOrCleared<const N: bool>(self) -> bool {
        N && (self.ptr_ as u32 as isize & kHeapObjectTagMask) == kWeakHeapObjectTag as isize
    }
}

// For IsCodeSpaceObject().

/// When V8_EXTERNAL_CODE_SPACE or V8_ENABLE_SANDBOX is enabled, comparing
/// objects in the code- or trusted space with "regular" objects by looking only
/// at compressed values is not correct. Full pointers must be compared instead.
pub unsafe fn CheckObjectComparisonAllowed(a: usize, b: usize) -> bool {
    // LINT.IfChange(CheckObjectComparisonAllowed)
    if (a as u32 as isize & kHeapObjectTagMask) != kHeapObjectTag as isize
        || (b as u32 as isize & kHeapObjectTagMask) != kHeapObjectTag as isize
    {
        return true;
    }
    // This function may be called while a DisallowSandboxAccess scope is active
    // when comparing pointers to in-sandbox objects (which is allowed even when
    // sandbox access is forbidden). As it ends up reading in-sandbox data, we
    // need to temporarily allow sandbox access here.
    let obj_a = UncheckedCast_HeapObject_Object(Tagged_Object::new_usize(a));
    let obj_b = UncheckedCast_HeapObject_Object(Tagged_Object::new_usize(b));
    // This check might fail when we try to compare objects in different pointer
    // compression cages (e.g. the one used by code space or trusted space) with
    // each other. The main legitimate case when such "mixed" comparison could
    // happen is comparing two AbstractCode objects. If that's the case one must
    // use AbstractCode's == operator instead of Object's one or SafeEquals().
    let _cmp = CmpEQImpl_bool_bool(TrustedHeapLayout::InCodeSpace(obj_a), TrustedHeapLayout::InCodeSpace(obj_b));
    rt::check!(_cmp, V8_Fatal, c"TrustedHeapLayout::InCodeSpace(obj_a) == TrustedHeapLayout::InCodeSpace(obj_b)");
    let _cmp = CmpEQImpl_bool_bool(TrustedHeapLayout::InTrustedSpace(obj_a), TrustedHeapLayout::InTrustedSpace(obj_b));
    rt::check!(_cmp, V8_Fatal, c"TrustedHeapLayout::InTrustedSpace(obj_a) == TrustedHeapLayout::InTrustedSpace(obj_b)");
    true
}

/// Prints this object without details.
pub unsafe fn ShortPrint__IO_FILE_ptr<const kRefType: i32>(ptr: TaggedImpl<kRefType, usize>, out: *mut _IO_FILE) {
    rt::local!(os, OFStream);
    OFStream::ctor(os, out);
    let _os = rt::guard(os);
    op_shl(os as *mut ostream, &Brief::new::<kRefType>(ptr));
}

/// Prints this object without details to a message accumulator.
pub unsafe fn ShortPrint_StringStream_ptr<const kRefType: i32>(
    ptr: TaggedImpl<kRefType, usize>,
    accumulator: *mut StringStream,
) {
    rt::local!(os, ostringstream);
    ostringstream::ctor(os);
    let _os = rt::guard(os);
    op_shl(os as *mut ostream, &Brief::new::<kRefType>(ptr));
    {
        rt::temp!(t_1, basic_string<i8>);
        ostringstream::str__const(t_1.p(), os);
        StringStream::Add(
            accumulator,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(<basic_string<i8>>::__Cr_c_str_const_e0295(
                t_1.live(),
            )),
        );
    }
}

pub unsafe fn ShortPrint<const kRefType: i32>(ptr: TaggedImpl<kRefType, usize>, os: *mut ostream) {
    op_shl(os, &Brief::new::<kRefType>(ptr));
}

/// An TaggedImpl is a base class for Object (which is either a Smi or a strong
/// reference to a HeapObject) and Tagged<MaybeObject> (which is either a Smi, a
/// strong reference to a HeapObject, a weak reference to a HeapObject, or a
/// cleared weak reference. This class provides storage and one canonical
/// implementation of various predicates that check Smi and heap object tags'
/// values and also take into account whether the tagged value is expected to be
/// weak reference to a HeapObject or cleared weak reference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedImpl<const kRefType: i32, StorageType> {
    pub ptr_: StorageType,
}

/// True for those TaggedImpl instantiations that represent uncompressed
/// tagged values and false for TaggedImpl instantiations that represent
/// compressed tagged values.
pub const kIsFull: bool = size_of::<usize>() == kSystemPointerSize as usize;

impl TaggedImpl<1, usize> {
    pub const internal_kCanBeWeak_5d8ac: bool = 1 == heap_object_reference_type::WEAK;

    /// A variant of operator== which allows comparing objects in different
    /// pointer compression cages. In particular, this should be used when
    /// comparing objects in trusted- or code space with objects in the main
    /// pointer compression cage.
    #[inline]
    pub unsafe fn SafeEquals_1(self, other: Self) -> bool { self.ptr_ == other.ptr() }

    /// Cast operation is available only for full non-weak tagged values.
    #[inline]
    pub unsafe fn cast_HeapObject(self) -> Tagged_HeapObject {
        rt::check!(kIsFull, V8_Fatal, c"kIsFull");
        Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(self.ptr_), SourceLocation::CurrentIfDebug())
    }
}

impl TaggedImpl<0, usize> {
    pub const internal_kCanBeWeak_c7965: bool = 0 == heap_object_reference_type::WEAK;
}

impl<const kRefType: i32> TaggedImpl<kRefType, u32> {
    #[inline(always)]
    pub unsafe fn internal_new_bac49() -> Self { Self { ptr_: 0 } }
}

impl<const kRefType: i32, StorageType: Copy> TaggedImpl<kRefType, StorageType> {
    #[inline(always)]
    pub unsafe fn new_T(ptr: StorageType) -> Self { Self { ptr_: ptr } }

    #[inline(always)]
    pub unsafe fn ptr(self) -> StorageType { self.ptr_ }

    #[inline]
    pub unsafe fn ptr_location(this: *mut Self) -> *mut StorageType { &raw mut (*this).ptr_ }

    #[inline]
    pub unsafe fn ptr_location_const(this: *const Self) -> *const StorageType { &raw const (*this).ptr_ }
}

impl TaggedImpl<1, u32> {
    #[inline]
    pub unsafe fn op_eq_1_usize(self, other: TaggedImpl<1, usize>) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        self.ptr_ == other.ptr() as u32
    }

    #[inline]
    pub unsafe fn internal_IsSmi_const_59ac9(self) -> bool { (self.ptr_ as isize & kSmiTagMask) == kSmiTag as isize }
}

pub unsafe fn Print_1_usize(ptr: TaggedImpl<1, usize>) { ShortPrint__IO_FILE_ptr::<1>(ptr, *stdout.p()); }

pub unsafe fn Print_1_usize_ostream_ref(ptr: TaggedImpl<1, usize>, os: *mut ostream) { ShortPrint::<1>(ptr, os); }
