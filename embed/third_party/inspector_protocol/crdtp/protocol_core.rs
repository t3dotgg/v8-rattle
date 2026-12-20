// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/protocol_core.cc, third_party/inspector_protocol/crdtp/protocol_core.h
// What libv8.so has in another form than third_party/inspector_protocol/crdtp/protocol_core.rs, or alone.

use super::*;
use crate::lib::memory::{Call_2, DestroyAt};
use crate::src::base::growing_circular_queue::Allocate;

impl<T: Copy> ProtocolTypeTraitsVector<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn deserialize<U: Copy>(state: *mut DeserializerState, value: *mut vector<T, allocator<T>>) -> bool
    where
        __split_buffer<T>: rt::Destroy,
        allocator_traits<allocator<T>>: memory::Construct<allocator<T>, T>,
        allocator<T>: Allocate<T>,
        U: DeserializeLocation<T>,
    {
        let tokenizer = DeserializerState::tokenizer(state);
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ENVELOPE) {
            CBORTokenizer::enter_envelope(tokenizer);
        }
        if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ARRAY_START) {
            DeserializerState::register_error(state, Error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::next(tokenizer);
        while !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STOP) {
            vector::<T, allocator<T>>::emplace_back(value);
            if !<U as DeserializeLocation<T>>::deserialize(state, vector::back_mut(value)) {
                return false;
            }
            CBORTokenizer::next(tokenizer);
        }
        true
    }
}

impl<T: Copy>
    ProtocolTypeTraitsVector<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>
{
    #[inline]
    pub unsafe fn deserialize_unique_ptr_vector_ptr(
        state: *mut DeserializerState,
        value: *mut vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
    ) -> bool
    where
        __split_buffer<unique_ptr<T, default_delete<T>>>: rt::Destroy,
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        T: Construct + DeserializerDescriptor_2,
        default_delete<T>: Call_2<*mut T, (), (), ()>,
    {
        let tokenizer = DeserializerState::tokenizer(state);
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ENVELOPE) {
            CBORTokenizer::enter_envelope(tokenizer);
        }
        if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ARRAY_START) {
            DeserializerState::register_error(state, Error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::next(tokenizer);
        while !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STOP) {
            vector::emplace_back(value);
            if !ProtocolTypeTraitsUniquePtr::<unique_ptr<T, default_delete<T>>>::deserialize_2(
                state,
                vector::back_mut(value),
            ) {
                return false;
            }
            CBORTokenizer::next(tokenizer);
        }
        true
    }
}

impl<T: Copy> Deserialize<unique_ptr<T, default_delete<T>>>
    for ProtocolTypeTraitsVector<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>
where
    __split_buffer<unique_ptr<T, default_delete<T>>>: rt::Destroy,
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    T: New + DeserializerDescriptor_2,
    default_delete<T>: Call_2<*mut T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn deserialize(
        state: *mut DeserializerState,
        value: *mut vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
    ) -> bool {
        ProtocolTypeTraitsVector::<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>::deserialize::<ProtocolTypeTraitsUniquePtr<unique_ptr<T, default_delete<T>>>>(state, value)
    }
}

impl<T: Copy>
    ProtocolTypeTraitsUniquePtrVectorUniquePtr<
        unique_ptr<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn deserialize(
        state: *mut DeserializerState,
        value: *mut unique_ptr<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>,
    ) -> bool
    where
        unique_ptr<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>: rt::Destroy,
        ProtocolTypeTraitsVector<vector<T, allocator<T>>>: Deserialize<T>,
        *mut T: DestroyAt<(), 0>,
    {
        rt::scoped!(
            unique_ptr<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>,
            res = make_unique::<_, unique_ptr<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>>(
                vector::<T, allocator<T>>::new()
            )
        );
        if !<ProtocolTypeTraitsVector<vector<T, allocator<T>>> as Deserialize<T>>::deserialize(state, res.get()) {
            return false;
        }
        unique_ptr::<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>::assign_move_vector(
            value,
            &raw mut res,
        );
        true
    }
}

impl<T: Copy>
    ProtocolTypeTraitsUniquePtrVectorUniquePtr<
        unique_ptr<
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
            default_delete<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn deserialize_unique_ptr_vector_unique_ptr_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr<
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
            default_delete<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
        >,
    ) -> bool
    where
        __split_buffer<unique_ptr<T, default_delete<T>>>: rt::Destroy,
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        unique_ptr<
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
            default_delete<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
        >: rt::Destroy,
        T: Construct + DeserializerDescriptor_2,
        default_delete<T>: Call_2<*mut T, (), (), ()>,
    {
        rt::scoped!(
            unique_ptr<
                vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
                default_delete<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
            >,
            res = make_unique::<
                _,
                unique_ptr<
                    vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
                    default_delete<
                        vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
                    >,
                >,
            >(
                vector::<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>::new()
            )
        );
        if !ProtocolTypeTraitsVector::<
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
        >::deserialize_unique_ptr_vector_ptr(state, res.get())
        {
            return false;
        }
        unique_ptr::assign_move_vector(value, &raw mut res);
        true
    }
}

impl<T: Copy> ProtocolTypeTraitsUniquePtr<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn deserialize(state: *mut DeserializerState, value: *mut unique_ptr<T, default_delete<T>>) -> bool
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        T: New + DeserializerDescriptor_2,
        default_delete<T>: Call_2<*mut T, (), (), ()>,
    {
        rt::scoped!(unique_ptr<T, default_delete<T>>, res = DeserializableProtocolObject::<T>::deserialize(state));
        if !res.to_bool() {
            return false;
        }
        unique_ptr::assign_move::<(), (), ()>(value, &raw mut res);
        true
    }

    #[inline]
    pub unsafe fn deserialize_2(state: *mut DeserializerState, value: *mut unique_ptr<T, default_delete<T>>) -> bool
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        T: Construct + DeserializerDescriptor_2,
        default_delete<T>: Call_2<*mut T, (), (), ()>,
    {
        rt::scoped!(unique_ptr<T, default_delete<T>>, res = DeserializableProtocolObject::<T>::deserialize_2(state));
        if !res.to_bool() {
            return false;
        }
        unique_ptr::assign_move::<(), (), ()>(value, &raw mut res);
        true
    }
}

impl<T: Copy> DeserializeLocation<unique_ptr<T, default_delete<T>>>
    for ProtocolTypeTraitsUniquePtr<unique_ptr<T, default_delete<T>>>
where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    T: New + DeserializerDescriptor_2,
    default_delete<T>: Call_2<*mut T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn deserialize(state: *mut DeserializerState, value: *mut unique_ptr<T, default_delete<T>>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<T, default_delete<T>>>::deserialize(state, value)
    }
}
