//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/type_list.h

use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::string::basic_string;
#[cfg(feature = "v8")]
use crate::include::v8_message::Message;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_promise::Promise;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::{IntPtrT, TNode};
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::union::JSAny;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___type_list_49ea3<_Types0, _Types1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
}

#[cfg(feature = "v8")]
pub type __type_list_shared_ptr_NativeModule_bool = __Cr___type_list_49ea3<shared_ptr<NativeModule>, bool>;

pub type __type_list_usize_string = __Cr___type_list_49ea3<usize, basic_string<i8>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___type_list_8813f<_Types0, _Types1, _Types2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
}

#[cfg(feature = "shell")]
pub type __type_list_Global_Promise_2cd9 = __Cr___type_list_8813f<Global<Promise>, Global<Message>, Global<Value>>;

#[cfg(feature = "builtins")]
pub type __type_list_TNode_JSAny_d5a9 = __Cr___type_list_8813f<TNode<JSAny>, TNode<IntPtrT>, TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type __type_list_TNode_JSAny_TNode_Map = __Cr___type_list_49ea3<TNode<JSAny>, TNode<Map>>;
