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
use crate::lib::hash_table::{HashNodeStringBasicStringModule, HashNodeStringBasicStringString, __hash_iterator};
use crate::lib::string::string;
use crate::lib::unordered_map::{UnorderedMapEqualModuleGlobal, UnorderedMapStringBasicStringString, __hash_map_iterator};
use crate::lib::utility::pair;
use crate::src::d8::copies::lib::hash_table::HashTableStringBasicStringModule;
use crate::src::d8::d8::ModuleGlobalHash;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedMapHasherModuleGlobal {
    pub __hash: ModuleGlobalHash,
}

impl UnorderedMapHasherModuleGlobal {
    #[inline]
    pub unsafe fn new(__h: ModuleGlobalHash) -> Self { Self { __hash: __h } }

    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<Global<Module>, string>>) -> usize { self.__hash.call(__x.first.p()) }

    #[inline]
    pub unsafe fn call_module(self, __x: Ptr<Global<Module>>) -> usize { self.__hash.call(__x) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedMapStringBasicStringModule {
    pub __table: HashTableStringBasicStringModule,
}

impl UnorderedMapStringBasicStringModule {
    #[inline]
    pub unsafe fn destroy(&self) { self.__table.destroy(); }

    #[inline]
    pub unsafe fn end(&self) -> __hash_map_iterator<__hash_iterator<Ptr<HashNodeStringBasicStringModule>>> {
        __hash_map_iterator::from___hash_value_type(self.__table.end())
    }

    #[inline]
    pub unsafe fn insert(
        &self,
        __x: Ptr<pair<Global<Module>, string>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeStringBasicStringModule>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeStringBasicStringModule>>>, bool>::from_pair(
            self.__table.__emplace_unique(__x),
        )
    }

    #[inline]
    pub unsafe fn erase(&self, __k: Ptr<Global<Module>>) -> usize { self.__table.__erase_unique(__k) }

    #[inline]
    pub unsafe fn find(
        &self,
        __k: Ptr<Global<Module>>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<HashNodeStringBasicStringModule>>> {
        __hash_map_iterator::from___hash_value_type(self.__table.find(__k))
    }

    pub unsafe fn construct(&self, __n: usize, __hf: ModuleGlobalHash, __eql: equal_to<Global<Module>>) {
        self.m().__table = HashTableStringBasicStringModule::new(
            Ptr::to(&mut UnorderedMapHasherModuleGlobal::new(__hf)),
            Ptr::to(&mut UnorderedMapEqualModuleGlobal::from_value(__eql)),
        );
        self.__table.__rehash_unique(__n);
    }
}

impl UnorderedMapStringBasicStringString {
    #[inline]
    pub unsafe fn emplace_string(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeStringBasicStringString>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeStringBasicStringString>>>, bool>::from_pair(
            self.__table.__emplace_unique_string(__args, __args_2),
        )
    }
}
