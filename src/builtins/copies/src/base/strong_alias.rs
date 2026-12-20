// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2024 the V8 project authors. All rights reserved.
//
// From src/base/strong-alias.h

// A type-safe alternative for a typedef or a 'using' directive.
//
// ---
// This is a port of Chromium's base::StrongAlias, keeping the API and naming.
// https://source.chromium.org/chromium/chromium/src/+/main:base/types/strong_alias.h;drc=0e7afdb6498599a66ec246045a9accf26da66a2b
// ---
//
// C++ currently does not support type-safe typedefs, despite multiple proposals
// (ex. http://www.open-std.org/jtc1/sc22/wg21/docs/papers/2013/n3515.pdf). The
// next best thing is to try and emulate them in library code.
//
// The motivation is to disallow several classes of errors:
//
// using Orange = int;
// using Apple = int;
// Apple apple(2);
// Orange orange = apple;  // Orange should not be able to become an Apple.
// Orange x = orange + apple;  // Shouldn't add Oranges and Apples.
// if (orange > apple);  // Shouldn't compare Apples to Oranges.
// void foo(Orange);
// void foo(Apple);  // Redefinition.
// etc.
//
// StrongAlias may instead be used as follows:
//
// using Orange = StrongAlias<class OrangeTag, int>;
// using Apple = StrongAlias<class AppleTag, int>;
// using Banana = StrongAlias<class BananaTag, std::string>;
// Apple apple(2);
// Banana banana("Hello");
// Orange orange = apple;  // Does not compile.
// Orange other_orange = orange;  // Compiles, types match.
// Orange x = orange + apple;  // Does not compile.
// Orange y = Orange(orange.value() + apple.value());  // Compiles.
// Orange z = Orange(banana->size() + *other_orange);  // Compiles.
// if (orange > apple);  // Does not compile.
// if (orange > other_orange);  // Compiles.
// void foo(Orange);
// void foo(Apple);  // Compiles into separate overload.
//
// StrongAlias is a zero-cost abstraction, it's compiled away.
//
// TagType is an empty tag class (also called "phantom type") that only serves
// the type system to differentiate between different instantiations of the
// template.
// UnderlyingType may be almost any value type. Note that some methods of the
// StrongAlias may be unavailable (ie. produce elaborate compilation errors when
// used) if UnderlyingType doesn't support them.
//
// StrongAlias only directly exposes comparison operators (for convenient use in
// ordered containers). It's impossible, without reflection, to expose all
// methods of the UnderlyingType in StrongAlias's interface. It's also
// potentially unwanted (ex. you don't want to be able to add two StrongAliases
// that represent socket handles). A getter and dereference operators are
// provided in case you need to access the UnderlyingType.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongAlias_DestroySourceTag_bool {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongAlias_IsKnownTaggedPointerTag_bool {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongAlias_LoopUnrollingModeTag_bool {
    pub value_: bool,
}

impl StrongAlias_DestroySourceTag_bool {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl StrongAlias_IsKnownTaggedPointerTag_bool {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl StrongAlias_DestroySourceTag_bool {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

impl StrongAlias_IsKnownTaggedPointerTag_bool {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}

#[inline]
pub unsafe fn op_eq(lhs: StrongAlias_LoopUnrollingModeTag_bool, rhs: StrongAlias_LoopUnrollingModeTag_bool) -> bool {
    lhs.value_ == rhs.value_
}
