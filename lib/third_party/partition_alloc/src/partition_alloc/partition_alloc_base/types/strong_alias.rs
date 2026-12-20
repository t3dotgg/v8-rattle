// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/partition_alloc_base/types/strong_alias.h

// A type-safe alternative for a typedef or a 'using' directive.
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
// ordered containers) and a Hasher struct (for unordered_map/set). It's
// impossible, without reflection, to expose all methods of the UnderlyingType
// in StrongAlias's interface. It's also potentially unwanted (ex. you don't
// want to be able to add two StrongAliases that represent socket handles).
// A getter and dereference operators are provided in case you need to access
// the UnderlyingType.
//
// See also
// - //styleguide/c++/blink-c++.md which provides recommendation and examples of
//   using StrongAlias<Tag, bool> instead of a bare bool.
// - IdType<...> which provides helpers for specializing StrongAlias to be
//   used as an id.
// - TokenType<...> which provides helpers for specializing StrongAlias to be
//   used as a wrapper of base::UnguessableToken.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableBrp {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableMemoryTagging {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableTighterAlignedAllocBound {
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EventuallyZeroFreedMemory {
    pub value_: bool,
}

impl EnableBrp {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl EnableMemoryTagging {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl EnableTighterAlignedAllocBound {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl EventuallyZeroFreedMemory {
    #[inline]
    pub unsafe fn new(v: bool) -> Self { Self { value_: v } }
}

impl EnableMemoryTagging {
    #[inline]
    pub unsafe fn to_bool_ref(this: *const Self) -> *const bool { &raw const (*this).value_ }
}
