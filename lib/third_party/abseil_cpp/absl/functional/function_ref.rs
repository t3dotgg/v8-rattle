// Copyright 2019 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: function_ref.h
// -----------------------------------------------------------------------------
//
// This header file defines the `absl::FunctionRef` type for holding a
// non-owning reference to an object of any invocable type. This function
// reference is typically most useful as a type-erased argument type for
// accepting function types that neither take ownership nor copy the type; using
// the reference type in this case avoids a copy and an allocation. Best
// practices of other non-owning reference-like objects (such as
// `absl::string_view`) apply here.
//
//  An `absl::FunctionRef` is similar in usage to a `std::function` but has the
//  following differences:
//
//  * It doesn't own the underlying object.
//  * It doesn't have a null or empty state.
//  * It never performs deep copies or allocations.
//  * It's much faster and cheaper to construct.
//  * It's trivially copyable and destructable.
//
// Generally, `absl::FunctionRef` should not be used as a return value, data
// member, or to initialize a `std::function`. Such usages will often lead to
// problematic lifetime issues. Once you convert something to an
// `absl::FunctionRef` you cannot make a deep copy later.
//
// This class is suitable for use wherever a "const std::function<>&"
// would be used without making a copy. ForEach functions and other versions of
// the visitor pattern are a good example of when this class should be used.
//
// This class is trivial to copy and should be passed by value.
//
// From third_party/abseil-cpp/absl/functional/function_ref.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::function_ref::{
    InvokeObject_Lambda_ref_void_3473_plain, InvokeObject_Lambda_ref_void_519c_plain,
    InvokeObject_Lambda_ref_void_854c_plain, VoidPtr,
};
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::AssertHashEqConsistentImpl_Lambda;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::StatusRep_ToString_Lambda;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::status_builder::StatusBuilder_SetCode_Lambda;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImpl_Input;
#[cfg(feature = "v8")]
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::JSFunctionRef;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{
    BranchResult, MaglevReducer_BranchBuilder, MaglevReducer_EagerDeoptFrameScope, MaglevReducer_LazyDeoptFrameScope,
    ReduceResult,
};
#[cfg(feature = "v8")]
use crate::src::utils::boxed_float::Float32;

/// FunctionRef
///
/// An `absl::FunctionRef` is a lightweight wrapper to any invocable object with
/// a compatible signature. Generally, an `absl::FunctionRef` should only be used
/// as an argument type and should be preferred as an argument over a const
/// reference to a `std::function`. `absl::FunctionRef` itself does not allocate,
/// although the wrapped invocable may.
///
/// Example:
///
///   // The following function takes a function callback by const reference
///   bool Visitor(const std::function<void(my_proto&,
///                                         absl::string_view)>& callback);
///
///   // Assuming that the function is not stored or otherwise copied, it can be
///   // replaced by an `absl::FunctionRef`:
///   bool Visitor(absl::FunctionRef<void(my_proto&, absl::string_view)>
///                  callback);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionRef<T> {
    pub ptr_: VoidPtr,
    pub invoker_: Option<T>,
}

pub type absl_FunctionRef_fn_e1379 =
    FunctionRef<unsafe fn(*mut Status, usize, basic_string_view<i8, char_traits_i8>, usize, *mut basic_string<i8>)>;

#[cfg(feature = "v8")]
pub type absl_FunctionRef_fn_b6fa5 = FunctionRef<unsafe fn(usize, *mut ValueNode) -> bool>;

pub type absl_FunctionRef_fn_280ac = FunctionRef<unsafe fn(usize, usize) -> usize>;

#[cfg(feature = "unittests")]
pub type absl_FunctionRef_fn_efbbf = FunctionRef<unsafe fn(usize, u32, u32) -> Float32>;

#[cfg(feature = "v8")]
pub type absl_FunctionRef_fn_c4602 =
    FunctionRef<unsafe fn(usize, *mut MaglevReducer_BranchBuilder<MaglevGraphBuilder>) -> BranchResult>;

#[cfg(feature = "v8")]
pub type absl_FunctionRef_fn_b749b = FunctionRef<
    unsafe fn(
        *mut MaglevReducer_EagerDeoptFrameScope<MaglevGraphBuilder>,
        usize,
        usize,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
    ),
>;

#[cfg(feature = "v8")]
pub type absl_FunctionRef_fn_ef926 = FunctionRef<
    unsafe fn(
        *mut MaglevReducer_LazyDeoptFrameScope<MaglevGraphBuilder>,
        usize,
        usize,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
    ),
>;

#[cfg(feature = "v8")]
pub type absl_FunctionRef_fn_eae47 = FunctionRef<unsafe fn(usize, i32) -> ReduceResult>;

#[cfg(feature = "v8")]
pub type absl_FunctionRef_fn_97513 = FunctionRef<unsafe fn(usize, *mut ValueNode) -> ReduceResult>;

#[cfg(feature = "v8")]
pub type absl_FunctionRef_fn_c8a8f = FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>;

#[cfg(feature = "unittests")]
pub type absl_FunctionRef_fn_f86fb =
    FunctionRef<unsafe fn(usize, usize, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>)>;

#[cfg(feature = "unittests")]
pub type absl_FunctionRef_fn_60d35 =
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>;

pub type absl_FunctionRef_fn_22b1b = FunctionRef<unsafe fn(usize, *const ctrl_t, *mut rt::c_void)>;

pub type absl_FunctionRef_fn_f1771 = FunctionRef<unsafe fn(usize, basic_string_view<i8, char_traits_i8>)>;

pub type absl_FunctionRef_fn_690f6 =
    FunctionRef<unsafe fn(usize, basic_string_view<i8, char_traits_i8>, Span<basic_string<i8>>)>;

pub type absl_FunctionRef_fn_99a9d = FunctionRef<unsafe fn(usize, basic_string_view<i8, char_traits_i8>, *const Cord)>;

#[cfg(feature = "unittests")]
pub type absl_FunctionRef_fn_1218e =
    FunctionRef<unsafe fn(usize, basic_string_view<i8, char_traits_i8>, usize, *mut FuzzTestFuzzerImpl_Input)>;

pub type absl_FunctionRef_fn_4df43 = FunctionRef<unsafe fn(usize, usize, i32)>;

pub type absl_FunctionRef_fn_3f958 = FunctionRef<unsafe fn(usize, u8, u8)>;

pub type absl_FunctionRef_fn_deeb6 = FunctionRef<unsafe fn(usize, *mut rt::c_void, usize)>;

impl absl_FunctionRef_fn_22b1b {
    /// Internal constructor to supersede the copying constructor
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_37b0f(
        p1: in_place_t,
        f: *const AssertHashEqConsistentImpl_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_3473_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    /// Constructs a FunctionRef from any invocable type.
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_d5392(f: *const AssertHashEqConsistentImpl_Lambda) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_37b0f(in_place, f)
    }
}

impl absl_FunctionRef_fn_99a9d {
    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_5a3da(
        p1: in_place_t,
        f: *mut StatusRep_ToString_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_854c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_77b52(
        p1: in_place_t,
        f: *mut StatusBuilder_SetCode_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_519c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_15257(f: *mut StatusRep_ToString_Lambda) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_5a3da(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_44822(f: *mut StatusBuilder_SetCode_Lambda) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_77b52(in_place, f)
    }
}

impl<T: Copy> FunctionRef<unsafe fn(usize) -> T> {
    /// Call the underlying object.
    #[inline]
    pub unsafe fn call(self) -> T { rt::known(self.invoker_)(rt::same_bytes(self.ptr_)) }
}

impl<T: Copy, U: Copy> FunctionRef<unsafe fn(usize, T) -> U> {
    #[inline]
    pub unsafe fn absl_call_T_const_1d4c1(self, args: T) -> U {
        rt::known(self.invoker_)(rt::same_bytes(self.ptr_), args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    FunctionRef<
        unsafe fn(
            *mut T,
            usize,
            usize,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
        ),
    >
{
    #[inline]
    pub unsafe fn call_JSFunctionRef(
        ret: *mut T,
        this: Self,
        args: JSFunctionRef,
        args_2: *mut ValueNode,
        args_3: *mut ValueNode,
        args_4: *mut ValueNode,
        args_5: *mut ValueNode,
        args_6: *mut ValueNode,
        args_7: *mut ValueNode,
    ) {
        rt::known(this.invoker_)(
            ret,
            rt::same_bytes(this.ptr_),
            rt::same_bytes(args),
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }
}

impl<T: Copy, U: Copy> FunctionRef<unsafe fn(usize, T, U)> {
    #[inline]
    pub unsafe fn call_T_T_const(self, args: T, args_2: U) {
        rt::known(self.invoker_)(rt::same_bytes(self.ptr_), args, args_2);
    }
}

impl<T: Copy> FunctionRef<unsafe fn(usize, T)> {
    #[inline]
    pub unsafe fn absl_call_T_const_05d7b(self, args: T) { rt::known(self.invoker_)(rt::same_bytes(self.ptr_), args); }
}
