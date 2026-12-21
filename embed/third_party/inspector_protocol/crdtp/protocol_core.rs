// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/protocol_core.cc, third_party/inspector_protocol/crdtp/protocol_core.h
// What libv8.so has in another form than third_party/inspector_protocol/crdtp/protocol_core.rs, or alone.

use super::*;
use crate::lib::memory::Allocate;

impl<T: Copy> ProtocolTypeTraitsVector<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn deserialize<U: Copy>(state: Ptr<DeserializerState>, value: Ptr<vector<T, allocator<T>>>) -> bool
    where
        __split_buffer<T>: rt::Destroy,
        Ptr<T>: ConstructAt,
        allocator<T>: Allocate<T>,
        U: DeserializeWithValueLocation<T>,
    {
        let tokenizer = state.tokenizer();
        if matches!(tokenizer.token_tag(), CBORTokenTag::ENVELOPE) {
            tokenizer.enter_envelope();
        }
        if !matches!(tokenizer.token_tag(), CBORTokenTag::ARRAY_START) {
            state.register_error(Error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        tokenizer.next();
        while !matches!(tokenizer.token_tag(), CBORTokenTag::STOP) {
            value.emplace_back();
            if !<U as DeserializeWithValueLocation<T>>::deserialize(state, value.back_mut()) {
                return false;
            }
            tokenizer.next();
        }
        true
    }
}
