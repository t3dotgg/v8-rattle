// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2024 the V8 project authors. All rights reserved.
//
// From src/base/strong-alias.h

use crate::lib::functional::__hash_impl;
use crate::lib::ostream::basic_ostream;
use crate::opaque::{HexAddressTag, JSDispatchHandleAliasTag};
use crate::src::base::hashing::HashValue_4;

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
    pub value: UnderlyingType,
    pub _of: std::marker::PhantomData<TagType>,
}

impl<TagType: Copy, UnderlyingType: Copy> StrongAlias<TagType, UnderlyingType> {
    #[inline]
    pub unsafe fn new(v: UnderlyingType) -> Self { Self { value: v, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_move(v: UnderlyingType) -> Self { Self { value: v, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut UnderlyingType { &raw mut (*this).value }

    #[inline]
    pub unsafe fn value_const(this: *const Self) -> *const UnderlyingType { &raw const (*this).value }

    #[inline]
    pub unsafe fn value_2(this: *mut Self) -> *mut UnderlyingType { &raw mut (*this).value }
}

impl StrongAlias<JSDispatchHandleAliasTag, u32> {
    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut u32 { &raw mut (*this).value }
}

impl StrongAlias<HexAddressTag, usize> {
    #[inline]
    pub unsafe fn deref_const(this: *const Self) -> *const usize { &raw const (*this).value }
}

impl<TagType: Copy> StrongAlias<TagType, bool> {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> *const bool { &raw const (*this).value }
}

#[inline]
pub unsafe fn eq<TagType: Copy>(lhs: StrongAlias<TagType, bool>, rhs: StrongAlias<TagType, bool>) -> bool {
    lhs.value == rhs.value
}

#[inline]
pub unsafe fn eq_2<TagType: Copy>(lhs: StrongAlias<TagType, u32>, rhs: StrongAlias<TagType, u32>) -> bool {
    lhs.value == rhs.value
}

pub trait Eq<TagType, UnderlyingType>: Sized {
    unsafe fn eq(lhs: Self, rhs: Self) -> bool;
}

impl<TagType: Copy> Eq<TagType, bool> for StrongAlias<TagType, bool> {
    #[inline(always)]
    unsafe fn eq(lhs: Self, rhs: Self) -> bool { eq::<TagType>(lhs, rhs) }
}

impl<TagType: Copy> Eq<TagType, u32> for StrongAlias<TagType, u32> {
    #[inline(always)]
    unsafe fn eq(lhs: Self, rhs: Self) -> bool { eq_2::<TagType>(lhs, rhs) }
}

/// Stream operator for convenience, streams the UnderlyingType.
pub unsafe fn print_gc_epoch<TagType: Copy>(
    stream: *mut basic_ostream,
    alias: *const StrongAlias<TagType, u32>,
) -> *mut basic_ostream {
    basic_ostream::shl_u32(stream, *StrongAlias::<TagType, u32>::value_const(alias))
}

pub trait PrintGcEpoch<T, TagType, UnderlyingType>: Sized {
    unsafe fn print_gc_epoch(stream: *mut basic_ostream, alias: *const T) -> *mut basic_ostream;
}

impl<TagType: Copy> PrintGcEpoch<StrongAlias<TagType, u32>, TagType, u32> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_gc_epoch(stream: Self, alias: *const StrongAlias<TagType, u32>) -> Self {
        print_gc_epoch::<TagType>(stream, alias)
    }
}

#[inline(always)]
pub unsafe fn hash_value<TagType: Copy>(v: *const StrongAlias<TagType, bool>) -> usize {
    __hash_impl::<bool> { _empty: 0, _of: std::marker::PhantomData }.call(*StrongAlias::<TagType, bool>::value_const(v))
}

impl<TagType: Copy> HashValue_4<TagType, bool> for *const StrongAlias<TagType, bool> {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value::<TagType>(v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashJSDispatchHandle {
    pub _empty: u8,
}

impl HashJSDispatchHandle {
    #[inline]
    pub unsafe fn call(self, id: *const StrongAlias<JSDispatchHandleAliasTag, u32>) -> usize {
        __hash_impl::<u32> { _empty: 0, _of: std::marker::PhantomData }
            .call(*StrongAlias::<JSDispatchHandleAliasTag, u32>::value_const(id))
    }
}
