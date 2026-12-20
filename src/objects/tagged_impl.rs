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
use crate::src::base::logging::{check, check_eq_4};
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

    /// Returns true if this tagged value is a strong pointer to a HeapObject or
    /// Smi.
    #[inline]
    pub unsafe fn is_object_strong(self) -> bool { !self.is_weak_or_cleared_strong() }

    /// Returns true if this tagged value is a strong pointer to a HeapObject.
    #[inline]
    pub unsafe fn is_heap_object_strong(self) -> bool { self.is_strong::<{ Self::CAN_BE_WEAK_STRONG }>() }

    /// Returns true if this tagged value is a cleared weak reference.
    #[inline]
    pub unsafe fn is_cleared_strong(self) -> bool {
        Self::CAN_BE_WEAK_STRONG && self.ptr as u32 == CLEARED_WEAK_HEAP_OBJECT_LOWER32
    }

    /// Returns true if this tagged value is a strong or weak pointer to a
    /// HeapObject.
    #[inline]
    pub unsafe fn is_strong_or_weak_strong(self) -> bool { !self.is_smi() && !self.is_cleared_strong() }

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
        cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(self.ptr))
    }

    //
    // TaggedImpl::get_heap_object(Tagged<HeapObject>* result) implementation.

    /// If this tagged value is a strong or weak pointer to a HeapObject, returns
    /// true and sets *result. Otherwise returns false.
    #[inline]
    pub unsafe fn get_heap_object_with_result_strong(self, result: *mut TaggedHeapObject) -> bool {
        check!();
        if !self.is_strong_or_weak_strong() {
            return false;
        }
        *result = self.get_heap_object_strong();
        true
    }

    #[inline]
    pub unsafe fn get_heap_object_with_isolate_and_result_strong(
        self,
        isolate: *mut Isolate,
        result: *mut TaggedHeapObject,
    ) -> bool {
        if IS_FULL {
            return self.get_heap_object_with_result_strong(result);
        }
        // Implementation for compressed pointers.
        if !self.is_strong_or_weak_strong() {
            return false;
        }
        *result = self.get_heap_object_with_isolate_strong(isolate);
        true
    }

    //
    // TaggedImpl::get_heap_object(Tagged<HeapObject>* result,
    //                           HeapObjectReferenceType* reference_type)
    // implementation.

    #[inline]
    pub unsafe fn get_heap_object_with_result_and_reference_type_strong(
        this: *const Self,
        result: *mut TaggedHeapObject,
        reference_type: *mut HeapObjectReferenceType,
    ) -> bool {
        check!();
        if !(*this).is_strong_or_weak_strong() {
            return false;
        }
        *reference_type = if (*this).is_weak_or_cleared_strong() {
            HeapObjectReferenceType::WEAK
        } else {
            HeapObjectReferenceType::STRONG
        };
        *result = (*this).get_heap_object_strong();
        true
    }

    #[inline]
    pub unsafe fn get_heap_object_with_isolate_and_result_and_reference_type_strong(
        this: *const Self,
        isolate: *mut Isolate,
        result: *mut TaggedHeapObject,
        reference_type: *mut HeapObjectReferenceType,
    ) -> bool {
        if IS_FULL {
            return Self::get_heap_object_with_result_and_reference_type_strong(this, result, reference_type);
        }
        // Implementation for compressed pointers.
        if !(*this).is_strong_or_weak_strong() {
            return false;
        }
        *reference_type = if (*this).is_weak_or_cleared_strong() {
            HeapObjectReferenceType::WEAK
        } else {
            HeapObjectReferenceType::STRONG
        };
        *result = (*this).get_heap_object_with_isolate_strong(isolate);
        true
    }

    //
    // TaggedImpl::get_heap_object_if_weak(Tagged<HeapObject>* result) implementation

    /// If this tagged value is a weak pointer to a HeapObject, returns true and
    /// sets *result. Otherwise returns false.
    #[inline]
    pub unsafe fn get_heap_object_if_weak_strong(self, result: *mut TaggedHeapObject) -> bool {
        check!();
        if Self::CAN_BE_WEAK_STRONG {
            if self.is_weak_strong() {
                *result = self.get_heap_object_strong();
                return true;
            }
            false
        } else {
            false
        }
    }

    #[inline]
    pub unsafe fn get_heap_object_if_weak_isolate_strong(
        self,
        isolate: *mut Isolate,
        result: *mut TaggedHeapObject,
    ) -> bool {
        if IS_FULL {
            return self.get_heap_object_if_weak_strong(result);
        }
        // Implementation for compressed pointers.
        if Self::CAN_BE_WEAK_STRONG {
            if self.is_weak_strong() {
                *result = self.get_heap_object_with_isolate_strong(isolate);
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
        self.get_heap_object_strong()
    }

    #[inline]
    pub unsafe fn get_heap_object_assume_weak_with_isolate_strong(self, isolate: *mut Isolate) -> TaggedHeapObject {
        if IS_FULL {
            return self.get_heap_object_assume_weak_strong();
        }
        // Implementation for compressed pointers.
        self.get_heap_object_with_isolate_strong(isolate)
    }

    //
    // TaggedImpl::get_heap_object() implementation.

    /// DCHECKs that this tagged value is a strong or a weak pointer to a
    /// HeapObject and returns the HeapObject.
    #[inline]
    pub unsafe fn get_heap_object_strong(self) -> TaggedHeapObject {
        check!();
        if Self::CAN_BE_WEAK_STRONG {
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(
                self.ptr & !WEAK_HEAP_OBJECT_MASK,
            ))
        } else {
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(self.ptr))
        }
    }

    #[inline]
    pub unsafe fn get_heap_object_with_isolate_strong(self, isolate: *mut Isolate) -> TaggedHeapObject {
        if IS_FULL {
            return self.get_heap_object_strong();
        }
        // Implementation for compressed pointers.
        if Self::CAN_BE_WEAK_STRONG {
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(
                V8HeapCompressionScheme::decompress_tagged((self.ptr as u32 as usize & !WEAK_HEAP_OBJECT_MASK) as u32),
            ))
        } else {
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(
                V8HeapCompressionScheme::decompress_tagged(self.ptr as u32),
            ))
        }
    }

    //
    // TaggedImpl::get_heap_object_or_smi() implementation.

    /// DCHECKs that this tagged value is a strong or a weak pointer to a
    /// HeapObject or a Smi and returns the HeapObject or Smi.
    #[inline]
    pub unsafe fn get_heap_object_or_smi_strong(self) -> TaggedObject {
        check!();
        if self.is_smi() {
            return TaggedObject::with_o(self.ptr);
        }
        TaggedObject::from_tagged_impl(self.get_heap_object_strong().base)
    }

    #[inline]
    pub unsafe fn get_heap_object_or_smi_with_isolate_strong(self, isolate: *mut Isolate) -> TaggedObject {
        self.get_heap_object_or_smi_strong()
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
    pub unsafe fn is_object_weak(self) -> bool { !self.is_weak_or_cleared_weak() }

    #[inline]
    pub unsafe fn is_heap_object_weak(self) -> bool { self.is_strong::<{ Self::CAN_BE_WEAK_WEAK }>() }

    #[inline]
    pub unsafe fn is_cleared_weak(self) -> bool {
        Self::CAN_BE_WEAK_WEAK && self.ptr as u32 == CLEARED_WEAK_HEAP_OBJECT_LOWER32
    }

    #[inline]
    pub unsafe fn is_strong_or_weak_weak(self) -> bool { !self.is_smi() && !self.is_cleared_weak() }

    #[inline]
    pub unsafe fn is_weak_weak(self) -> bool { self.is_weak_or_cleared_weak() && !self.is_cleared_weak() }

    #[inline]
    pub unsafe fn is_weak_or_cleared_weak(self) -> bool {
        Self::CAN_BE_WEAK_WEAK && (self.ptr as u32 as isize & HEAP_OBJECT_TAG_MASK) == WEAK_HEAP_OBJECT_TAG as isize
    }

    #[inline]
    pub unsafe fn get_heap_object_with_result_weak(self, result: *mut TaggedHeapObject) -> bool {
        check!();
        if !self.is_strong_or_weak_weak() {
            return false;
        }
        *result = self.get_heap_object_weak();
        true
    }

    #[inline]
    pub unsafe fn get_heap_object_with_isolate_and_result_weak(
        self,
        isolate: *mut Isolate,
        result: *mut TaggedHeapObject,
    ) -> bool {
        if IS_FULL {
            return self.get_heap_object_with_result_weak(result);
        }
        // Implementation for compressed pointers.
        if !self.is_strong_or_weak_weak() {
            return false;
        }
        *result = self.get_heap_object_with_isolate_weak(isolate);
        true
    }

    #[inline]
    pub unsafe fn get_heap_object_with_result_and_reference_type_weak(
        this: *const Self,
        result: *mut TaggedHeapObject,
        reference_type: *mut HeapObjectReferenceType,
    ) -> bool {
        check!();
        if !(*this).is_strong_or_weak_weak() {
            return false;
        }
        *reference_type = if (*this).is_weak_or_cleared_weak() {
            HeapObjectReferenceType::WEAK
        } else {
            HeapObjectReferenceType::STRONG
        };
        *result = (*this).get_heap_object_weak();
        true
    }

    #[inline]
    pub unsafe fn get_heap_object_with_isolate_and_result_and_reference_type_weak(
        this: *const Self,
        isolate: *mut Isolate,
        result: *mut TaggedHeapObject,
        reference_type: *mut HeapObjectReferenceType,
    ) -> bool {
        if IS_FULL {
            return Self::get_heap_object_with_result_and_reference_type_weak(this, result, reference_type);
        }
        // Implementation for compressed pointers.
        if !(*this).is_strong_or_weak_weak() {
            return false;
        }
        *reference_type = if (*this).is_weak_or_cleared_weak() {
            HeapObjectReferenceType::WEAK
        } else {
            HeapObjectReferenceType::STRONG
        };
        *result = (*this).get_heap_object_with_isolate_weak(isolate);
        true
    }

    #[inline]
    pub unsafe fn get_heap_object_if_weak_weak(self, result: *mut TaggedHeapObject) -> bool {
        check!();
        if Self::CAN_BE_WEAK_WEAK {
            if self.is_weak_weak() {
                *result = self.get_heap_object_weak();
                return true;
            }
            false
        } else {
            false
        }
    }

    #[inline]
    pub unsafe fn get_heap_object_if_weak_isolate_weak(
        self,
        isolate: *mut Isolate,
        result: *mut TaggedHeapObject,
    ) -> bool {
        if IS_FULL {
            return self.get_heap_object_if_weak_weak(result);
        }
        // Implementation for compressed pointers.
        if Self::CAN_BE_WEAK_WEAK {
            if self.is_weak_weak() {
                *result = self.get_heap_object_with_isolate_weak(isolate);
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
        self.get_heap_object_weak()
    }

    #[inline]
    pub unsafe fn get_heap_object_assume_weak_with_isolate_weak(self, isolate: *mut Isolate) -> TaggedHeapObject {
        if IS_FULL {
            return self.get_heap_object_assume_weak_weak();
        }
        // Implementation for compressed pointers.
        self.get_heap_object_with_isolate_weak(isolate)
    }

    #[inline]
    pub unsafe fn get_heap_object_weak(self) -> TaggedHeapObject {
        check!();
        if Self::CAN_BE_WEAK_WEAK {
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(
                self.ptr & !WEAK_HEAP_OBJECT_MASK,
            ))
        } else {
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(self.ptr))
        }
    }

    #[inline]
    pub unsafe fn get_heap_object_with_isolate_weak(self, isolate: *mut Isolate) -> TaggedHeapObject {
        if IS_FULL {
            return self.get_heap_object_weak();
        }
        // Implementation for compressed pointers.
        if Self::CAN_BE_WEAK_WEAK {
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(
                V8HeapCompressionScheme::decompress_tagged((self.ptr as u32 as usize & !WEAK_HEAP_OBJECT_MASK) as u32),
            ))
        } else {
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(
                V8HeapCompressionScheme::decompress_tagged(self.ptr as u32),
            ))
        }
    }

    #[inline]
    pub unsafe fn get_heap_object_or_smi_weak(self) -> TaggedObject {
        check!();
        if self.is_smi() {
            return TaggedObject::with_o(self.ptr);
        }
        TaggedObject::from_tagged_impl(self.get_heap_object_weak().base)
    }

    #[inline]
    pub unsafe fn get_heap_object_or_smi_with_isolate_weak(self, isolate: *mut Isolate) -> TaggedObject {
        self.get_heap_object_or_smi_weak()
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

    /// Returns true if this tagged value is a Smi.
    #[inline]
    pub unsafe fn is_smi(self) -> bool { has_smi_tag!(self.ptr as u32) }

    /// Returns true if this tagged value is a strong pointer to a HeapObject.
    #[inline]
    pub unsafe fn is_strong<const N: bool>(self) -> bool {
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
    pub unsafe fn is_in_main_cage_base(this: *mut Self) -> bool {
        V8HeapCompressionScheme::get_ptr_compr_cage_base_address((*this).ptr) == V8HeapCompressionScheme::base()
    }

    #[inline]
    pub unsafe fn is_in_trusted_cage_base(this: *mut Self) -> bool {
        TrustedSpaceCompressionScheme::get_ptr_compr_cage_base_address((*this).ptr)
            == TrustedSpaceCompressionScheme::base()
    }

    #[inline]
    pub unsafe fn to_smi_with_value(self, value: *mut TaggedSmi) -> bool {
        if has_smi_tag!(self.ptr as u32) {
            *value = self.to_smi();
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn to_smi(self) -> TaggedSmi { TaggedSmi::with_ptr(self.ptr) }

    //
    // The following set of methods get HeapObject out of the tagged value
    // which may involve decompression in which case the isolate root is required.
    // If the pointer compression is not enabled then the variants with
    // isolate parameter will be exactly the same as the ones witout isolate
    // parameter.

    //
    // TaggedImpl::get_heap_object_if_strong(Tagged<HeapObject>* result) implementation.

    /// If this tagged value is a strong pointer to a HeapObject, returns true and
    /// sets *result. Otherwise returns false.
    #[inline]
    pub unsafe fn get_heap_object_if_strong<const N: bool>(self, result: *mut TaggedHeapObject) -> bool {
        check!();
        if self.is_strong::<N>() {
            *result = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(self.ptr));
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn get_heap_object_if_strong_isolate<const N: bool>(
        self,
        isolate: *mut Isolate,
        result: *mut TaggedHeapObject,
    ) -> bool {
        if IS_FULL {
            return self.get_heap_object_if_strong::<N>(result);
        }
        // Implementation for compressed pointers.
        if self.is_strong::<N>() {
            *result = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(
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
        cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(self.ptr))
    }

    #[inline]
    pub unsafe fn get_heap_object_assume_strong_with_isolate(self, isolate: *mut Isolate) -> TaggedHeapObject {
        if IS_FULL {
            return self.get_heap_object_assume_strong();
        }
        // Implementation for compressed pointers.
        cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(
            V8HeapCompressionScheme::decompress_tagged(self.ptr as u32),
        ))
    }
}

impl<const REF_TYPE: i32, StorageType: Copy> TaggedImpl<REF_TYPE, StorageType> {
    #[inline(always)]
    pub unsafe fn with_ptr(ptr: StorageType) -> Self { Self { ptr } }

    #[inline(always)]
    pub unsafe fn ptr(self) -> StorageType { self.ptr }

    #[inline]
    pub unsafe fn ptr_location_mut(this: *mut Self) -> *mut StorageType { &raw mut (*this).ptr }

    #[inline]
    pub unsafe fn ptr_location(this: *const Self) -> *const StorageType { &raw const (*this).ptr }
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

pub unsafe fn print(ptr: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>) {
    short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(ptr, *stdout.p());
}

pub unsafe fn print_with_os(ptr: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>, os: *mut ostream) {
    short_print_ostream::<{ HeapObjectReferenceType::STRONG as i32 }>(ptr, os);
}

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
    let obj_a = unchecked_cast::<TaggedHeapObject>(TaggedObject::with_o(a));
    let obj_b = unchecked_cast::<TaggedHeapObject>(TaggedObject::with_o(b));
    // This check might fail when we try to compare objects in different pointer
    // compression cages (e.g. the one used by code space or trusted space) with
    // each other. The main legitimate case when such "mixed" comparison could
    // happen is comparing two AbstractCode objects. If that's the case one must
    // use AbstractCode's == operator instead of Object's one or safe_equals().
    check_eq_4!(
        TrustedHeapLayout::in_code_space(obj_a),
        TrustedHeapLayout::in_code_space(obj_b),
        c"TrustedHeapLayout::InCodeSpace(obj_a) == TrustedHeapLayout::InCodeSpace(obj_b)"
    );
    check_eq_4!(
        TrustedHeapLayout::in_trusted_space(obj_a),
        TrustedHeapLayout::in_trusted_space(obj_b),
        c"TrustedHeapLayout::InTrustedSpace(obj_a) == TrustedHeapLayout::InTrustedSpace(obj_b)"
    );
    true
}

/// Prints this object without details.
pub unsafe fn short_print<const REF_TYPE: i32>(ptr: TaggedImpl<REF_TYPE, usize>, out: *mut IOFILE) {
    rt::object!(os = OFStream::construct(out));
    print_brief(os as *mut ostream, &Brief::new::<REF_TYPE>(ptr));
}

/// Prints this object without details to a message accumulator.
pub unsafe fn short_print_string_stream<const REF_TYPE: i32>(
    ptr: TaggedImpl<REF_TYPE, usize>,
    accumulator: *mut StringStream,
) {
    rt::object!(os = ostringstream::construct());
    print_brief(os as *mut ostream, &Brief::new::<REF_TYPE>(ptr));
    {
        rt::temp!(t, string);
        ostringstream::str(t.p(), os);
        StringStream::add(accumulator, string_view::from_s(string::c_str(t.live())));
    }
}

pub unsafe fn short_print_ostream<const REF_TYPE: i32>(ptr: TaggedImpl<REF_TYPE, usize>, os: *mut ostream) {
    print_brief(os, &Brief::new::<REF_TYPE>(ptr));
}
