// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-impl-inl.h, src/objects/tagged-impl.cc, src/objects/tagged-impl.h

use crate::imports::stdout;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, HEAP_OBJECT_TAG_MASK, WEAK_HEAP_OBJECT_TAG};
use crate::include::v8_maybe::New;
use crate::lib::ostream::ostream;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::logging::{check, check_eq};
use crate::src::common::globals::{
    CLEARED_WEAK_HEAP_OBJECT_LOWER32, HeapObjectReferenceType, SYSTEM_POINTER_SIZE, WEAK_HEAP_OBJECT_MASK, has_smi_tag,
};
use crate::src::common::ptr_compr::{TrustedSpaceCompressionScheme, V8HeapCompressionScheme};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::objects::casting;
use crate::src::objects::casting::{cast, unchecked_cast};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{Brief, Object, print_brief};
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::strings::string_stream::StringStream;
use crate::src::utils::ostreams::OFStream;
use rt::{Place as _, Ptr, Text as _};

/// An TaggedImpl is a base class for Object (which is either a Smi or a strong
/// reference to a HeapObject) and Tagged<MaybeObject> (which is either a Smi, a
/// strong reference to a HeapObject, a weak reference to a HeapObject, or a
/// cleared weak reference. This class provides storage and one canonical
/// implementation of various predicates that check Smi and heap object tags'
/// values and also take into account whether the tagged value is expected to be
/// weak reference to a HeapObject or cleared weak reference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedImpl<const REF_TYPE: i32, StorageType> {
    pub ptr: StorageType,
}

/// True for those TaggedImpl instantiations that represent uncompressed
/// tagged values and false for TaggedImpl instantiations that represent
/// compressed tagged values.
pub const IS_FULL: bool = size_of::<usize>() == SYSTEM_POINTER_SIZE as usize;

impl TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize> {
    pub const CAN_BE_WEAK_STRONG: bool = HeapObjectReferenceType::STRONG as i32 == HeapObjectReferenceType::WEAK as i32;

    /// A variant of operator== which allows comparing objects in different
    /// pointer compression cages. In particular, this should be used when
    /// comparing objects in trusted- or code space with objects in the main
    /// pointer compression cage.
    #[inline]
    pub unsafe fn safe_equals(self, other: Self) -> bool { self.ptr == other.ptr() }

    /// Returns true if this tagged value is a strong pointer to a HeapObject.
    #[inline]
    pub unsafe fn is_heap_object_strong(self) -> bool { self.is_strong::<{ Self::CAN_BE_WEAK_STRONG }>() }

    /// Returns true if this tagged value is a cleared weak reference.
    #[inline]
    pub unsafe fn is_cleared_strong(self) -> bool {
        Self::CAN_BE_WEAK_STRONG && self.ptr as u32 == CLEARED_WEAK_HEAP_OBJECT_LOWER32
    }

    /// Returns true if this tagged value is a weak pointer to a HeapObject.
    #[inline]
    pub unsafe fn is_weak_strong(self) -> bool { self.is_weak_or_cleared_strong() && !self.is_cleared_strong() }

    /// Returns true if this tagged value is a weak pointer to a HeapObject or
    /// cleared weak reference.
    #[inline]
    pub unsafe fn is_weak_or_cleared_strong(self) -> bool {
        Self::CAN_BE_WEAK_STRONG && (self.ptr as u32 as isize & HEAP_OBJECT_TAG_MASK) == WEAK_HEAP_OBJECT_TAG as isize
    }

    /// Cast operation is available only for full non-weak tagged values.
    #[inline]
    pub unsafe fn cast(self) -> TaggedHeapObject {
        check!();
        // DCHECK(!HAS_WEAK_HEAP_OBJECT_TAG(ptr));
        cast::<HeapObject, Object, _, _>(TaggedObject::with_usize(self.ptr))
    }

    //
    // TaggedImpl::GetHeapObject(Tagged<HeapObject>* result) implementation.

    /// If this tagged value is a strong or weak pointer to a HeapObject, returns
    /// true and sets *result. Otherwise returns false.
    #[inline]
    pub unsafe fn get_heap_object_with_result_strong(self, result: Ptr<TaggedHeapObject>) -> bool {
        check!();
        if !self.is_strong_or_weak() {
            return false;
        }
        *result.m() = self.get_heap_object_strong();
        true
    }

    //
    // The following set of methods get HeapObject out of the tagged value
    // which may involve decompression in which case the isolate root is required.
    // If the pointer compression is not enabled then the variants with
    // isolate parameter will be exactly the same as the ones witout isolate
    // parameter.

    //
    // TaggedImpl::GetHeapObjectIfStrong(Tagged<HeapObject>* result) implementation.

    /// If this tagged value is a strong pointer to a HeapObject, returns true and
    /// sets *result. Otherwise returns false.
    #[inline]
    pub unsafe fn get_heap_object_if_strong_strong(self, result: Ptr<TaggedHeapObject>) -> bool {
        check!();
        if self.is_strong::<{ Self::CAN_BE_WEAK_STRONG }>() {
            *result.m() = cast::<HeapObject, Object, _, _>(TaggedObject::with_usize(self.ptr));
            return true;
        }
        false
    }

    //
    // TaggedImpl::GetHeapObjectIfWeak(Tagged<HeapObject>* result) implementation

    /// If this tagged value is a weak pointer to a HeapObject, returns true and
    /// sets *result. Otherwise returns false.
    #[inline]
    pub unsafe fn get_heap_object_if_weak_strong(self, result: Ptr<TaggedHeapObject>) -> bool {
        check!();
        if Self::CAN_BE_WEAK_STRONG {
            if self.is_weak_strong() {
                *result.m() = self.get_heap_object_strong();
                return true;
            }
            false
        } else {
            false
        }
    }

    //
    // TaggedImpl::get_heap_object_assume_weak() implementation.

    /// DCHECKs that this tagged value is a weak pointer to a HeapObject and
    /// returns the HeapObject.
    #[inline]
    pub unsafe fn get_heap_object_assume_weak_strong(self) -> TaggedHeapObject {
        check!();
        // DCHECK(IsWeak());
        self.get_heap_object_strong()
    }

    //
    // TaggedImpl::GetHeapObject() implementation.

    /// DCHECKs that this tagged value is a strong or a weak pointer to a
    /// HeapObject and returns the HeapObject.
    #[inline]
    pub unsafe fn get_heap_object_strong(self) -> TaggedHeapObject {
        check!();
        // DCHECK(!is_smi());
        if Self::CAN_BE_WEAK_STRONG {
            cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(self.ptr & !WEAK_HEAP_OBJECT_MASK))
        } else {
            cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(self.ptr))
        }
    }
}

impl TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize> {
    pub const CAN_BE_WEAK_WEAK: bool = HeapObjectReferenceType::WEAK as i32 == HeapObjectReferenceType::WEAK as i32;

    /// Don't use this operator for comparing with stale or invalid pointers
    /// because check_object_comparison_allowed() might crash when trying to access
    /// the object's page header. Use safe_equals() instead.
    #[inline]
    pub unsafe fn eq_strong(self, other: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        self.ptr as u32 == other.ptr() as u32
    }

    /// Don't use this operator for comparing with stale or invalid pointers
    /// because check_object_comparison_allowed() might crash when trying to access
    /// the object's page header. Use safe_equals() instead.
    #[inline]
    pub unsafe fn ne_strong(self, other: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        self.ptr as u32 != other.ptr() as u32
    }

    #[inline]
    pub unsafe fn is_heap_object_weak(self) -> bool { self.is_strong::<{ Self::CAN_BE_WEAK_WEAK }>() }

    #[inline]
    pub unsafe fn is_cleared_weak(self) -> bool {
        Self::CAN_BE_WEAK_WEAK && self.ptr as u32 == CLEARED_WEAK_HEAP_OBJECT_LOWER32
    }

    #[inline]
    pub unsafe fn is_weak_weak(self) -> bool { self.is_weak_or_cleared_weak() && !self.is_cleared_weak() }

    #[inline]
    pub unsafe fn is_weak_or_cleared_weak(self) -> bool {
        Self::CAN_BE_WEAK_WEAK && (self.ptr as u32 as isize & HEAP_OBJECT_TAG_MASK) == WEAK_HEAP_OBJECT_TAG as isize
    }

    #[inline]
    pub unsafe fn get_heap_object_with_result_weak(self, result: Ptr<TaggedHeapObject>) -> bool {
        check!();
        if !self.is_strong_or_weak() {
            return false;
        }
        *result.m() = self.get_heap_object_weak();
        true
    }

    #[inline]
    pub unsafe fn get_heap_object_if_strong_weak(self, result: Ptr<TaggedHeapObject>) -> bool {
        check!();
        if self.is_strong::<{ Self::CAN_BE_WEAK_WEAK }>() {
            *result.m() = cast::<HeapObject, Object, _, _>(TaggedObject::with_usize(self.ptr));
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn get_heap_object_if_weak_weak(self, result: Ptr<TaggedHeapObject>) -> bool {
        check!();
        if Self::CAN_BE_WEAK_WEAK {
            if self.is_weak_weak() {
                *result.m() = self.get_heap_object_weak();
                return true;
            }
            false
        } else {
            false
        }
    }

    #[inline]
    pub unsafe fn get_heap_object_assume_weak_weak(self) -> TaggedHeapObject {
        check!();
        // DCHECK(IsWeak());
        self.get_heap_object_weak()
    }

    #[inline]
    pub unsafe fn get_heap_object_weak(self) -> TaggedHeapObject {
        check!();
        // DCHECK(!is_smi());
        if Self::CAN_BE_WEAK_WEAK {
            cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(self.ptr & !WEAK_HEAP_OBJECT_MASK))
        } else {
            cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(self.ptr))
        }
    }
}

impl<const REF_TYPE: i32> TaggedImpl<REF_TYPE, u32> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { ptr: 0 } }
}

impl<const REF_TYPE: i32> TaggedImpl<REF_TYPE, usize> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { ptr: 0 } }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        self.ptr as u32 == other.ptr() as u32
    }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        self.ptr as u32 != other.ptr() as u32
    }

    /// For using in std::set and std::map.
    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        (self.ptr as u32) < other.ptr() as u32
    }

    /// Returns true if this tagged value is a strong pointer to a HeapObject or
    /// Smi.
    #[inline]
    pub unsafe fn is_object(self) -> bool
    where
        Self: IsWeakOrCleared,
    {
        !<Self as IsWeakOrCleared>::is_weak_or_cleared(&self)
    }

    /// Returns true if this tagged value is a Smi.
    #[inline]
    pub unsafe fn is_smi(self) -> bool { has_smi_tag!(self.ptr as u32) }

    /// Returns true if this tagged value is a strong or weak pointer to a
    /// HeapObject.
    #[inline]
    pub unsafe fn is_strong_or_weak(self) -> bool
    where
        Self: IsCleared,
    {
        !self.is_smi() && !<Self as IsCleared>::is_cleared(&self)
    }

    /// Returns true if this tagged value is a strong pointer to a HeapObject.
    #[inline]
    pub unsafe fn is_strong<const N: bool>(self) -> bool {
        // DCHECK(kCanBeWeak || (!is_smi() == HAS_STRONG_HEAP_OBJECT_TAG(ptr)));
        if N { (self.ptr as u32 as isize & HEAP_OBJECT_TAG_MASK) == HEAP_OBJECT_TAG as isize } else { !self.is_smi() }
    }

    /// Returns true if this tagged value is a strong pointer to a HeapObject, or a
    /// Smi.
    #[inline]
    pub unsafe fn is_strong_or_smi<const N: bool>(self) -> bool {
        !N || !((self.ptr as u32 as isize & HEAP_OBJECT_TAG_MASK) == WEAK_HEAP_OBJECT_TAG as isize)
    }

    // Include the non-inl header before the rest of the headers.

    /// Returns true if this tagged value is a pointer to an object in the given
    /// cage base.
    #[inline]
    // DCHECK(!is_smi());
    pub unsafe fn is_in_main_cage_base(&self) -> bool {
        V8HeapCompressionScheme::get_ptr_compr_cage_base_address(self.ptr) == V8HeapCompressionScheme::base()
    }

    #[inline]
    // DCHECK(!is_smi());
    pub unsafe fn is_in_trusted_cage_base(&self) -> bool {
        TrustedSpaceCompressionScheme::get_ptr_compr_cage_base_address(self.ptr)
            == TrustedSpaceCompressionScheme::base()
    }

    #[inline]
    pub unsafe fn to_smi_with_value(self, value: Ptr<TaggedSmi>) -> bool {
        if has_smi_tag!(self.ptr as u32) {
            *value.m() = self.to_smi();
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn to_smi(self) -> TaggedSmi { TaggedSmi::with_ptr(self.ptr) }

    #[inline]
    pub unsafe fn get_heap_object_with_isolate_and_result<const N: bool>(
        self,
        isolate: Ptr<Isolate>,
        result: Ptr<TaggedHeapObject>,
    ) -> bool
    where
        Self: GetHeapObjectWithResult + IsCleared + GetHeapObject,
    {
        if IS_FULL {
            return <Self as GetHeapObjectWithResult>::get_heap_object(&self, result);
        }
        // Implementation for compressed pointers.
        if !self.is_strong_or_weak() {
            return false;
        }
        *result.m() = self.get_heap_object_with_isolate::<N>(isolate);
        true
    }

    //
    // TaggedImpl::GetHeapObject(Tagged<HeapObject>* result,
    //                           HeapObjectReferenceType* reference_type)
    // implementation.

    #[inline]
    pub unsafe fn get_heap_object_with_result_and_reference_type(
        &self,
        result: Ptr<TaggedHeapObject>,
        reference_type: Ptr<HeapObjectReferenceType>,
    ) -> bool
    where
        Self: IsCleared + IsWeakOrCleared + GetHeapObject,
    {
        check!();
        if !self.is_strong_or_weak() {
            return false;
        }
        *reference_type.m() = if <Self as IsWeakOrCleared>::is_weak_or_cleared(self) {
            HeapObjectReferenceType::WEAK
        } else {
            HeapObjectReferenceType::STRONG
        };
        *result.m() = <Self as GetHeapObject>::get_heap_object(self);
        true
    }

    #[inline]
    pub unsafe fn get_heap_object_with_isolate_and_result_and_reference_type<const N: bool>(
        &self,
        isolate: Ptr<Isolate>,
        result: Ptr<TaggedHeapObject>,
        reference_type: Ptr<HeapObjectReferenceType>,
    ) -> bool
    where
        Self: IsCleared + IsWeakOrCleared + GetHeapObject,
    {
        if IS_FULL {
            return self.get_heap_object_with_result_and_reference_type(result, reference_type);
        }
        // Implementation for compressed pointers.
        if !self.is_strong_or_weak() {
            return false;
        }
        *reference_type.m() = if <Self as IsWeakOrCleared>::is_weak_or_cleared(self) {
            HeapObjectReferenceType::WEAK
        } else {
            HeapObjectReferenceType::STRONG
        };
        *result.m() = self.get_heap_object_with_isolate::<N>(isolate);
        true
    }

    #[inline]
    pub unsafe fn get_heap_object_if_strong_isolate<const N: bool>(
        self,
        isolate: Ptr<Isolate>,
        result: Ptr<TaggedHeapObject>,
    ) -> bool
    where
        Self: GetHeapObjectIfStrong,
    {
        if IS_FULL {
            return <Self as GetHeapObjectIfStrong>::get_heap_object_if_strong(&self, result);
        }
        // Implementation for compressed pointers.
        if self.is_strong::<N>() {
            *result.m() = cast::<HeapObject, Object, _, _>(TaggedObject::with_usize(
                V8HeapCompressionScheme::decompress_tagged(self.ptr as u32),
            ));
            return true;
        }
        false
    }

    //
    // TaggedImpl::get_heap_object_assume_strong() implementation.

    /// DCHECKs that this tagged value is a strong pointer to a HeapObject and
    /// returns the HeapObject.
    #[inline]
    pub unsafe fn get_heap_object_assume_strong(self) -> TaggedHeapObject {
        check!();
        // DCHECK(is_strong());
        cast::<HeapObject, Object, _, _>(TaggedObject::with_usize(self.ptr))
    }

    #[inline]
    pub unsafe fn get_heap_object_assume_strong_with_isolate(self, isolate: Ptr<Isolate>) -> TaggedHeapObject {
        if IS_FULL {
            return self.get_heap_object_assume_strong();
        }
        // Implementation for compressed pointers.
        // DCHECK(is_strong());
        cast::<HeapObject, Object, _, _>(TaggedObject::with_usize(V8HeapCompressionScheme::decompress_tagged(
            self.ptr as u32,
        )))
    }

    #[inline]
    pub unsafe fn get_heap_object_if_weak_isolate<const N: bool>(
        self,
        isolate: Ptr<Isolate>,
        result: Ptr<TaggedHeapObject>,
    ) -> bool
    where
        Self: GetHeapObjectIfWeak + IsWeak + GetHeapObject,
    {
        if IS_FULL {
            return <Self as GetHeapObjectIfWeak>::get_heap_object_if_weak(&self, result);
        }
        // Implementation for compressed pointers.
        if N {
            if <Self as IsWeak>::is_weak(&self) {
                *result.m() = self.get_heap_object_with_isolate::<N>(isolate);
                return true;
            }
            false
        } else {
            false
        }
    }

    #[inline]
    pub unsafe fn get_heap_object_assume_weak_with_isolate<const N: bool>(
        self,
        isolate: Ptr<Isolate>,
    ) -> TaggedHeapObject
    where
        Self: GetHeapObjectAssumeWeak + GetHeapObject,
    {
        if IS_FULL {
            return <Self as GetHeapObjectAssumeWeak>::get_heap_object_assume_weak(&self);
        }
        // Implementation for compressed pointers.
        // DCHECK(IsWeak());
        self.get_heap_object_with_isolate::<N>(isolate)
    }

    #[inline]
    pub unsafe fn get_heap_object_with_isolate<const N: bool>(self, isolate: Ptr<Isolate>) -> TaggedHeapObject
    where
        Self: GetHeapObject,
    {
        if IS_FULL {
            return <Self as GetHeapObject>::get_heap_object(&self);
        }
        // Implementation for compressed pointers.
        // DCHECK(!is_smi());
        if N {
            cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(
                V8HeapCompressionScheme::decompress_tagged((self.ptr as u32 as usize & !WEAK_HEAP_OBJECT_MASK) as u32),
            ))
        } else {
            cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(
                V8HeapCompressionScheme::decompress_tagged(self.ptr as u32),
            ))
        }
    }

    //
    // TaggedImpl::get_heap_object_or_smi() implementation.

    /// DCHECKs that this tagged value is a strong or a weak pointer to a
    /// HeapObject or a Smi and returns the HeapObject or Smi.
    #[inline]
    pub unsafe fn get_heap_object_or_smi(self) -> TaggedObject
    where
        Self: GetHeapObject,
    {
        check!();
        if self.is_smi() {
            return TaggedObject::with_usize(self.ptr);
        }
        TaggedObject::from_tagged_impl(<Self as GetHeapObject>::get_heap_object(&self).base)
    }

    #[inline]
    pub unsafe fn get_heap_object_or_smi_with_isolate(self, isolate: Ptr<Isolate>) -> TaggedObject
    where
        Self: GetHeapObject,
    {
        self.get_heap_object_or_smi()
    }
}

impl<const REF_TYPE: i32, StorageType: Copy> TaggedImpl<REF_TYPE, StorageType> {
    #[inline(always)]
    pub unsafe fn with_ptr(ptr: StorageType) -> Self { Self { ptr } }

    #[inline(always)]
    pub unsafe fn ptr(self) -> StorageType { self.ptr }

    #[inline]
    pub unsafe fn ptr_location_mut(&self) -> Ptr<StorageType> { self.ptr.p() }

    #[inline]
    pub unsafe fn ptr_location(&self) -> Ptr<StorageType> { self.ptr.p() }
}

impl TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, u32> {
    #[inline]
    pub unsafe fn eq(self, other: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        self.ptr == other.ptr() as u32
    }

    #[inline]
    pub unsafe fn is_smi(self) -> bool { has_smi_tag!(self.ptr) }
}

impl<const REF_TYPE: i32> New for TaggedImpl<REF_TYPE, usize> {
    #[inline(always)]
    unsafe fn new() -> Self { TaggedImpl::<REF_TYPE, usize>::new() }
}

impl<StorageType: Copy, const REF_TYPE: i32> casting::New<StorageType> for TaggedImpl<REF_TYPE, StorageType> {
    #[inline(always)]
    unsafe fn new(ptr: StorageType) -> Self { TaggedImpl::<REF_TYPE, StorageType>::with_ptr(ptr) }
}

rt::forward!(TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize> as IsCleared: is_cleared(self) -> bool = Self::is_cleared_strong);
rt::forward!(TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize> as IsCleared: is_cleared(self) -> bool = Self::is_cleared_weak);

pub trait IsCleared: Sized {
    unsafe fn is_cleared(&self) -> bool;
}

rt::forward!(TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize> as IsWeak: is_weak(self) -> bool = Self::is_weak_strong);
rt::forward!(TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize> as IsWeak: is_weak(self) -> bool = Self::is_weak_weak);
rt::forward!(TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize> as IsWeakOrCleared: is_weak_or_cleared(self) -> bool = Self::is_weak_or_cleared_strong);
rt::forward!(TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize> as IsWeakOrCleared: is_weak_or_cleared(self) -> bool = Self::is_weak_or_cleared_weak);

pub unsafe fn print(ptr: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>) {
    short_print(ptr, *stdout.p());
}

pub unsafe fn print_with_os(ptr: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>, os: Ptr<ostream>) {
    short_print_ostream(ptr, os);
}

rt::forward!(TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize> as GetHeapObjectWithResult: get_heap_object(self, result: Ptr<TaggedHeapObject>) -> bool = Self::get_heap_object_with_result_strong);
rt::forward!(TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize> as GetHeapObjectWithResult: get_heap_object(self, result: Ptr<TaggedHeapObject>) -> bool = Self::get_heap_object_with_result_weak);

pub trait GetHeapObjectWithResult: Sized {
    unsafe fn get_heap_object(&self, result: Ptr<TaggedHeapObject>) -> bool;
}

pub trait GetHeapObject: Sized {
    unsafe fn get_heap_object(&self) -> TaggedHeapObject;
}

pub trait IsWeakOrCleared: Sized {
    unsafe fn is_weak_or_cleared(&self) -> bool;
}

rt::forward!(TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize> as GetHeapObjectIfStrong: get_heap_object_if_strong(self, result: Ptr<TaggedHeapObject>) -> bool = Self::get_heap_object_if_strong_strong);
rt::forward!(TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize> as GetHeapObjectIfStrong: get_heap_object_if_strong(self, result: Ptr<TaggedHeapObject>) -> bool = Self::get_heap_object_if_strong_weak);

pub trait GetHeapObjectIfStrong: Sized {
    unsafe fn get_heap_object_if_strong(&self, result: Ptr<TaggedHeapObject>) -> bool;
}

rt::forward!(TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize> as GetHeapObjectIfWeak: get_heap_object_if_weak(self, result: Ptr<TaggedHeapObject>) -> bool = Self::get_heap_object_if_weak_strong);
rt::forward!(TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize> as GetHeapObjectIfWeak: get_heap_object_if_weak(self, result: Ptr<TaggedHeapObject>) -> bool = Self::get_heap_object_if_weak_weak);

pub trait GetHeapObjectIfWeak: Sized {
    unsafe fn get_heap_object_if_weak(&self, result: Ptr<TaggedHeapObject>) -> bool;
}

pub trait IsWeak: Sized {
    unsafe fn is_weak(&self) -> bool;
}

rt::forward!(TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize> as GetHeapObjectAssumeWeak: get_heap_object_assume_weak(self) -> TaggedHeapObject = Self::get_heap_object_assume_weak_strong);
rt::forward!(TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize> as GetHeapObjectAssumeWeak: get_heap_object_assume_weak(self) -> TaggedHeapObject = Self::get_heap_object_assume_weak_weak);

pub trait GetHeapObjectAssumeWeak: Sized {
    unsafe fn get_heap_object_assume_weak(&self) -> TaggedHeapObject;
}

rt::forward!(TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize> as GetHeapObject: get_heap_object(self) -> TaggedHeapObject = Self::get_heap_object_strong);
rt::forward!(TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize> as GetHeapObject: get_heap_object(self) -> TaggedHeapObject = Self::get_heap_object_weak);

// For IsCodeSpaceObject().

/// When V8_EXTERNAL_CODE_SPACE or V8_ENABLE_SANDBOX is enabled, comparing
/// objects in the code- or trusted space with "regular" objects by looking only
/// at compressed values is not correct. Full pointers must be compared instead.
pub unsafe fn check_object_comparison_allowed(a: usize, b: usize) -> bool {
    // LINT.IfChange(check_object_comparison_allowed)
    if !((a as u32 as isize & HEAP_OBJECT_TAG_MASK) == HEAP_OBJECT_TAG as isize)
        || !((b as u32 as isize & HEAP_OBJECT_TAG_MASK) == HEAP_OBJECT_TAG as isize)
    {
        return true;
    }
    // This function may be called while a DisallowSandboxAccess scope is active
    // when comparing pointers to in-sandbox objects (which is allowed even when
    // sandbox access is forbidden). As it ends up reading in-sandbox data, we
    // need to temporarily allow sandbox access here.
    let obj_a = unchecked_cast::<TaggedHeapObject>(TaggedObject::with_usize(a));
    let obj_b = unchecked_cast::<TaggedHeapObject>(TaggedObject::with_usize(b));
    // This check might fail when we try to compare objects in different pointer
    // compression cages (e.g. the one used by code space or trusted space) with
    // each other. The main legitimate case when such "mixed" comparison could
    // happen is comparing two AbstractCode objects. If that's the case one must
    // use AbstractCode's == operator instead of Object's one or safe_equals().
    check_eq!(
        TrustedHeapLayout::in_code_space(obj_a),
        TrustedHeapLayout::in_code_space(obj_b),
        c"TrustedHeapLayout::InCodeSpace(obj_a) == TrustedHeapLayout::InCodeSpace(obj_b)"
    );
    check_eq!(
        TrustedHeapLayout::in_trusted_space(obj_a),
        TrustedHeapLayout::in_trusted_space(obj_b),
        c"TrustedHeapLayout::InTrustedSpace(obj_a) == TrustedHeapLayout::InTrustedSpace(obj_b)"
    );
    true
}

/// Prints this object without details.
pub unsafe fn short_print<const REF_TYPE: i32>(ptr: TaggedImpl<REF_TYPE, usize>, out: Ptr<IOFILE>) {
    rt::object!(os = OFStream::construct(out));
    print_brief(os.cast(), Ptr::to(&mut Brief::new(ptr)));
}

/// Prints this object without details to a message accumulator.
pub unsafe fn short_print_string_stream<const REF_TYPE: i32>(
    ptr: TaggedImpl<REF_TYPE, usize>,
    accumulator: Ptr<StringStream>,
) {
    rt::object!(os = ostringstream::construct());
    print_brief(os.cast(), Ptr::to(&mut Brief::new(ptr)));
    rt::object!(string, t = os.str());
    (*accumulator).add(string_view::from_value(t.c_str()));
}

pub unsafe fn short_print_ostream<const REF_TYPE: i32>(ptr: TaggedImpl<REF_TYPE, usize>, os: Ptr<ostream>) {
    print_brief(os, Ptr::to(&mut Brief::new(ptr)));
}
