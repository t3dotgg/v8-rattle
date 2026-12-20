// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/hash-seed-inl.h, src/numbers/hash-seed.cc, src/numbers/hash-seed.h

use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::tagged_field::UnalignedValueMember;
use crate::src::roots::roots::ReadOnlyRoots;

impl HashSeed {
    #[inline]
    pub unsafe fn new_Isolate_ptr(isolate: *mut Isolate) -> Self {
        Self::new_ReadOnlyRoots(ReadOnlyRoots::new_Isolate_ptr(isolate))
    }

    #[inline]
    pub unsafe fn new_LocalIsolate_ptr(isolate: *mut LocalIsolate) -> Self {
        Self::new_ReadOnlyRoots(ReadOnlyRoots::new_LocalIsolate_ptr(isolate))
    }

    #[inline]
    pub unsafe fn new_ReadOnlyRoots(roots: ReadOnlyRoots) -> Self {
        Self { data_: HashSeedWrapper::data(roots.hash_seed().base.op_arrow()) }
    }

    #[inline]
    pub unsafe fn Default_() -> Self { Self::new(*HashSeed_kDefaultData.p()) }

    #[inline]
    pub unsafe fn seed(self) -> usize { (*self.data_).seed }

    #[inline]
    pub unsafe fn secret(self) -> *const usize { &raw const (*self.data_).secrets as *const usize }
}

pub static kDefaultSeed: rt::Const<HashSeed_Data> = rt::Const::new(HashSeed_Data {
    seed: 0,
    secrets: [3257665815644502181, 10067880064238660809, 5418857496715711651],
});

pub static HashSeed_kDefaultData: rt::Const<*const HashSeed_Data> = rt::Const::new(kDefaultSeed.p());

impl HashSeed {
    /// Generates a hash seed (from --hash-seed or the RNG) and writes it
    /// together with derived secrets into the isolate's hash_seed in
    /// its read-only roots.
    pub unsafe fn InitializeRoots(isolate: *mut Isolate) {
        let seed: usize = if (*v8_flags.p()).hash_seed.to_usize() == 0 {
            let rnd = RandomNumberGenerator::NextInt64(Isolate::random_number_generator(isolate));
            rnd as usize
        } else {
            (*v8_flags.p()).hash_seed.to_usize()
        };
        // Write the seed and derived secrets into the read-only roots
        // HashSeedWrapper.
        let data = UnalignedValueMember::<HashSeed_Data, 32>::address(
            &raw mut (*ReadOnlyRoots::new_Isolate_ptr(isolate).hash_seed().base.op_arrow()).data_,
        );
        // Copy from the default seed and just override the meta seed.
        *data = *kDefaultSeed.p();
        (*data).seed = seed;
    }
}

/// A lightweight view over the hash_seed ByteArray in read-only roots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSeed {
    /// Pointer into the Data overlaying the ByteArray data (either
    /// points to read-only roots or to kDefaultData).
    pub data_: *const HashSeed_Data,
}

impl HashSeed {
    pub const kSecretsCount: i32 = 3;
}

/// The ReadOnlyRoots::hash_seed() byte array can be interpreted
/// as a HashSeed::Data struct.
/// Since this maps over either the read-only roots or over a static byte
/// array, and in both cases, must be allocated at 8-byte boundaries,
/// we don't use V8_OBJECT here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSeed_Data {
    /// meta seed from --hash-seed, 0 = generate at startup
    pub seed: usize,
    /// When V8_USE_DEFAULT_HASHER_SECRET is enabled, these are just
    /// RAPIDHASH_DEFAULT_SECRET. Otherwise they are derived from the seed
    /// using rapidhash_make_secret().
    pub secrets: [usize; HashSeed::kSecretsCount as usize],
}

impl HashSeed {
    #[inline]
    pub unsafe fn new(data: *const HashSeed_Data) -> Self { Self { data_: data } }
}

const _: () = assert!(align_of::<HashSeed_Data>() == align_of::<usize>());
