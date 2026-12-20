// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/arguments-inl.h, src/execution/arguments.h

use crate::src::base::logging::v8_fatal;
use crate::src::common::globals::{ArgumentsType, SYSTEM_POINTER_SIZE};
use crate::src::copies::base::logging::cmp_lt_impl_lhs_u32_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedObject, TaggedTaggedIndex};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::sandbox::check::sbxcheck_le;

// Arguments provides access to runtime call parameters.
//
// It uses the fact that the instance fields of Arguments
// (length, arguments) are "overlayed" with the parameters
// (no. of parameters, and the parameter pointer) passed so
// that inside the C++ function, the parameters passed can
// be accessed conveniently:
//
//   Object Runtime_function(Arguments args) {
//     ... use args[i] here ...
//   }
//
// Note that length (whose value is in the integer range) is defined
// as intptr_t to provide endian-neutrality on 64-bit archs.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arguments<const A0: i32> {
    pub length: isize,
    pub arguments: *mut usize,
}

pub type JavaScriptArguments = Arguments<{ ArgumentsType::JS as i32 }>;

pub type RuntimeArguments = Arguments<{ ArgumentsType::Runtime as i32 }>;

/// Scope to temporarily change the value of an argument.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeValueScope<const A0: i32> {
    pub location: *mut usize,
    pub old_value: DirectHandle<Object>,
}

impl<const A0: i32> ChangeValueScope<A0> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *(*this).location = (*this).old_value.deref_object().base.ptr(); }

    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, args: *mut Arguments<A0>, index: i32, value: TaggedObject) -> Self {
        let mut this = Self { location: (*args).address_of_arg_at(index), old_value: DirectHandle::new() };
        this.old_value =
            direct_handle_tagged::<Object, TaggedObject>(TaggedObject::with_usize(*this.location), isolate);
        *this.location = value.base.ptr();
        this
    }
}

impl<const A0: i32> rt::Destroy for ChangeValueScope<A0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ChangeValueScope<A0>) { ChangeValueScope::destroy(this) }
}

impl<const A0: i32> Arguments<A0> {
    #[inline]
    // DCHECK_GE(length, 0);
    pub unsafe fn new(length: i32, arguments: *mut usize) -> Self { Self { length: length as isize, arguments } }

    #[inline(always)]
    pub unsafe fn index(self, index: i32) -> TaggedObject { TaggedObject::with_usize(*self.address_of_arg_at(index)) }

    #[inline(always)]
    pub unsafe fn address_of_arg_at(self, index: i32) -> *mut usize {
        // Corruption of certain heap objects (see e.g. crbug.com/1507223) can lead
        // to OOB arguments access, and therefore OOB stack access. This SBXCHECK
        // defends against that.
        let _cmp = cmp_lt_impl_lhs_u32_u32(index as u32, self.length as u32);
        rt::check!(_cmp, v8_fatal, c"static_cast<uint32_t>(index) < static_cast<uint32_t>(length_)");
        self.address_of_arg_at_unchecked(index)
    }

    /// Get the total number of arguments including the receiver.
    #[inline(always)]
    pub unsafe fn length(self) -> i32 { self.length as i32 }

    #[inline(always)]
    pub unsafe fn address_of_arg_at_unchecked(self, index: i32) -> *mut usize {
        let mut offset = index.wrapping_mul(SYSTEM_POINTER_SIZE) as usize;
        if A0 == ArgumentsType::JS as i32 {
            offset = self.length.wrapping_sub(index as isize).wrapping_sub(1).wrapping_mul(SYSTEM_POINTER_SIZE as isize)
                as usize;
        }
        (self.arguments as usize).wrapping_sub(offset) as *mut usize
    }

    #[inline(always)]
    pub unsafe fn at<S: Copy>(self, index: i32) -> Handle<S> {
        let obj = Handle::<Object>::with_location(self.address_of_arg_at(index));
        cast::<S, Object, _, _>(obj)
    }
}

impl JavaScriptArguments {
    /// Allowed for callers that only compute a past-the-end address and do not
    /// dereference it (e.g. BuiltinArguments::address_of_first_argument).
    #[inline(always)]
    pub unsafe fn address_of_arg_at_or_end(self, index: i32) -> *mut usize {
        sbxcheck_le!(
            index as u32,
            self.length as u32,
            c"static_cast<uint32_t>(index) <= static_cast<uint32_t>(length_)"
        );
        self.address_of_arg_at_unchecked(index)
    }

    #[inline(always)]
    pub unsafe fn ulength(self) -> u32 { self.length as u32 }
}

impl RuntimeArguments {
    #[inline(always)]
    pub unsafe fn slot_from_address_at(self, index: i32, offset: i32) -> FullObjectSlot {
        let location = *(self.address_of_arg_at(index) as *mut *mut usize);
        FullObjectSlot::with_ptr_ptr(location.offset(offset as isize))
    }

    #[inline(always)]
    pub unsafe fn smi_value_at(self, index: i32) -> i32 {
        let obj = self.index(index);
        let value = Smi::to_int(obj);
        // DCHECK_IMPLIES(IsTaggedIndex(obj), value == tagged_index_value_at(index));
        value
    }

    #[inline(always)]
    pub unsafe fn positive_smi_value_at(self, index: i32) -> u32 {
        let value = self.smi_value_at(index);
        // DCHECK_LE(0, value);
        value as u32
    }

    #[inline(always)]
    pub unsafe fn tagged_index_value_at(self, index: i32) -> i32 {
        cast::<TaggedIndex, Object, _, TaggedTaggedIndex>(self.index(index)).value() as i32
    }

    #[inline(always)]
    pub unsafe fn number_value_at(self, index: i32) -> f64 { Object::number_value_object(self.index(index)) }

    #[inline(always)]
    pub unsafe fn at_or_undefined(self, isolate: *mut Isolate, index: i32) -> Handle<Object> {
        if index as isize >= self.length {
            return cast::<Object, Undefined, _, _>(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ));
        }
        self.at::<Object>(index)
    }
}
