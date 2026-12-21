// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__hash_table

use std::marker::PhantomData;
use crate::imports::{__libcpp_verbose_abort, __next_prime};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::memory;
use crate::lib::hash_table::{
    HashNodeStringBasicStringModule, HashNodeStringBasicStringString, HashTableEmplaceUniqueClosureModuleGlobal,
    HashTableEmplaceUniqueClosureString, HashTableStringBasicStringString, HashTableWorker, __bucket_list_deallocator,
    __constrain_hash_2, __hash_const_iterator, __hash_iterator, __hash_node_base, __hash_node_destructor,
    __is_hash_power2_2, __next_hash_pow2_2, eq, ne_hash_const_iterator,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    HashSharedPtr, UniquePtrArrayModuleGlobal, __construct_at_hash_node_2, __construct_at_with_3_args,
    __destroy_at_hash_node, allocator, allocator_traits, shared_ptr, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::unordered_map::UnorderedMapEqualModuleGlobal;
use crate::lib::utility::{
    __try_key_extraction_emplace_unique_closure_pair, __try_key_extraction_string, pair, swap_mut, swap_mut_2,
    swap_mut_equal_to,
};
use crate::src::d8::copies::lib::memory::__construct_at_i32;
use crate::src::d8::copies::lib::unordered_map::UnorderedMapHasherModuleGlobal;
use crate::src::d8::d8::Worker;
use rt::{Place as _, Ptr, Text as _};

impl HashNodeStringBasicStringString {
    #[inline]
    pub unsafe fn construct_string(
        &self,
        __hash: usize,
        __na: allocator<Self>,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::construct_string_ptr_pair_string(__na, self.__get_value(), __args, __args_2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableStringBasicStringModule {
    /// --- Member data begin ---
    pub __bucket_list: UniquePtrArrayModuleGlobal,
    pub __first_node: __hash_node_base<Ptr<HashNodeStringBasicStringModule>>,
    pub __size: usize,
    pub __hasher: UnorderedMapHasherModuleGlobal,
    pub __max_load_factor: f32,
}

impl HashTableStringBasicStringModule {
    // --- Member data end ---

    #[inline]
    pub unsafe fn size(&self) -> Ptr<usize> { self.__size.p() }

    #[inline]
    pub unsafe fn hash_function(&self) -> Ptr<UnorderedMapHasherModuleGlobal> { self.__hasher.p() }

    #[inline]
    pub unsafe fn max_load_factor(&self) -> Ptr<f32> { self.__max_load_factor.p() }

    #[inline]
    pub unsafe fn key_eq(&self) -> Ptr<UnorderedMapEqualModuleGlobal> { self.__bucket_list.p().cast() }

    #[inline]
    pub unsafe fn __node_alloc(&self) -> Ptr<allocator<HashNodeStringBasicStringModule>> {
        self.__bucket_list.p().cast()
    }

    #[inline]
    pub unsafe fn __emplace_unique(
        &self,
        __args: Ptr<pair<Global<Module>, string>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeStringBasicStringModule>>, bool> {
        __try_key_extraction_emplace_unique_closure_pair::<_, _, _, _, _, _, _, _, Ptr<pair<Global<Module>, string>>>(HashTableEmplaceUniqueClosureModuleGlobal { this_: self.p(), _of: PhantomData }, move |__args2: Ptr<pair<Global<Module>, string>>| -> pair<__hash_iterator<Ptr<HashNodeStringBasicStringModule>>, bool> {
            rt::scoped!(unique_ptr_2<HashNodeStringBasicStringModule, __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>>, h = self.__construct_node(__args2));
            let r = self.__node_insert_unique(h.get());
            if r.second {
                h.release();
            }
            r
        }, __args)
    }

    #[inline]
    pub unsafe fn __rehash_unique(&self, __n: usize) { self.__rehash(__n); }

    #[inline]
    pub unsafe fn bucket_count(&self) -> usize { self.__bucket_list.get_deleter().size() }

    #[inline]
    pub unsafe fn __deallocate_node(&self, __nd: Ptr<HashNodeStringBasicStringModule>) {
        let alloc_ = self.__node_alloc();
        allocator_traits::<allocator<HashNodeStringBasicStringModule>>::destroy::<
            pair<Global<Module>, string>,
            allocator<HashNodeStringBasicStringModule>,
            (),
        >(*alloc_, __nd.__get_value());
        __destroy_at_hash_node(__nd);
        allocator_traits::<allocator<HashNodeStringBasicStringModule>>::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list(&self, mut __np: Ptr<__hash_node_base<Ptr<HashNodeStringBasicStringModule>>>) {
        while !__np.is_null() {
            let next = __np.__next;
            self.__deallocate_node(__np.__upcast());
            __np = next;
        }
    }

    #[inline]
    pub unsafe fn new(__hf: Ptr<UnorderedMapHasherModuleGlobal>, __eql: Ptr<UnorderedMapEqualModuleGlobal>) -> Self {
        Self {
            __bucket_list: UniquePtrArrayModuleGlobal::with_ptrrtcvoid(
                Ptr::null(),
                Ptr::to(&mut __bucket_list_deallocator::<
                    allocator<Ptr<__hash_node_base<Ptr<HashNodeStringBasicStringModule>>>>,
                >::new()),
            ),
            __first_node: __hash_node_base::new(),
            __size: 0,
            __hasher: *__hf,
            __max_load_factor: 1.0,
        }
    }

    pub unsafe fn destroy(&self) {
        self.__deallocate_node_list(self.__first_node.__next);
        self.__bucket_list.destroy_2();
    }

    #[inline]
    pub unsafe fn end(&self) -> __hash_iterator<Ptr<HashNodeStringBasicStringModule>> {
        __hash_iterator::with_node(Ptr::null())
    }

    /// Prepare the container for an insertion of the value __value with the hash
    /// __hash. This does a lookup into the container to see if __value is already
    /// present, and performs a rehash if necessary. Returns a pointer to the
    /// existing element if it exists, otherwise nullptr.
    ///
    /// Note that this function does forward exceptions if key_eq() throws, and never
    /// mutates __value or actually inserts into the map.
    pub unsafe fn __node_insert_unique_prepare(
        &self,
        __hash: usize,
        __value: Ptr<pair<Global<Module>, string>>,
    ) -> Ptr<__hash_node_base<Ptr<HashNodeStringBasicStringModule>>> {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash && self.key_eq().call_2(ndptr.__upcast().__get_value(), __value) {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor() || bc == 0 {
            self.__rehash_unique(
                2usize
                    .wrapping_mul(bc)
                    .wrapping_add(!__is_hash_power2_2(bc) as usize)
                    .max(rt::f32_to_usize(ceil_2((*self.size()).wrapping_add(1) as f32 / *self.max_load_factor()))),
            );
        }
        Ptr::null()
    }

    /// Insert the node __nd into the container by pushing it into the right bucket,
    /// and updating size(). Assumes that __nd->__hash is up-to-date, and that
    /// rehashing has already occurred and that no element with the same key exists
    /// in the map.
    pub unsafe fn __node_insert_unique_perform(&self, __nd: Ptr<HashNodeStringBasicStringModule>) {
        let bc = self.bucket_count();
        let chash = __constrain_hash_2(__hash_node_base::<Ptr<HashNodeStringBasicStringModule>>::__hash(&*__nd), bc);
        // insert_after __bucket_list_[__chash], or __first_node if bucket is null
        let mut pn = *self.__bucket_list.index(chash);
        if pn.is_null() {
            pn = self.__first_node.__ptr();
            __nd.m().__next = pn.__next;
            pn.m().__next = __hash_node_base::<Ptr<HashNodeStringBasicStringModule>>::__ptr(&*__nd);
            // fix up __bucket_list_
            *self.__bucket_list.index(chash).m() = pn;
            if !__nd.__next.is_null() {
                *self.__bucket_list.index(__constrain_hash_2(__nd.__next.__hash(), bc)).m() =
                    __hash_node_base::<Ptr<HashNodeStringBasicStringModule>>::__ptr(&*__nd);
            }
        } else {
            __nd.m().__next = pn.__next;
            pn.m().__next = __hash_node_base::<Ptr<HashNodeStringBasicStringModule>>::__ptr(&*__nd);
        }
        let p = self.size();
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<HashNodeStringBasicStringModule>,
    ) -> pair<__hash_iterator<Ptr<HashNodeStringBasicStringModule>>, bool> {
        __nd.m().__hash = self.hash_function().call(__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare(
            __hash_node_base::<Ptr<HashNodeStringBasicStringModule>>::__hash(&*__nd),
            __nd.__get_value(),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __hash_node_base::<Ptr<HashNodeStringBasicStringModule>>::__ptr(&*__nd);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __rehash(&self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = self.bucket_count();
        if __n > bc {
            self.__do_rehash(__n);
        } else if __n < bc {
            __n = __n.max(if __is_hash_power2_2(bc) {
                __next_hash_pow2_2(rt::f32_to_usize(ceil_2(*self.size() as f32 / *self.max_load_factor())))
            } else {
                __next_prime(rt::f32_to_usize(ceil_2(*self.size() as f32 / *self.max_load_factor())))
            });
            if __n < bc {
                self.__do_rehash(__n);
            }
        }
    }

    pub unsafe fn __do_rehash(&self, __bucket_count: usize) {
        let ptr_alloc = self.__bucket_list.get_deleter_mut().__alloc_mut();
        self.__bucket_list.reset_with_ptr(if __bucket_count > 0 {
            allocator_traits::<allocator<Ptr<__hash_node_base<Ptr<HashNodeStringBasicStringModule>>>>>::allocate(
                ptr_alloc,
                __bucket_count,
            )
        } else {
            Ptr::null()
        });
        *self.__bucket_list.get_deleter_mut().size_mut().m() = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *self.__bucket_list.index(__i).m() = Ptr::null();
        }
        let mut pp = self.__first_node.__ptr();
        let mut cp = pp.__next;
        if cp.is_null() {
            return;
        }
        let mut chash = __constrain_hash_2(cp.__hash(), __bucket_count);
        *self.__bucket_list.index(chash).m() = pp;
        let mut phash = chash;
        pp = cp;
        cp = cp.__next;
        while !cp.is_null() {
            chash = __constrain_hash_2(cp.__hash(), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*self.__bucket_list.index(chash)).is_null() {
                *self.__bucket_list.index(chash).m() = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                pp.m().__next = np.__next;
                np.m().__next = (*self.__bucket_list.index(chash)).__next;
                (*self.__bucket_list.index(chash)).m().__next = cp;
            }
            cp = pp.__next;
        }
    }

    pub unsafe fn find(&self, __k: Ptr<Global<Module>>) -> __hash_iterator<Ptr<HashNodeStringBasicStringModule>> {
        let bc = self.bucket_count();
        if bc != 0 && *self.size() != 0 {
            let hash = self.hash_function().call_module(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_value_2(nd.__upcast().__get_value(), __k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }

    pub unsafe fn __construct_node(
        &self,
        __args: Ptr<pair<Global<Module>, string>>,
    ) -> unique_ptr_2<HashNodeStringBasicStringModule, __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>>
    {
        let na = self.__node_alloc();
        let mut h = <unique_ptr_2<
            HashNodeStringBasicStringModule,
            __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<HashNodeStringBasicStringModule>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<
            pair<Global<Module>, string>,
            _,
            _,
            _,
            _,
            allocator<HashNodeStringBasicStringModule>,
            false,
        >(h.deref(), /* hash = */ 0, *na, __args);
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function().call(h.__get_value());
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<pair<Global<Module>, string>>,
    ) -> unique_ptr_2<HashNodeStringBasicStringModule, __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>>
    {
        let na = self.__node_alloc();
        let mut h = <unique_ptr_2<
            HashNodeStringBasicStringModule,
            __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<HashNodeStringBasicStringModule>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_3_args::<
            _,
            _,
            _,
            _,
            allocator<HashNodeStringBasicStringModule>,
            pair<Global<Module>, string>,
            _,
            false,
        >(h.deref(), /* hash = */ __hash, *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase(
        &self,
        __p: __hash_const_iterator<Ptr<HashNodeStringBasicStringModule>>,
    ) -> __hash_iterator<Ptr<HashNodeStringBasicStringModule>> {
        let np = __p.__node;
        rt::check!(ne_hash_const_iterator(__p, __hash_const_iterator::from___hash_node(self.end())), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr() as *mut i8));
        let r = __hash_iterator::with_node(np);
        r.inc();
        Ptr::to(&mut rt::scoped(self.remove(__p)).0);
        r
    }

    pub unsafe fn __erase_unique(&self, __k: Ptr<Global<Module>>) -> usize {
        let i = self.find(__k);
        if eq(i, self.end()) {
            return 0;
        }
        self.erase(__hash_const_iterator::from___hash_node(i));
        1
    }

    pub unsafe fn remove(
        &self,
        __p: __hash_const_iterator<Ptr<HashNodeStringBasicStringModule>>,
    ) -> unique_ptr_2<HashNodeStringBasicStringModule, __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>>
    {
        // current node
        let cn = __p.__node;
        let bc = self.bucket_count();
        let chash = __constrain_hash_2(cn.__hash(), bc);
        // find previous node
        let mut pn = *self.__bucket_list.index(chash);
        while pn.__next != cn {
            pn = pn.__next;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == self.__first_node.__ptr() || __constrain_hash_2(pn.__hash(), bc) != chash {
            if cn.__next.is_null() || __constrain_hash_2(cn.__next.__hash(), bc) != chash {
                *self.__bucket_list.index(chash).m() = Ptr::null();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !cn.__next.is_null() {
            let nhash = __constrain_hash_2(cn.__next.__hash(), bc);
            if nhash != chash {
                *self.__bucket_list.index(nhash).m() = pn;
            }
        }
        // remove __cn
        pn.m().__next = cn.__next;
        cn.m().__next = Ptr::null();
        let p = self.size();
        *p.m() = (*p).wrapping_sub(1);
        unique_ptr_2::with_ptr_move(cn.__upcast(), __hash_node_destructor::new(self.__node_alloc(), true))
    }
}

impl HashTableStringBasicStringString {
    #[inline]
    pub unsafe fn __emplace_unique_string(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) -> pair<__hash_iterator<Ptr<HashNodeStringBasicStringString>>, bool> {
        __try_key_extraction_string::<Ptr<string>, Ptr<string>, string>(
            HashTableEmplaceUniqueClosureString { this_: self.p(), _of: PhantomData },
            move |__args2: Ptr<string>,
                  __args2_2: Ptr<string>|
                  -> pair<__hash_iterator<Ptr<HashNodeStringBasicStringString>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeStringBasicStringString, __hash_node_destructor<allocator<HashNodeStringBasicStringString>>>, h = self.__construct_node_string(__args2, __args2_2));
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_string(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) -> unique_ptr_2<HashNodeStringBasicStringString, __hash_node_destructor<allocator<HashNodeStringBasicStringString>>>
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            HashNodeStringBasicStringString,
            __hash_node_destructor<allocator<HashNodeStringBasicStringString>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<HashNodeStringBasicStringString>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32(h.deref(), /* hash = */ 0, *na, __args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call(h.__get_value());
        core::mem::forget(_h);
        h
    }
}

impl HashTableEmplaceUniqueClosureModuleGlobal {
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<Global<Module>>,
        __args2: Ptr<pair<Global<Module>, string>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeStringBasicStringModule>>, bool> {
        let hash = self.this_.hash_function().call_module(__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<HashNodeStringBasicStringModule>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash && self.this_.key_eq().call_value_2(nd.__upcast().__get_value(), __key) {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(unique_ptr_2<HashNodeStringBasicStringModule, __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>>, h = self.this_.__construct_node_hash(hash, __args2));
            if (*self.this_.size()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size()).wrapping_add(1) as f32 / *self.this_.max_load_factor(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.m().__next = pn.__next;
                pn.m().__next = __hash_node_base::<Ptr<HashNodeStringBasicStringModule>>::__ptr(&*h.get());
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() =
                        __hash_node_base::<Ptr<HashNodeStringBasicStringModule>>::__ptr(&*h.get());
                }
            } else {
                h.m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableWorker {
    pub unsafe fn swap(&self, __u: Ptr<Self>) {
        rt::check!(memory::eq(*self.__node_alloc_mut(), *__u.__node_alloc_mut()), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:2089: libc++ Hardening assertion __node_traits::propagate_on_container_swap::value || this->__node_alloc() == __u.__node_alloc() failed: unordered container::swap: Either propagate_on_container_swap must be true or the allocators must compare equal\n".as_ptr() as *mut i8));
        let npp = self.__bucket_list.release();
        self.__bucket_list.reset_with_ptr(__u.__bucket_list.release());
        __u.__bucket_list.reset_with_ptr(npp);
        swap_mut(self.__bucket_list.get_deleter_mut().size_mut(), __u.__bucket_list.get_deleter_mut().size_mut());
        swap_mut(self.__first_node.__next.p(), __u.__first_node.__next.p());
        swap_mut(self.__size.p(), __u.__size.p());
        swap_mut_2::<HashSharedPtr<shared_ptr<Worker>>>(self.__bucket_list.p().cast(), __u.__bucket_list.p().cast());
        swap_mut(self.__max_load_factor.p(), __u.__max_load_factor.p());
        swap_mut_equal_to::<shared_ptr<Worker>>(self.__bucket_list.p().cast(), __u.__bucket_list.p().cast());
        if *self.size_mut() > 0 {
            *self.__bucket_list.index(__constrain_hash_2(self.__first_node.__next.__hash(), self.bucket_count())).m() =
                self.__first_node.__ptr();
        }
        if *__u.size_mut() > 0 {
            *__u.__bucket_list.index(__constrain_hash_2(__u.__first_node.__next.__hash(), __u.bucket_count())).m() =
                __u.__first_node.__ptr();
        }
    }
}
