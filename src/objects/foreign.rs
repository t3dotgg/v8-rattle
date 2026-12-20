// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/foreign-inl.h, src/objects/foreign.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::objects::tagged_field::UnalignedValueMember_usize;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::sandbox::external_pointer::ExternalPointerMember_77_95;
use crate::src::sandbox::isolate::{GetCurrentIsolateForSandbox, IsolateForSandbox};

impl Foreign {
    #[inline]
    pub unsafe fn foreign_address_79(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_79_79(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_78(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_78_78(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_80(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_80_80(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_81_IsolateForSandbox(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_81_81(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_88_IsolateForSandbox(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_88_88(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_95_IsolateForSandbox(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_95_95(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_92_IsolateForSandbox(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_92_92(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_89_IsolateForSandbox(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_89_89(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_90_IsolateForSandbox(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_90_90(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_94_IsolateForSandbox(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_94_94(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_93_IsolateForSandbox(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_93_93(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_91_IsolateForSandbox(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_91_91(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_85(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_85_85(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_84(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_84_84(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_83(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_83_83(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_82_IsolateForSandbox(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_82_82(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_87_IsolateForSandbox(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_77_95::load_87_87(&raw const (*this).foreign_address_, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_81(this: *const Self) -> usize {
        let isolate = GetCurrentIsolateForSandbox();
        Self::foreign_address_81_IsolateForSandbox(this, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_88(this: *const Self) -> usize {
        let isolate = GetCurrentIsolateForSandbox();
        Self::foreign_address_88_IsolateForSandbox(this, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_95(this: *const Self) -> usize {
        let isolate = GetCurrentIsolateForSandbox();
        Self::foreign_address_95_IsolateForSandbox(this, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_92(this: *const Self) -> usize {
        let isolate = GetCurrentIsolateForSandbox();
        Self::foreign_address_92_IsolateForSandbox(this, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_89(this: *const Self) -> usize {
        let isolate = GetCurrentIsolateForSandbox();
        Self::foreign_address_89_IsolateForSandbox(this, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_90(this: *const Self) -> usize {
        let isolate = GetCurrentIsolateForSandbox();
        Self::foreign_address_90_IsolateForSandbox(this, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_94(this: *const Self) -> usize {
        let isolate = GetCurrentIsolateForSandbox();
        Self::foreign_address_94_IsolateForSandbox(this, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_93(this: *const Self) -> usize {
        let isolate = GetCurrentIsolateForSandbox();
        Self::foreign_address_93_IsolateForSandbox(this, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_91(this: *const Self) -> usize {
        let isolate = GetCurrentIsolateForSandbox();
        Self::foreign_address_91_IsolateForSandbox(this, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_82(this: *const Self) -> usize {
        let isolate = GetCurrentIsolateForSandbox();
        Self::foreign_address_82_IsolateForSandbox(this, isolate)
    }

    #[inline]
    pub unsafe fn foreign_address_87(this: *const Self) -> usize {
        let isolate = GetCurrentIsolateForSandbox();
        Self::foreign_address_87_IsolateForSandbox(this, isolate)
    }

    #[inline]
    pub unsafe fn init_foreign_address_79(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_79(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_78(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_78(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_80(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_80(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_81(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_81(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_88(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_88(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_95(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_95(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_92(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_92(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_89(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_89(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_90(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_90(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_94(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_94(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_93(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_93(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_91(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_91(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_85(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_85(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_84(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_84(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_83(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_83(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_82(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_82(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn init_foreign_address_87(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_87(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    #[inline]
    pub unsafe fn GetTag(this: *const Self) -> ExternalPointerTag {
        let handle = ExternalPointerMember_77_95::load_encoded(&raw const (*this).foreign_address_);
        let mut isolate = GetCurrentIsolateForSandbox();
        IsolateForSandbox::GetExternalPointerTableTagFor(
            &raw mut isolate,
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            handle,
        )
    }
}

impl TrustedForeign {
    #[inline]
    pub unsafe fn foreign_address(this: *const Self) -> usize {
        UnalignedValueMember_usize::value(&raw const (*this).foreign_address_)
    }

    #[inline]
    pub unsafe fn set_foreign_address(this: *mut Self, value: usize) {
        UnalignedValueMember_usize::set_value(&raw mut (*this).foreign_address_, value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Foreign {
    pub base: HeapObject,
    pub foreign_address_: ExternalPointerMember_77_95,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedForeign {
    pub base: TrustedObject,
    pub foreign_address_: UnalignedValueMember_usize,
}
