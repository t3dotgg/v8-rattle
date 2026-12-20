// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/arguments-inl.h, src/execution/arguments.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{arguments_type, kSystemPointerSize};
use crate::src::copies::base::logging::{CmpLEImpl_u32_u32, CmpLTImpl_u32_u32};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_Object};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{Cast_TaggedIndex_Object_Tagged, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;

impl<const A0: i32> Arguments_ChangeValueScope<A0> {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, args: *mut Arguments<A0>, index: i32, value: Tagged_Object) -> Self {
        let mut this = Self { location_: (*args).address_of_arg_at(index), old_value_: DirectHandle::<Object>::new() };
        this.old_value_ = direct_handle_Object(Tagged_Object::new_usize(*this.location_), isolate);
        *this.location_ = value.base.ptr();
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(*this).location_ = (*this).old_value_.internal_op_deref_const_1a7e3().base.ptr();
    }
}

impl Arguments<0> {
    #[inline(always)]
    pub unsafe fn smi_value_at(self, index: i32) -> i32 {
        let obj = self.op_index(index);
        let value = Smi::ToInt(obj);
        value
    }

    #[inline(always)]
    pub unsafe fn positive_smi_value_at(self, index: i32) -> u32 {
        let value = self.smi_value_at(index);
        value as u32
    }

    #[inline(always)]
    pub unsafe fn tagged_index_value_at(self, index: i32) -> i32 {
        Cast_TaggedIndex_Object_Tagged(self.op_index(index), SourceLocation::CurrentIfDebug()).value() as i32
    }

    #[inline(always)]
    pub unsafe fn number_value_at(self, index: i32) -> f64 { Object::NumberValue_Tagged_Object(self.op_index(index)) }

    #[inline(always)]
    pub unsafe fn atOrUndefined(self, isolate: *mut Isolate, index: i32) -> Handle<Object> {
        if index as isize >= self.length_ {
            return internal_Cast_T_SourceLocation_520_d4b93::<Undefined, Object>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
                SourceLocation::CurrentIfDebug(),
            );
        }
        self.at::<Object>(index)
    }

    #[inline(always)]
    pub unsafe fn slot_from_address_at(self, index: i32, offset: i32) -> FullObjectSlot {
        let location = *(self.address_of_arg_at(index) as *mut *mut usize);
        FullObjectSlot::new_usize_ptr(location.offset(offset as isize))
    }
}

// Arguments provides access to runtime call parameters.
//
// It uses the fact that the instance fields of Arguments
// (length_, arguments_) are "overlayed" with the parameters
// (no. of parameters, and the parameter pointer) passed so
// that inside the C++ function, the parameters passed can
// be accessed conveniently:
//
//   Object Runtime_function(Arguments args) {
//     ... use args[i] here ...
//   }
//
// Note that length_ (whose value is in the integer range) is defined
// as intptr_t to provide endian-neutrality on 64-bit archs.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arguments<const A0: i32> {
    pub length_: isize,
    pub arguments_: *mut usize,
}

/// Scope to temporarily change the value of an argument.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arguments_ChangeValueScope<const A0: i32> {
    pub location_: *mut usize,
    pub old_value_: DirectHandle<Object>,
}

impl<const A0: i32> rt::Destroy for Arguments_ChangeValueScope<A0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Arguments_ChangeValueScope<A0>) { Arguments_ChangeValueScope::<A0>::dtor(this) }
}

impl<const A0: i32> Arguments<A0> {
    #[inline]
    pub unsafe fn new(length: i32, arguments: *mut usize) -> Self {
        Self { length_: length as isize, arguments_: arguments }
    }

    #[inline(always)]
    pub unsafe fn op_index(self, index: i32) -> Tagged_Object {
        Tagged_Object::new_usize(*self.address_of_arg_at(index))
    }

    #[inline(always)]
    pub unsafe fn address_of_arg_at(self, index: i32) -> *mut usize {
        // Corruption of certain heap objects (see e.g. crbug.com/1507223) can lead
        // to OOB arguments access, and therefore OOB stack access. This SBXCHECK
        // defends against that.
        let _cmp = CmpLTImpl_u32_u32(index as u32, self.length_ as u32);
        rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(index) < static_cast<uint32_t>(length_)");
        self.address_of_arg_at_unchecked(index)
    }

    /// Get the total number of arguments including the receiver.
    #[inline(always)]
    pub unsafe fn length(self) -> i32 { self.length_ as i32 }

    #[inline(always)]
    pub unsafe fn address_of_arg_at_unchecked(self, index: i32) -> *mut usize {
        let mut offset = index.wrapping_mul(kSystemPointerSize) as usize;
        if A0 == arguments_type::kJS {
            offset = self.length_.wrapping_sub(index as isize).wrapping_sub(1).wrapping_mul(kSystemPointerSize as isize)
                as usize;
        }
        (self.arguments_ as usize).wrapping_sub(offset) as *mut usize
    }

    #[inline(always)]
    pub unsafe fn at<S: Copy>(self, index: i32) -> Handle<S> {
        let obj = Handle::<Object>::new_usize_ptr(self.address_of_arg_at(index));
        internal_Cast_T_SourceLocation_520_d4b93::<Object, S>(obj, SourceLocation::CurrentIfDebug())
    }
}

impl Arguments<1> {
    /// Allowed for callers that only compute a past-the-end address and do not
    /// dereference it (e.g. BuiltinArguments::address_of_first_argument).
    #[inline(always)]
    pub unsafe fn address_of_arg_at_or_end(self, index: i32) -> *mut usize {
        let _cmp = CmpLEImpl_u32_u32(index as u32, self.length_ as u32);
        rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(index) <= static_cast<uint32_t>(length_)");
        self.address_of_arg_at_unchecked(index)
    }

    #[inline(always)]
    pub unsafe fn ulength(self) -> u32 { self.length_ as u32 }
}
