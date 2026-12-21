// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/unsafe-json-emitter.cc, src/heap/base/unsafe-json-emitter.h

use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::logging::Shl;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// This class allows to build a JSON object as a C++ string. Use only on trusted
/// input.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsafeJsonEmitter {
    pub out: stringstream,
    pub first: bool,
}

impl UnsafeJsonEmitter {
    #[inline]
    pub unsafe fn destroy(&self) { self.out.destroy(); }

    #[inline]
    pub unsafe fn construct(&self) {
        self.out.construct();
        self.m().first = false;
    }

    #[inline]
    pub unsafe fn p__2<T: Copy>(&self, name: Ptr<i8>, value: T) -> Ptr<Self>
    where
        Self: EmitValue<T>,
    {
        if !self.first {
            print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c",".p());
        }
        self.emit_property_name(name);
        <Self as EmitValue<T>>::emit_value(self, value);
        self.m().first = false;
        self.p()
    }

    #[inline]
    pub unsafe fn p_<T: Copy>(&self, name: Ptr<i8>, value: T) -> Ptr<Self>
    where
        ostream: Shl<T>,
    {
        if !self.first {
            print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c",".p());
        }
        self.emit_property_name(name);
        self.emit_value_value(value);
        self.m().first = false;
        self.p()
    }

    #[inline]
    pub unsafe fn emit_value_value<T: Copy>(&self, value: T)
    where
        ostream: Shl<T>,
    {
        <ostream as Shl<T>>::shl(
            &self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>(),
            value,
        );
    }

    #[inline]
    pub unsafe fn emit_value(&self, b: bool) {
        print_str(
            self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            if b { c"true".p() } else { c"false".p() },
        );
    }

    #[inline]
    pub unsafe fn emit_value_str(&self, value: Ptr<i8>) {
        print_str(
            print_str(
                print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"".p()),
                value,
            ),
            c"\"".p(),
        );
    }
}

impl rt::Destroy for UnsafeJsonEmitter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnsafeJsonEmitter) { UnsafeJsonEmitter::destroy(&*this) }
}

pub trait EmitValue<T>: Sized {
    unsafe fn emit_value(&self, value: T);
}

rt::forward!(UnsafeJsonEmitter as EmitValue<bool>: emit_value(&self, b: bool) = Self::emit_value);
rt::forward!(UnsafeJsonEmitter as EmitValue<Ptr<i8>>: emit_value(&self, value: Ptr<i8>) = Self::emit_value_str);

impl UnsafeJsonEmitter {
    pub unsafe fn object_start(&self) -> Ptr<Self> {
        print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"{".p());
        self.m().first = true;
        self.p()
    }

    pub unsafe fn object_end(&self) -> Ptr<Self> {
        print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"}".p());
        self.p()
    }

    pub unsafe fn to_string(&self, ret: Ptr<string>) { self.out.str(ret); }

    pub unsafe fn emit_property_name(&self, name: Ptr<i8>) {
        print_str(
            print_str(
                print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"".p()),
                name,
            ),
            c"\":".p(),
        );
    }
}
