// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/math-random.cc, src/numbers/math-random.h

use crate::src::base::logging::check;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::globals::{AllocationType, SYSTEM_POINTER_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::pod_array::{PodArray, PodArrayBase};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUndefinedUnionFixedDoubleArray};
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathRandom {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathRandomState {
    pub s0: usize,
    pub s1: usize,
}

impl MathRandom {
    pub const CACHE_SIZE: i32 = 64;
}

/// Use RefillCache on 32-bit architecture since CSA/Torque can't generate
/// code operating with 64-bit values.
pub const USE_REFILL_CACHE: bool = SYSTEM_POINTER_SIZE == 4;

impl MathRandom {
    pub unsafe fn initialize_context(isolate: *mut Isolate, native_context: DirectHandle<Context>) {
        let pod = DirectHandle::<PodArray<MathRandomState>>::from_handle(PodArray::<MathRandomState>::make(
            isolate,
            1,
            AllocationType::Old,
        ));
        Context::set_math_random_state(
            native_context.arrow().arrow().arrow(),
            <Tagged<ByteArray>>::from_tagged::<PodArray<MathRandomState>>(pod.deref()),
        );
        Self::reset_context(native_context.deref());
        if USE_REFILL_CACHE {
            let cache = cast::<Handle<FixedArrayBase>, Handle<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                FactoryBase::<Factory>::new_fixed_double_array(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    Self::CACHE_SIZE as u32,
                    AllocationType::Young,
                ),
            );
            for i in 0..Self::CACHE_SIZE {
                FixedDoubleArray::set(cache.arrow().arrow(), i as u32, 0.0);
            }
            Context::set_math_random_cache(
                native_context.arrow().arrow().arrow(),
                TaggedUndefinedUnionFixedDoubleArray::from_tagged::<FixedDoubleArray>(cache.deref()),
            );
        } else {
            Context::set_math_random_cache(
                native_context.arrow().arrow().arrow(),
                TaggedUndefinedUnionFixedDoubleArray::from_tagged_read_only::<Undefined>(
                    ReadOnlyRoots::from_isolate(isolate).undefined_value(),
                ),
            );
        }
    }

    pub unsafe fn reset_context(native_context: Tagged<Context>) {
        Context::set_math_random_index(native_context.arrow(), Smi::zero());
        let state = MathRandomState { s0: 0, s1: 0 };
        PodArrayBase::<MathRandomState, ByteArray>::set(
            cast::<Tagged<ByteArray>, Tagged<PodArray<MathRandomState>>, PodArray<MathRandomState>, ByteArray>(
                Context::math_random_state(native_context.arrow()),
            )
            .arrow() as *mut PodArrayBase<MathRandomState, ByteArray>,
            0,
            &raw const state,
        );
    }

    /// Takes native context as a raw Address for ExternalReference usage.
    /// Returns a tagged Smi as a raw Address.
    pub unsafe fn initialize_and_maybe_refill_cache(isolate: *mut Isolate, raw_native_context: usize) -> usize {
        let native_context =
            cast::<TaggedObject, Tagged<Context>, Context, Object>(TaggedObject::with_o(raw_native_context));
        let pod = cast::<Tagged<ByteArray>, Tagged<PodArray<MathRandomState>>, PodArray<MathRandomState>, ByteArray>(
            Context::math_random_state(native_context.arrow()),
        );
        let mut state = PodArrayBase::<MathRandomState, ByteArray>::get_math_random_state(
            pod.arrow() as *mut PodArrayBase<MathRandomState, ByteArray>,
            0,
        );
        // Initialize state if not yet initialized. If a fixed random seed was
        // requested, use it to reset our state the first time a script asks for
        // random numbers in this context. This ensures the script sees a consistent
        // sequence.
        if state.s0 == 0 && state.s1 == 0 {
            let mut seed: usize = 0;
            if (*V8_FLAGS.p()).random_seed.to_i32() != 0 {
                seed = (*V8_FLAGS.p()).random_seed.to_i32() as usize;
            } else {
                RandomNumberGenerator::next_bytes(
                    Isolate::random_number_generator(isolate),
                    &raw mut seed as *mut rt::c_void,
                    size_of::<usize>(),
                );
            }
            state.s0 = RandomNumberGenerator::murmur_hash3(seed);
            state.s1 = RandomNumberGenerator::murmur_hash3(!seed);
            check!(state.s0 != 0 || state.s1 != 0, c"state.s0 != 0 || state.s1 != 0");
        }
        if !USE_REFILL_CACHE {
            PodArrayBase::<MathRandomState, ByteArray>::set(
                pod.arrow() as *mut PodArrayBase<MathRandomState, ByteArray>,
                0,
                &raw const state,
            );
            return Smi::zero().base.ptr();
        }
        let cache = cast::<
            TaggedUndefinedUnionFixedDoubleArray,
            Tagged<FixedDoubleArray>,
            FixedDoubleArray,
            Union<Undefined, FixedDoubleArray>,
        >(Context::math_random_cache(native_context.arrow()));
        // Create random numbers.
        let mut i = Self::CACHE_SIZE - 1;
        while i >= 0 {
            // Generate random numbers using xorshift128+.
            let random = RandomNumberGenerator::xor_shift128(&raw mut state.s0, &raw mut state.s1);
            FixedDoubleArray::set(cache.arrow(), i as u32, RandomNumberGenerator::to_double(random));
            i -= 1;
        }
        PodArrayBase::<MathRandomState, ByteArray>::set(
            pod.arrow() as *mut PodArrayBase<MathRandomState, ByteArray>,
            0,
            &raw const state,
        );
        let new_index = Smi::from_int(Self::CACHE_SIZE);
        Context::set_math_random_index(native_context.arrow(), new_index);
        new_index.base.ptr()
    }
}
