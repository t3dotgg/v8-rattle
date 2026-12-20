// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-impl-inl.h, src/objects/tagged-impl.cc, src/objects/tagged-impl.h

use crate::imports::stdout;
use crate::include::v8_internal::{kHeapObjectTag, kHeapObjectTagMask, kSmiTag, kSmiTagMask, kWeakHeapObjectTag};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal};
use crate::src::common::globals::{
    HeapObjectReferenceType, heap_object_reference_type, kClearedWeakHeapObjectLower32, kSystemPointerSize,
    kWeakHeapObjectMask,
};
use crate::src::common::ptr_compr::{TrustedSpaceCompressionScheme, V8HeapCompressionScheme};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::objects::casting::{Cast_HeapObject_Object_Tagged, UncheckedCast_HeapObject_Object};
use crate::src::objects::objects::{Brief, op_shl};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi};
use crate::src::strings::string_stream::StringStream;
use crate::src::utils::ostreams::OFStream;

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn IsInMainCageBase(this: *mut Self) -> bool {
        V8HeapCompressionScheme::GetPtrComprCageBaseAddress((*this).ptr_) == V8HeapCompressionScheme::base()
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn IsInMainCageBase(this: *mut Self) -> bool {
        V8HeapCompressionScheme::GetPtrComprCageBaseAddress((*this).ptr_) == V8HeapCompressionScheme::base()
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn IsInTrustedCageBase(this: *mut Self) -> bool {
        TrustedSpaceCompressionScheme::GetPtrComprCageBaseAddress((*this).ptr_) == TrustedSpaceCompressionScheme::base()
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn IsInTrustedCageBase(this: *mut Self) -> bool {
        TrustedSpaceCompressionScheme::GetPtrComprCageBaseAddress((*this).ptr_) == TrustedSpaceCompressionScheme::base()
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn ToSmi_Tagged_Smi_ptr(self, value: *mut Tagged_Smi) -> bool {
        if (self.ptr_ as u32 as isize & kSmiTagMask) == kSmiTag as isize {
            *value = self.ToSmi();
            return true;
        }
        false
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn ToSmi_Tagged_Smi_ptr(self, value: *mut Tagged_Smi) -> bool {
        if (self.ptr_ as u32 as isize & kSmiTagMask) == kSmiTag as isize {
            *value = self.ToSmi();
            return true;
        }
        false
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn ToSmi(self) -> Tagged_Smi { Tagged_Smi::new_usize(self.ptr_) }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn ToSmi(self) -> Tagged_Smi { Tagged_Smi::new_usize(self.ptr_) }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObject_Tagged_HeapObject_ptr_const(self, result: *mut Tagged_HeapObject) -> bool {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        if !self.IsStrongOrWeak() {
            return false;
        }
        *result = self.GetHeapObject();
        true
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObject_Tagged_HeapObject_ptr_const(self, result: *mut Tagged_HeapObject) -> bool {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        if !self.IsStrongOrWeak() {
            return false;
        }
        *result = self.GetHeapObject();
        true
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObject_Isolate_ptr_Tagged_HeapObject_ptr_const(
        self,
        isolate: *mut Isolate,
        result: *mut Tagged_HeapObject,
    ) -> bool {
        if Self::kIsFull {
            return self.GetHeapObject_Tagged_HeapObject_ptr_const(result);
        }
        // Implementation for compressed pointers.
        if !self.IsStrongOrWeak() {
            return false;
        }
        *result = self.GetHeapObject_Isolate_ptr_const(isolate);
        true
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObject_Isolate_ptr_Tagged_HeapObject_ptr_const(
        self,
        isolate: *mut Isolate,
        result: *mut Tagged_HeapObject,
    ) -> bool {
        if Self::kIsFull {
            return self.GetHeapObject_Tagged_HeapObject_ptr_const(result);
        }
        // Implementation for compressed pointers.
        if !self.IsStrongOrWeak() {
            return false;
        }
        *result = self.GetHeapObject_Isolate_ptr_const(isolate);
        true
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObject_Tagged_HeapObject_ptr_HeapObjectReferenceType_p(
        this: *const Self,
        result: *mut Tagged_HeapObject,
        reference_type: *mut HeapObjectReferenceType,
    ) -> bool {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        if !(*this).IsStrongOrWeak() {
            return false;
        }
        *reference_type = if (*this).IsWeakOrCleared() {
            heap_object_reference_type::WEAK
        } else {
            heap_object_reference_type::STRONG
        };
        *result = (*this).GetHeapObject();
        true
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObject_Tagged_HeapObject_ptr_HeapObjectReferenceType_p(
        this: *const Self,
        result: *mut Tagged_HeapObject,
        reference_type: *mut HeapObjectReferenceType,
    ) -> bool {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        if !(*this).IsStrongOrWeak() {
            return false;
        }
        *reference_type = if (*this).IsWeakOrCleared() {
            heap_object_reference_type::WEAK
        } else {
            heap_object_reference_type::STRONG
        };
        *result = (*this).GetHeapObject();
        true
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObject_Isolate_ptr_Tagged_HeapObject_ptr_HeapObjectRef(
        this: *const Self,
        isolate: *mut Isolate,
        result: *mut Tagged_HeapObject,
        reference_type: *mut HeapObjectReferenceType,
    ) -> bool {
        if Self::kIsFull {
            return Self::GetHeapObject_Tagged_HeapObject_ptr_HeapObjectReferenceType_p(this, result, reference_type);
        }
        // Implementation for compressed pointers.
        if !(*this).IsStrongOrWeak() {
            return false;
        }
        *reference_type = if (*this).IsWeakOrCleared() {
            heap_object_reference_type::WEAK
        } else {
            heap_object_reference_type::STRONG
        };
        *result = (*this).GetHeapObject_Isolate_ptr_const(isolate);
        true
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObject_Isolate_ptr_Tagged_HeapObject_ptr_HeapObjectRef(
        this: *const Self,
        isolate: *mut Isolate,
        result: *mut Tagged_HeapObject,
        reference_type: *mut HeapObjectReferenceType,
    ) -> bool {
        if Self::kIsFull {
            return Self::GetHeapObject_Tagged_HeapObject_ptr_HeapObjectReferenceType_p(this, result, reference_type);
        }
        // Implementation for compressed pointers.
        if !(*this).IsStrongOrWeak() {
            return false;
        }
        *reference_type = if (*this).IsWeakOrCleared() {
            heap_object_reference_type::WEAK
        } else {
            heap_object_reference_type::STRONG
        };
        *result = (*this).GetHeapObject_Isolate_ptr_const(isolate);
        true
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObjectIfStrong(self, result: *mut Tagged_HeapObject) -> bool {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        if self.IsStrong() {
            *result =
                Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(self.ptr_), SourceLocation::CurrentIfDebug());
            return true;
        }
        false
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObjectIfStrong(self, result: *mut Tagged_HeapObject) -> bool {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        if self.IsStrong() {
            *result =
                Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(self.ptr_), SourceLocation::CurrentIfDebug());
            return true;
        }
        false
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObjectIfStrong_Isolate_ptr(
        self,
        isolate: *mut Isolate,
        result: *mut Tagged_HeapObject,
    ) -> bool {
        if Self::kIsFull {
            return self.GetHeapObjectIfStrong(result);
        }
        // Implementation for compressed pointers.
        if self.IsStrong() {
            *result = Cast_HeapObject_Object_Tagged(
                Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(self.ptr_ as u32)),
                SourceLocation::CurrentIfDebug(),
            );
            return true;
        }
        false
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObjectIfStrong_Isolate_ptr(
        self,
        isolate: *mut Isolate,
        result: *mut Tagged_HeapObject,
    ) -> bool {
        if Self::kIsFull {
            return self.GetHeapObjectIfStrong(result);
        }
        // Implementation for compressed pointers.
        if self.IsStrong() {
            *result = Cast_HeapObject_Object_Tagged(
                Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(self.ptr_ as u32)),
                SourceLocation::CurrentIfDebug(),
            );
            return true;
        }
        false
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObjectAssumeStrong(self) -> Tagged_HeapObject {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(self.ptr_), SourceLocation::CurrentIfDebug())
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObjectAssumeStrong(self) -> Tagged_HeapObject {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(self.ptr_), SourceLocation::CurrentIfDebug())
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObjectAssumeStrong_Isolate_ptr(self, isolate: *mut Isolate) -> Tagged_HeapObject {
        if Self::kIsFull {
            return self.GetHeapObjectAssumeStrong();
        }
        Cast_HeapObject_Object_Tagged(
            Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(self.ptr_ as u32)),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObjectAssumeStrong_Isolate_ptr(self, isolate: *mut Isolate) -> Tagged_HeapObject {
        if Self::kIsFull {
            return self.GetHeapObjectAssumeStrong();
        }
        Cast_HeapObject_Object_Tagged(
            Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(self.ptr_ as u32)),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObjectIfWeak(self, result: *mut Tagged_HeapObject) -> bool {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        if Self::kCanBeWeak {
            if self.IsWeak() {
                *result = self.GetHeapObject();
                return true;
            }
            false
        } else {
            false
        }
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObjectIfWeak(self, result: *mut Tagged_HeapObject) -> bool {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        if Self::kCanBeWeak {
            if self.IsWeak() {
                *result = self.GetHeapObject();
                return true;
            }
            false
        } else {
            false
        }
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObjectIfWeak_Isolate_ptr(self, isolate: *mut Isolate, result: *mut Tagged_HeapObject) -> bool {
        if Self::kIsFull {
            return self.GetHeapObjectIfWeak(result);
        }
        // Implementation for compressed pointers.
        if Self::kCanBeWeak {
            if self.IsWeak() {
                *result = self.GetHeapObject_Isolate_ptr_const(isolate);
                return true;
            }
            false
        } else {
            false
        }
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObjectIfWeak_Isolate_ptr(self, isolate: *mut Isolate, result: *mut Tagged_HeapObject) -> bool {
        if Self::kIsFull {
            return self.GetHeapObjectIfWeak(result);
        }
        // Implementation for compressed pointers.
        if Self::kCanBeWeak {
            if self.IsWeak() {
                *result = self.GetHeapObject_Isolate_ptr_const(isolate);
                return true;
            }
            false
        } else {
            false
        }
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObjectAssumeWeak(self) -> Tagged_HeapObject {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        self.GetHeapObject()
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObjectAssumeWeak(self) -> Tagged_HeapObject {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        self.GetHeapObject()
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObjectAssumeWeak_Isolate_ptr(self, isolate: *mut Isolate) -> Tagged_HeapObject {
        if Self::kIsFull {
            return self.GetHeapObjectAssumeWeak();
        }
        self.GetHeapObject_Isolate_ptr_const(isolate)
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObjectAssumeWeak_Isolate_ptr(self, isolate: *mut Isolate) -> Tagged_HeapObject {
        if Self::kIsFull {
            return self.GetHeapObjectAssumeWeak();
        }
        self.GetHeapObject_Isolate_ptr_const(isolate)
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObject(self) -> Tagged_HeapObject {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        if Self::kCanBeWeak {
            Cast_HeapObject_Object_Tagged(
                Tagged_Object::new_usize(self.ptr_ & !kWeakHeapObjectMask),
                SourceLocation::CurrentIfDebug(),
            )
        } else {
            Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(self.ptr_), SourceLocation::CurrentIfDebug())
        }
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObject(self) -> Tagged_HeapObject {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        if Self::kCanBeWeak {
            Cast_HeapObject_Object_Tagged(
                Tagged_Object::new_usize(self.ptr_ & !kWeakHeapObjectMask),
                SourceLocation::CurrentIfDebug(),
            )
        } else {
            Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(self.ptr_), SourceLocation::CurrentIfDebug())
        }
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObject_Isolate_ptr_const(self, isolate: *mut Isolate) -> Tagged_HeapObject {
        if Self::kIsFull {
            return self.GetHeapObject();
        }
        if Self::kCanBeWeak {
            Cast_HeapObject_Object_Tagged(
                Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(
                    (self.ptr_ as u32 as usize & !kWeakHeapObjectMask) as u32,
                )),
                SourceLocation::CurrentIfDebug(),
            )
        } else {
            Cast_HeapObject_Object_Tagged(
                Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(self.ptr_ as u32)),
                SourceLocation::CurrentIfDebug(),
            )
        }
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObject_Isolate_ptr_const(self, isolate: *mut Isolate) -> Tagged_HeapObject {
        if Self::kIsFull {
            return self.GetHeapObject();
        }
        if Self::kCanBeWeak {
            Cast_HeapObject_Object_Tagged(
                Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(
                    (self.ptr_ as u32 as usize & !kWeakHeapObjectMask) as u32,
                )),
                SourceLocation::CurrentIfDebug(),
            )
        } else {
            Cast_HeapObject_Object_Tagged(
                Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(self.ptr_ as u32)),
                SourceLocation::CurrentIfDebug(),
            )
        }
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObjectOrSmi(self) -> Tagged_Object {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        if self.IsSmi() {
            return Tagged_Object::new_usize(self.ptr_);
        }
        Tagged_Object::new_TaggedImpl_1_usize(self.GetHeapObject().base)
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObjectOrSmi(self) -> Tagged_Object {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        if self.IsSmi() {
            return Tagged_Object::new_usize(self.ptr_);
        }
        Tagged_Object::new_TaggedImpl_1_usize(self.GetHeapObject().base)
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn GetHeapObjectOrSmi_Isolate_ptr(self, isolate: *mut Isolate) -> Tagged_Object {
        self.GetHeapObjectOrSmi()
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn GetHeapObjectOrSmi_Isolate_ptr(self, isolate: *mut Isolate) -> Tagged_Object {
        self.GetHeapObjectOrSmi()
    }
}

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
    let _cmp = CmpEQImpl_bool_bool(TrustedHeapLayout::InCodeSpace(obj_a), TrustedHeapLayout::InCodeSpace(obj_b));
    rt::check!(_cmp, V8_Fatal, c"TrustedHeapLayout::InCodeSpace(obj_a) == TrustedHeapLayout::InCodeSpace(obj_b)");
    let _cmp = CmpEQImpl_bool_bool(TrustedHeapLayout::InTrustedSpace(obj_a), TrustedHeapLayout::InTrustedSpace(obj_b));
    rt::check!(_cmp, V8_Fatal, c"TrustedHeapLayout::InTrustedSpace(obj_a) == TrustedHeapLayout::InTrustedSpace(obj_b)");
    true
}

pub unsafe fn ShortPrint_1_usize__IO_FILE_ptr(ptr: TaggedImpl_1_usize, out: *mut _IO_FILE) {
    rt::local!(os, OFStream);
    OFStream::ctor(os, out);
    let _os = rt::guard(os);
    op_shl(os as *mut ostream, &Brief::new_1(ptr));
}

pub unsafe fn ShortPrint_0_usize__IO_FILE_ptr(ptr: TaggedImpl_0_usize, out: *mut _IO_FILE) {
    rt::local!(os, OFStream);
    OFStream::ctor(os, out);
    let _os = rt::guard(os);
    op_shl(os as *mut ostream, &Brief::new_0(ptr));
}

pub unsafe fn ShortPrint_1_usize_StringStream_ptr(ptr: TaggedImpl_1_usize, accumulator: *mut StringStream) {
    rt::local!(os, ostringstream);
    ostringstream::ctor(os);
    let _os = rt::guard(os);
    op_shl(os as *mut ostream, &Brief::new_1(ptr));
    {
        rt::temp!(t_1, string);
        ostringstream::str__const(t_1.p(), os);
        StringStream::Add(accumulator, string_view::__Cr_new_i8_ptr_1bb49(string::c_str(t_1.live())));
    }
}

pub unsafe fn ShortPrint_0_usize_StringStream_ptr(ptr: TaggedImpl_0_usize, accumulator: *mut StringStream) {
    rt::local!(os, ostringstream);
    ostringstream::ctor(os);
    let _os = rt::guard(os);
    op_shl(os as *mut ostream, &Brief::new_0(ptr));
    {
        rt::temp!(t_1, string);
        ostringstream::str__const(t_1.p(), os);
        StringStream::Add(accumulator, string_view::__Cr_new_i8_ptr_1bb49(string::c_str(t_1.live())));
    }
}

pub unsafe fn ShortPrint_1_usize(ptr: TaggedImpl_1_usize, os: *mut ostream) { op_shl(os, &Brief::new_1(ptr)); }

pub unsafe fn ShortPrint_0_usize(ptr: TaggedImpl_0_usize, os: *mut ostream) { op_shl(os, &Brief::new_0(ptr)); }

// An TaggedImpl is a base class for Object (which is either a Smi or a strong
// reference to a HeapObject) and Tagged<MaybeObject> (which is either a Smi, a
// strong reference to a HeapObject, a weak reference to a HeapObject, or a
// cleared weak reference. This class provides storage and one canonical
// implementation of various predicates that check Smi and heap object tags'
// values and also take into account whether the tagged value is expected to be
// weak reference to a HeapObject or cleared weak reference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedImpl_1_u32 {
    pub ptr_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedImpl_1_usize {
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedImpl_0_u32 {
    pub ptr_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedImpl_0_usize {
    pub ptr_: usize,
}

impl TaggedImpl_1_usize {
    // True for those TaggedImpl instantiations that represent uncompressed
    // tagged values and false for TaggedImpl instantiations that represent
    // compressed tagged values.
    pub const kIsFull: bool = size_of::<usize>() == kSystemPointerSize as usize;
}

impl TaggedImpl_0_usize {
    pub const kIsFull: bool = size_of::<usize>() == kSystemPointerSize as usize;
}

impl TaggedImpl_1_usize {
    pub const kCanBeWeak: bool = 1 == heap_object_reference_type::WEAK;
}

impl TaggedImpl_0_usize {
    pub const kCanBeWeak: bool = 0 == heap_object_reference_type::WEAK;
}

impl TaggedImpl_1_u32 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { ptr_: 0 } }
}

impl TaggedImpl_1_usize {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { ptr_: 0 } }
}

impl TaggedImpl_0_u32 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { ptr_: 0 } }
}

impl TaggedImpl_0_usize {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { ptr_: 0 } }
}

impl TaggedImpl_1_u32 {
    #[inline(always)]
    pub unsafe fn new_u32(ptr: u32) -> Self { Self { ptr_: ptr } }
}

impl TaggedImpl_1_usize {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl TaggedImpl_0_u32 {
    #[inline(always)]
    pub unsafe fn new_u32(ptr: u32) -> Self { Self { ptr_: ptr } }
}

impl TaggedImpl_0_usize {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl TaggedImpl_1_u32 {
    // Don't use this operator for comparing with stale or invalid pointers
    // because CheckObjectComparisonAllowed() might crash when trying to access
    // the object's page header. Use SafeEquals() instead.
    #[inline]
    pub unsafe fn op_eq_1_usize(self, other: TaggedImpl_1_usize) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        self.ptr_ == other.ptr() as u32
    }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn op_eq_1_usize(self, other: Self) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        self.ptr_ as u32 == other.ptr() as u32
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn op_eq_1_usize(self, other: TaggedImpl_1_usize) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        self.ptr_ as u32 == other.ptr() as u32
    }

    #[inline]
    pub unsafe fn op_eq_0_usize(self, other: Self) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        self.ptr_ as u32 == other.ptr() as u32
    }
}

impl TaggedImpl_1_usize {
    // Don't use this operator for comparing with stale or invalid pointers
    // because CheckObjectComparisonAllowed() might crash when trying to access
    // the object's page header. Use SafeEquals() instead.
    #[inline]
    pub unsafe fn op_ne_1_usize(self, other: Self) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        self.ptr_ as u32 != other.ptr() as u32
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn op_ne_1_usize(self, other: TaggedImpl_1_usize) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        self.ptr_ as u32 != other.ptr() as u32
    }

    #[inline]
    pub unsafe fn op_ne_0_usize(self, other: Self) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        self.ptr_ as u32 != other.ptr() as u32
    }
}

impl TaggedImpl_1_usize {
    // A variant of operator== which allows comparing objects in different
    // pointer compression cages. In particular, this should be used when
    // comparing objects in trusted- or code space with objects in the main
    // pointer compression cage.
    #[inline]
    pub unsafe fn SafeEquals_1(self, other: Self) -> bool { self.ptr_ == other.ptr() }

    // For using in std::set and std::map.
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        (self.ptr_ as u32) < other.ptr() as u32
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool {
        // When comparing two full pointer values ensure that it's allowed.
        (self.ptr_ as u32) < other.ptr() as u32
    }
}

impl TaggedImpl_1_u32 {
    #[inline(always)]
    pub unsafe fn ptr(self) -> u32 { self.ptr_ }
}

impl TaggedImpl_1_usize {
    #[inline(always)]
    pub unsafe fn ptr(self) -> usize { self.ptr_ }
}

impl TaggedImpl_0_u32 {
    #[inline(always)]
    pub unsafe fn ptr(self) -> u32 { self.ptr_ }
}

impl TaggedImpl_0_usize {
    #[inline(always)]
    pub unsafe fn ptr(self) -> usize { self.ptr_ }
}

impl TaggedImpl_1_usize {
    // Returns true if this tagged value is a strong pointer to a HeapObject or
    // Smi.
    #[inline]
    pub unsafe fn IsObject(self) -> bool { !self.IsWeakOrCleared() }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn IsObject(self) -> bool { !self.IsWeakOrCleared() }
}

impl TaggedImpl_1_u32 {
    // Returns true if this tagged value is a Smi.
    #[inline]
    pub unsafe fn IsSmi(self) -> bool { (self.ptr_ as isize & kSmiTagMask) == kSmiTag as isize }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn IsSmi(self) -> bool { (self.ptr_ as u32 as isize & kSmiTagMask) == kSmiTag as isize }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn IsSmi(self) -> bool { (self.ptr_ as u32 as isize & kSmiTagMask) == kSmiTag as isize }
}

impl TaggedImpl_1_usize {
    // Returns true if this tagged value is a strong pointer to a HeapObject.
    #[inline]
    pub unsafe fn IsHeapObject(self) -> bool { self.IsStrong() }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn IsHeapObject(self) -> bool { self.IsStrong() }
}

impl TaggedImpl_1_usize {
    // Returns true if this tagged value is a cleared weak reference.
    #[inline]
    pub unsafe fn IsCleared(self) -> bool { Self::kCanBeWeak && self.ptr_ as u32 == kClearedWeakHeapObjectLower32 }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn IsCleared(self) -> bool { Self::kCanBeWeak && self.ptr_ as u32 == kClearedWeakHeapObjectLower32 }
}

impl TaggedImpl_1_usize {
    // Returns true if this tagged value is a strong or weak pointer to a
    // HeapObject.
    #[inline]
    pub unsafe fn IsStrongOrWeak(self) -> bool { !self.IsSmi() && !self.IsCleared() }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn IsStrongOrWeak(self) -> bool { !self.IsSmi() && !self.IsCleared() }
}

impl TaggedImpl_1_usize {
    // Returns true if this tagged value is a strong pointer to a HeapObject.
    #[inline]
    pub unsafe fn IsStrong(self) -> bool {
        if Self::kCanBeWeak {
            (self.ptr_ as u32 as isize & kHeapObjectTagMask) == kHeapObjectTag as isize
        } else {
            !self.IsSmi()
        }
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn IsStrong(self) -> bool {
        if Self::kCanBeWeak {
            (self.ptr_ as u32 as isize & kHeapObjectTagMask) == kHeapObjectTag as isize
        } else {
            !self.IsSmi()
        }
    }
}

impl TaggedImpl_1_usize {
    // Returns true if this tagged value is a strong pointer to a HeapObject, or a
    // Smi.
    #[inline]
    pub unsafe fn IsStrongOrSmi(self) -> bool {
        !Self::kCanBeWeak || (self.ptr_ as u32 as isize & kHeapObjectTagMask) != kWeakHeapObjectTag as isize
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn IsStrongOrSmi(self) -> bool {
        !Self::kCanBeWeak || (self.ptr_ as u32 as isize & kHeapObjectTagMask) != kWeakHeapObjectTag as isize
    }
}

impl TaggedImpl_1_usize {
    // Returns true if this tagged value is a weak pointer to a HeapObject.
    #[inline]
    pub unsafe fn IsWeak(self) -> bool { self.IsWeakOrCleared() && !self.IsCleared() }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn IsWeak(self) -> bool { self.IsWeakOrCleared() && !self.IsCleared() }
}

impl TaggedImpl_1_usize {
    // Returns true if this tagged value is a weak pointer to a HeapObject or
    // cleared weak reference.
    #[inline]
    pub unsafe fn IsWeakOrCleared(self) -> bool {
        Self::kCanBeWeak && (self.ptr_ as u32 as isize & kHeapObjectTagMask) == kWeakHeapObjectTag as isize
    }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn IsWeakOrCleared(self) -> bool {
        Self::kCanBeWeak && (self.ptr_ as u32 as isize & kHeapObjectTagMask) == kWeakHeapObjectTag as isize
    }
}

impl TaggedImpl_1_usize {
    // Cast operation is available only for full non-weak tagged values.
    #[inline]
    pub unsafe fn cast_HeapObject(self) -> Tagged_HeapObject {
        rt::check!(Self::kIsFull, V8_Fatal, c"kIsFull");
        Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(self.ptr_), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ptr_location(this: *mut Self) -> *mut usize { &raw mut (*this).ptr_ }
}

impl TaggedImpl_0_u32 {
    #[inline]
    pub unsafe fn ptr_location(this: *mut Self) -> *mut u32 { &raw mut (*this).ptr_ }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn ptr_location(this: *mut Self) -> *mut usize { &raw mut (*this).ptr_ }
}

impl TaggedImpl_1_usize {
    #[inline]
    pub unsafe fn ptr_location_const(this: *const Self) -> *const usize { &raw const (*this).ptr_ }
}

impl TaggedImpl_0_u32 {
    #[inline]
    pub unsafe fn ptr_location_const(this: *const Self) -> *const u32 { &raw const (*this).ptr_ }
}

impl TaggedImpl_0_usize {
    #[inline]
    pub unsafe fn ptr_location_const(this: *const Self) -> *const usize { &raw const (*this).ptr_ }
}

pub unsafe fn Print_1_usize(ptr: TaggedImpl_1_usize) { ShortPrint_1_usize__IO_FILE_ptr(ptr, *stdout.p()); }

pub unsafe fn Print_1_usize_ostream_ref(ptr: TaggedImpl_1_usize, os: *mut ostream) { ShortPrint_1_usize(ptr, os); }
