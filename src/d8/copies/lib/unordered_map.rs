// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_map

use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{HashNodeStringBasicStringModule, __hash_iterator};
use crate::lib::string::string;
use crate::lib::unordered_map::{UnorderedMapEqualModuleGlobal, __hash_map_iterator};
use crate::lib::utility::pair;
use crate::src::d8::copies::lib::hash_table::HashTableStringBasicStringModule;
use crate::src::d8::d8::ModuleGlobalHash;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedMapHasherModuleGlobal {
    pub __hash: ModuleGlobalHash,
}

impl UnorderedMapHasherModuleGlobal {
    #[inline]
    pub unsafe fn new(__h: ModuleGlobalHash) -> Self { Self { __hash: __h } }

    #[inline]
    pub unsafe fn call(self, __x: *const pair<Global<Module>, string>) -> usize {
        self.__hash.call(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_module(self, __x: *const Global<Module>) -> usize { self.__hash.call(__x) }
}

impl UnorderedMapEqualModuleGlobal {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<Global<Module>, string>,
        __y: *const pair<Global<Module>, string>,
    ) -> bool {
        equal_to::<Global<Module>> { _empty: 0, _of: std::marker::PhantomData }
            .call(&raw const (*__x).first, &raw const (*__y).first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: *const pair<Global<Module>, string>, __y: *const Global<Module>) -> bool {
        equal_to::<Global<Module>> { _empty: 0, _of: std::marker::PhantomData }.call(&raw const (*__x).first, __y)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedMapStringBasicStringModule {
    pub __table: HashTableStringBasicStringModule,
}

impl UnorderedMapStringBasicStringModule {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashTableStringBasicStringModule::destroy(&raw mut (*this).__table); }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator<__hash_iterator<*mut HashNodeStringBasicStringModule>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeStringBasicStringModule>>::from___hash_value_type(
            HashTableStringBasicStringModule::end(&raw mut (*this).__table),
        )
    }

    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        __x: *mut pair<Global<Module>, string>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeStringBasicStringModule>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeStringBasicStringModule>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeStringBasicStringModule>,
        >(HashTableStringBasicStringModule::__emplace_unique(&raw mut (*this).__table, __x))
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const Global<Module>) -> usize {
        HashTableStringBasicStringModule::__erase_unique(&raw mut (*this).__table, __k)
    }

    #[inline]
    pub unsafe fn find(
        this: *mut Self,
        __k: *const Global<Module>,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeStringBasicStringModule>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeStringBasicStringModule>>::from___hash_value_type(
            HashTableStringBasicStringModule::find(&raw mut (*this).__table, __k),
        )
    }

    pub unsafe fn construct(this: *mut Self, __n: usize, __hf: ModuleGlobalHash, __eql: equal_to<Global<Module>>) {
        (*this).__table = HashTableStringBasicStringModule::new(
            &UnorderedMapHasherModuleGlobal::new(__hf),
            &UnorderedMapEqualModuleGlobal::from_p(__eql),
        );
        HashTableStringBasicStringModule::__rehash_unique(&raw mut (*this).__table, __n);
    }
}
