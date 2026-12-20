// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h
// What libv8.so has in another form than third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.rs, or alone.

use super::*;

impl<Derived: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    ContainerOfImplBase<
        Derived,
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<W, allocator<W>>,
    >
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
        X: Destroy_4,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        optional_2::<
            function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
            __optional_move_base<
                function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                __optional_destruct_base<
                    function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                >,
            >,
        >::destroy(&raw mut (*this).manual_dict_provider);
        AggregateOfImpl::<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>::destroy_2(&raw mut (*this).inner);
        <DomainBase<Derived, vector<T, allocator<T>>, list<W, allocator<W>>>>::destroy_3(
            this as *mut DomainBase<Derived, vector<T, allocator<T>>, list<W, allocator<W>>>,
        );
    }
}

impl<T: Copy, InnerDomainT: Copy, U: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>>,
        vector<T, allocator<T>>,
        InnerDomainT,
        list<U, allocator<U>>,
    >
{
    #[inline]
    pub unsafe fn get_value<V: Copy>(
        ret: *mut vector<T, allocator<T>>,
        this: *const Self,
        value: *const list<U, allocator<U>>,
    ) where
        vector<T, allocator<T>>: rt::Destroy + InsertWithPosition<T>,
        InnerDomainT: GetValueI8<U, T, V>,
    {
        *ret = vector::<T, allocator<T>>::new();
        let _result = rt::guard(ret);
        let mut begin = list::<U, allocator<U>>::begin(value);
        let end = list::<U, allocator<U>>::end(value);
        while ne_list_const_iterator::<U>(begin, end) {
            let v = begin.deref();
            <vector<T, allocator<T>> as InsertWithPosition<T>>::insert(
                ret,
                __wrap_iter::<*const T>::from_ptr(vector::<T, allocator<T>>::end_mut(ret)),
                &mut <InnerDomainT as GetValueI8<U, T, V>>::get_value(&raw const (*this).inner, v),
            );
            __list_const_iterator::<U>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }
}

pub trait GetValue<T, U, V>: Sized {
    unsafe fn get_value(ret: *mut T, this: *const Self, v: *const U);
}

pub trait GetValueI8<T, U, V>: Sized {
    unsafe fn get_value(this: *const Self, v: *const T) -> U;
}

pub trait FromValueValue<T, U>: Sized {
    unsafe fn from_value(
        this: *const Self,
        p1: *const T,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase<
    Derived,
    T,
    InnerDomain,
    U = ContainerOfImplBase<
        Derived,
        T,
        InnerDomain,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >,
> {
    pub base: U,
    pub _of: std::marker::PhantomData<(Derived, T, InnerDomain)>,
}

impl<Derived: Copy, T: Copy, InnerDomain: Copy, U: Copy> SequenceContainerOfImplBase<Derived, T, InnerDomain, U> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        U: ConstructCopy,
    {
        <U as ConstructCopy>::construct_copy(this as *mut U, other as *const U);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        U: ConstructMove,
    {
        <U as ConstructMove>::construct_move(this as *mut U, other as *mut U);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        U: Destroy,
    {
        <U as Destroy>::destroy(this as *mut U);
    }
}

impl<T: Copy, InnerDomain: Copy, U: Copy>
    SequenceContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
        vector<T, allocator<T>>,
        InnerDomain,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            InnerDomain,
            list<U, allocator<U>>,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
        InnerDomain: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        __list_imp<U, allocator<U>>: DeleteNode<U>,
    {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            InnerDomain,
            list<U, allocator<U>>,
        >>::destroy_2(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                vector<T, allocator<T>>,
                InnerDomain,
                list<U, allocator<U>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn count_number_of_fields(this: *mut Self, val: *mut list<U, allocator<U>>) -> usize {
        let mut total_weight: usize = 0;
        let mut begin = list::<U, allocator<U>>::begin_mut(val);
        let end = list::<U, allocator<U>>::end_mut(val);
        while ne::<U>(begin, end) {
            let i = begin.deref();
            total_weight = total_weight.wrapping_add(DomainBase::<
                InnerDomain,
                T,
                U,
                vector<U, allocator<U>>,
                vector<T, allocator<T>>,
            >::count_number_of_fields(
                &raw mut (*this).base.inner
                    as *mut DomainBase<InnerDomain, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
                i,
            ));
            __list_iterator::<U>::inc(&raw mut begin);
        }
        total_weight
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    SequenceContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
        X: Destroy_4,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >>::destroy_3(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                    list<W, allocator<W>>,
                >,
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
        );
    }
}

impl<T: Copy, InnerDomain: Copy>
    SequenceContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InnerDomain,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InnerDomain,
    >
{
    #[inline]
    pub unsafe fn count_number_of_fields_ref<U: Copy>(this: *mut Self, val: *mut T) -> usize
    where
        T: Begin<*mut T, __wrap_iter<*mut U>> + End<*mut T, __wrap_iter<*mut U>>,
    {
        let mut total_weight: usize = 0;
        for i in rt::each(
            <T as Begin<*mut T, __wrap_iter<*mut U>>>::begin(val).__i,
            <T as End<*mut T, __wrap_iter<*mut U>>>::end(val).__i,
        ) {
            total_weight = total_weight.wrapping_add(DomainBase::<
                InnerDomain,
                U,
                U,
                vector<U, allocator<U>>,
                vector<U, allocator<U>>,
            >::count_number_of_fields(
                &raw mut (*this).base.inner
                    as *mut DomainBase<InnerDomain, U, U, vector<U, allocator<U>>, vector<U, allocator<U>>>,
                i,
            ));
        }
        total_weight
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl<T, InnerDomain, U = T, V = bool, W = optional<V>> {
    pub base: SequenceContainerOfImplBase<
        SequenceContainerOfImpl<T, InnerDomain, U, V, W>,
        T,
        InnerDomain,
        ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>,
    >,
}

impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy> SequenceContainerOfImpl<T, InnerDomain, U, V, W> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: ConstructCopy,
    {
        SequenceContainerOfImplBase::<
            SequenceContainerOfImpl<T, InnerDomain, U, V, W>,
            T,
            InnerDomain,
            ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>,
        >::construct_copy(
            this as *mut SequenceContainerOfImplBase<
                Self,
                T,
                InnerDomain,
                ContainerOfImplBase<Self, T, InnerDomain, U, V, W>,
            >,
            other
                as *const SequenceContainerOfImplBase<
                    Self,
                    T,
                    InnerDomain,
                    ContainerOfImplBase<Self, T, InnerDomain, U, V, W>,
                >,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: ConstructMove,
    {
        SequenceContainerOfImplBase::<
            SequenceContainerOfImpl<T, InnerDomain, U, V, W>,
            T,
            InnerDomain,
            ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>,
        >::construct_move(
            this as *mut SequenceContainerOfImplBase<
                Self,
                T,
                InnerDomain,
                ContainerOfImplBase<Self, T, InnerDomain, U, V, W>,
            >,
            other
                as *mut SequenceContainerOfImplBase<
                    Self,
                    T,
                    InnerDomain,
                    ContainerOfImplBase<Self, T, InnerDomain, U, V, W>,
                >,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: Destroy,
    {
        SequenceContainerOfImplBase::<
            SequenceContainerOfImpl<T, InnerDomain, U, V, W>,
            T,
            InnerDomain,
            ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>,
        >::destroy(
            this as *mut SequenceContainerOfImplBase<
                Self,
                T,
                InnerDomain,
                ContainerOfImplBase<Self, T, InnerDomain, U, V, W>,
            >,
        );
    }
}

impl<T: Copy, InnerDomain: Copy, U: Copy>
    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
        InnerDomain: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        __list_imp<U, allocator<U>>: DeleteNode<U>,
    {
        SequenceContainerOfImplBase::<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            InnerDomain,
            ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                vector<T, allocator<T>>,
                InnerDomain,
                list<U, allocator<U>>,
            >,
        >::destroy_2(
            this as *mut SequenceContainerOfImplBase<
                Self,
                vector<T, allocator<T>>,
                InnerDomain,
                ContainerOfImplBase<Self, vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
            >,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<W, allocator<W>>,
    >
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
        X: Destroy_4,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        SequenceContainerOfImplBase::<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            ContainerOfImplBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                    list<W, allocator<W>>,
                >,
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
        >::destroy_3(
            this as *mut SequenceContainerOfImplBase<
                Self,
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                ContainerOfImplBase<
                    Self,
                    vector<T, allocator<T>>,
                    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                    list<W, allocator<W>>,
                >,
            >,
        );
    }
}
