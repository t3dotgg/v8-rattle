// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2024 the V8 project authors. All rights reserved.
//
// From src/base/strong-alias.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__functional::hash::__Cr___hash_impl_caa6d;
use crate::opaque::{HexAddressTag, JSDispatchHandleAliasTag};

// Slightly adapted for inclusion in V8.
// Copyright 2024 the V8 project authors. All rights reserved.

/// A type-safe alternative for a typedef or a 'using' directive.
///
/// ---
/// This is a port of Chromium's base::StrongAlias, keeping the API and naming.
/// https://source.chromium.org/chromium/chromium/src/+/main:base/types/strong_alias.h;drc=0e7afdb6498599a66ec246045a9accf26da66a2b
/// ---
///
/// C++ currently does not support type-safe typedefs, despite multiple proposals
/// (ex. http://www.open-std.org/jtc1/sc22/wg21/docs/papers/2013/n3515.pdf). The
/// next best thing is to try and emulate them in library code.
///
/// The motivation is to disallow several classes of errors:
///
/// using Orange = int;
/// using Apple = int;
/// Apple apple(2);
/// Orange orange = apple;  // Orange should not be able to become an Apple.
/// Orange x = orange + apple;  // Shouldn't add Oranges and Apples.
/// if (orange > apple);  // Shouldn't compare Apples to Oranges.
/// void foo(Orange);
/// void foo(Apple);  // Redefinition.
/// etc.
///
/// StrongAlias may instead be used as follows:
///
/// using Orange = StrongAlias<class OrangeTag, int>;
/// using Apple = StrongAlias<class AppleTag, int>;
/// using Banana = StrongAlias<class BananaTag, std::string>;
/// Apple apple(2);
/// Banana banana("Hello");
/// Orange orange = apple;  // Does not compile.
/// Orange other_orange = orange;  // Compiles, types match.
/// Orange x = orange + apple;  // Does not compile.
/// Orange y = Orange(orange.value() + apple.value());  // Compiles.
/// Orange z = Orange(banana->size() + *other_orange);  // Compiles.
/// if (orange > apple);  // Does not compile.
/// if (orange > other_orange);  // Compiles.
/// void foo(Orange);
/// void foo(Apple);  // Compiles into separate overload.
///
/// StrongAlias is a zero-cost abstraction, it's compiled away.
///
/// TagType is an empty tag class (also called "phantom type") that only serves
/// the type system to differentiate between different instantiations of the
/// template.
/// UnderlyingType may be almost any value type. Note that some methods of the
/// StrongAlias may be unavailable (ie. produce elaborate compilation errors when
/// used) if UnderlyingType doesn't support them.
///
/// StrongAlias only directly exposes comparison operators (for convenient use in
/// ordered containers). It's impossible, without reflection, to expose all
/// methods of the UnderlyingType in StrongAlias's interface. It's also
/// potentially unwanted (ex. you don't want to be able to add two StrongAliases
/// that represent socket handles). A getter and dereference operators are
/// provided in case you need to access the UnderlyingType.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongAlias<TagType, UnderlyingType> {
    pub value_: UnderlyingType,
    pub _of: std::marker::PhantomData<TagType>,
}

impl<TagType: Copy, UnderlyingType: Copy> StrongAlias<TagType, UnderlyingType> {
    #[inline]
    pub unsafe fn base_new_T_feac3(v: UnderlyingType) -> Self { Self { value_: v, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn base_new_T_68e01(v: UnderlyingType) -> Self { Self { value_: v, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn base_value_bcff7(this: *mut Self) -> *mut UnderlyingType { &raw mut (*this).value_ }

    #[inline]
    pub unsafe fn value_const(this: *const Self) -> *const UnderlyingType { &raw const (*this).value_ }

    #[inline]
    pub unsafe fn base_value_c69e5(this: *mut Self) -> *mut UnderlyingType { &raw mut (*this).value_ }
}

impl StrongAlias<JSDispatchHandleAliasTag, u32> {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut u32 { &raw mut (*this).value_ }
}

impl StrongAlias<HexAddressTag, usize> {
    #[inline]
    pub unsafe fn op_deref_const(this: *const Self) -> *const usize { &raw const (*this).value_ }
}

impl<TagType: Copy> StrongAlias<TagType, bool> {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

#[inline]
pub unsafe fn base_op_eq_T_T_b5b25<TagType: Copy>(
    lhs: StrongAlias<TagType, bool>,
    rhs: StrongAlias<TagType, bool>,
) -> bool {
    lhs.value_ == rhs.value_
}

#[inline]
pub unsafe fn base_op_eq_T_T_53011<TagType: Copy>(
    lhs: StrongAlias<TagType, u32>,
    rhs: StrongAlias<TagType, u32>,
) -> bool {
    lhs.value_ == rhs.value_
}

/// Stream operator for convenience, streams the UnderlyingType.
pub unsafe fn op_shl<TagType: Copy>(stream: *mut ostream, alias: *const StrongAlias<TagType, u32>) -> *mut ostream {
    ostream::op_shl_u32(stream, *StrongAlias::<TagType, u32>::value_const(alias))
}

#[inline(always)]
pub unsafe fn hash_value<TagType: Copy>(v: *const StrongAlias<TagType, bool>) -> usize {
    __Cr___hash_impl_caa6d::<bool> { _empty: 0, _of: std::marker::PhantomData }
        .call_bool(*StrongAlias::<TagType, bool>::value_const(v))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_JSDispatchHandle {
    pub _empty: u8,
}

impl hash_JSDispatchHandle {
    #[inline]
    pub unsafe fn call(self, id: *const StrongAlias<JSDispatchHandleAliasTag, u32>) -> usize {
        __Cr___hash_impl_caa6d::<u32> { _empty: 0, _of: std::marker::PhantomData }
            .call_u32(*StrongAlias::<JSDispatchHandleAliasTag, u32>::value_const(id))
    }
}
