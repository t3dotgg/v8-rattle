// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/scanner-streams-unittest.cc

use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq, check_gt, v8_fatal};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{AssertHelper, Test, TestInfo};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    UniquePtrScannerStreamsTestAdvanceMatchAdvanceUntilTest, UniquePtrScannerStreamsTestCharacterStreamsTest,
    UniquePtrScannerStreamsTestCloneCharacterStreamsTest, UniquePtrScannerStreamsTestFlexibleStreamCloneAndSeekTest,
    UniquePtrScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest,
    UniquePtrScannerStreamsTestFlexibleStreamLocalBufferOverflowTest,
    UniquePtrScannerStreamsTestFlexibleStreamPastEndTest, UniquePtrScannerStreamsTestRegress523440299Test,
    UniquePtrScannerStreamsTestRegress6377Test, UniquePtrScannerStreamsTestRegress651333Test,
    UniquePtrScannerStreamsTestRegress6836Test, UniquePtrScannerStreamsTestRelocatingCharacterStreamTest,
    UniquePtrScannerStreamsTestRelocatingUnbufferedCharacterStreamTest,
    UniquePtrScannerStreamsTestStreamSizeExceedsMaxBoundsTest,
    UniquePtrScannerStreamsTestTestOverlongAndInvalidSequencesTest,
    UniquePtrScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest,
    UniquePtrScannerStreamsTestUtf8AdvanceUntilTest, UniquePtrScannerStreamsTestUtf8ChunkBoundariesTest,
    UniquePtrScannerStreamsTestUtf8SingleByteChunksTest, UniquePtrScannerStreamsTestUtf8SplitBOMTest,
    UniquePtrScannerStreamsTestUtf8SplitMultiBOMTest, UniquePtrScannerStreamsTestUtf8StreamAsciiOnlyTest,
    UniquePtrScannerStreamsTestUtf8StreamBOMTest, UniquePtrScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::TestWithIsolate;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::make_death_test_matcher;
#[cfg(not(feature = "libv8.so"))]
use crate::imports::strncpy;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, default_delete, make_unique, unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::{CharTraitsI8, CharTraitsU16};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::{VectorU16Vector, VectorU8Vector, vector};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{check_ne, cmp_eq_impl_10, cmp_eq_impl_i8};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::macros::arraysize;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::AllocationType;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_primitive;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_context::{Context, ContextScope};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::{HandleScope, MaybeLocal};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_script::{
    ChunkEncoding, ExternalSourceStream, FlexibleExternalSourceStream, FlexibleExternalSourceStreamChunk,
    StreamedSourceEncoding,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::api::api::Utils;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{check_eq_3, check_eq_4};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::{Vector, one_byte_vector_with_length};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::isolate;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::Handle_2;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::casting::cast;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_object::is_external_string_heap_object;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::string::{ExternalString, String};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::parsing::scanner::{Scanner, Utf16CharacterStream};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::parsing::scanner_character_streams::ScannerStream;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::strings::unicode::{Utf16, is_line_terminator};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::memcopy::mem_move;

/// Implement ExternalSourceStream based on const char**.
/// This will take each string as one chunk. The last chunk must be empty.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkSource {
    pub base: ExternalSourceStream,
    pub chunks: vector<ChunkSourceChunk, allocator<ChunkSourceChunk>>,
    pub current: usize,
}

#[cfg(feature = "unittests")]
rt::derives!(ChunkSource, base: ExternalSourceStream);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkSourceChunk {
    pub ptr: Ptr<u8>,
    pub len: usize,
}

#[cfg(feature = "unittests")]
impl ChunkSource {
    #[inline]
    pub unsafe fn new<Char: Copy, T: Copy>(mut chunks: Ptr<Ptr<Char>>) -> Self
    where
        T: Length<Char>,
    {
        let mut this = Self { base: ExternalSourceStream::new(), chunks: vector::new(), current: 0 };
        this.vptr = Ptr::new(rt::table!(CHUNK_SOURCE_VTABLE));
        loop {
            this.chunks.push_back_move(ChunkSourceChunk {
                ptr: (*chunks).cast(),
                len: (size_of::<Char>() / size_of::<u8>()).wrapping_mul(<T as Length<Char>>::length(*chunks)),
            });
            chunks = chunks.add(1);
            if this.chunks.back_mut().len <= 0 {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn from_str(mut chunks: Ptr<i8>) -> Self {
        let mut this = Self { base: ExternalSourceStream::new(), chunks: vector::new(), current: 0 };
        this.vptr = Ptr::new(rt::table!(CHUNK_SOURCE_VTABLE));
        loop {
            this.chunks.push_back_move(ChunkSourceChunk { ptr: chunks.cast(), len: rt::strlen(chunks) });
            chunks = chunks.add(rt::strlen(chunks).wrapping_add(1));
            if this.chunks.back_mut().len <= 0 {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn with_data(data: Ptr<u8>, char_size: usize, len: usize, extra_chunky: bool) -> Self {
        let mut this = Self { base: ExternalSourceStream::new(), chunks: vector::new(), current: 0 };
        this.vptr = Ptr::new(rt::table!(CHUNK_SOURCE_VTABLE));
        // If extra_chunky, we'll use increasingly large chunk sizes.  If not, we'll
        // have a single chunk of full length. Make sure that chunks are always
        // aligned to char-size though.
        let mut chunk_size: usize = if extra_chunky { char_size } else { len };
        let mut i: usize = 0;
        while i < len {
            this.chunks.push_back_move(ChunkSourceChunk { ptr: data.add(i), len: chunk_size.min(len.wrapping_sub(i)) });
            i = i.wrapping_add(chunk_size);
            chunk_size = chunk_size.wrapping_add(char_size);
        }
        this.chunks.push_back_move(ChunkSourceChunk { ptr: Ptr::null(), len: 0 });
        this
    }

    #[inline]
    pub unsafe fn from_u8(chunks: Ptr<VectorU8Vector>) -> Self {
        let mut this = Self { base: ExternalSourceStream::new(), chunks: vector::new(), current: 0 };
        this.vptr = Ptr::new(rt::table!(CHUNK_SOURCE_VTABLE));
        for c in rt::each(chunks.begin().__i, chunks.end().__i) {
            this.chunks.push_back_move(ChunkSourceChunk { ptr: c.data(), len: c.size() });
        }
        this.chunks.push_back_move(ChunkSourceChunk { ptr: Ptr::null(), len: 0 });
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CHUNK_SOURCE_VTABLE));
        self.chunks.destroy();
        ExternalSourceStream::destroy(self);
    }

    #[inline]
    pub unsafe fn get_more_data(&self, src: Ptr<Ptr<u8>>) -> usize {
        // DCHECK_LT(current, chunks.size());
        let next = self.chunks.index_mut({
            let v = self.current;
            self.m().current = v.wrapping_add(1);
            v
        });
        let chunk = rt::operator_new_array(rt::array_size::<u8>(next.len, 0)).cast::<u8>();
        if next.len > 0 {
            mem_move(chunk.cast(), next.ptr.cast(), next.len);
        }
        *src.m() = chunk;
        next.len
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkSourceVtable {
    pub destroy: unsafe fn(*mut ChunkSource),
    pub delete: unsafe fn(*mut ChunkSource),
    pub get_more_data: unsafe fn(*mut ChunkSource, *mut Ptr<u8>) -> usize,
}

#[cfg(feature = "unittests")]
impl rt::Destroy for ChunkSource {
    #[inline(always)]
    unsafe fn destroy(this: *mut ChunkSource) { ChunkSource::destroy(&*this) }
}

#[cfg(feature = "unittests")]
pub static CHUNK_SOURCE_VTABLE: rt::Const<(rt::VTable<ChunkSourceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ChunkSourceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_more_data: |p0, p1| unsafe { (*p0).get_more_data(Ptr::new(p1)) },
    },
},));

pub trait Length<T>: Sized {
    unsafe fn length(__s: Ptr<T>) -> usize;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleChunkSource {
    pub base: FlexibleExternalSourceStream,
    pub chunks: vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
    pub current: usize,
}

#[cfg(feature = "unittests")]
rt::derives!(FlexibleChunkSource, base: FlexibleExternalSourceStream);

#[cfg(feature = "unittests")]
impl FlexibleChunkSource {
    #[inline]
    pub unsafe fn new(
        chunks: Ptr<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>>,
    ) -> Self {
        let mut this = Self { base: FlexibleExternalSourceStream::new(), chunks: vector::new_move(chunks), current: 0 };
        this.vptr = Ptr::new(rt::table!(FLEXIBLE_CHUNK_SOURCE_VTABLE));
        if this.chunks.empty() || this.chunks.back_mut().length_in_characters > 0 {
            this.chunks.push_back(Ptr::to(&mut FlexibleExternalSourceStreamChunk::new(
                Ptr::null(),
                if this.chunks.empty() { 0 } else { this.chunks.back_mut().end_position() },
                0,
                ChunkEncoding::OneByte,
            )));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FLEXIBLE_CHUNK_SOURCE_VTABLE));
        self.chunks.destroy();
        FlexibleExternalSourceStream::destroy(self);
    }

    #[inline]
    pub unsafe fn get_next_chunk(&self) -> FlexibleExternalSourceStreamChunk {
        // DCHECK_LT(current, chunks.size());
        *self.chunks.index_mut({
            let v = self.current;
            self.m().current = v.wrapping_add(1);
            v
        })
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleChunkSourceVtable {
    pub destroy: unsafe fn(*mut FlexibleChunkSource),
    pub delete: unsafe fn(*mut FlexibleChunkSource),
    pub get_next_chunk: unsafe fn(*mut FlexibleChunkSource) -> FlexibleExternalSourceStreamChunk,
}

#[cfg(feature = "unittests")]
impl rt::Destroy for FlexibleChunkSource {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlexibleChunkSource) { FlexibleChunkSource::destroy(&*this) }
}

#[cfg(feature = "unittests")]
pub static FLEXIBLE_CHUNK_SOURCE_VTABLE: rt::Const<(rt::VTable<FlexibleChunkSourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FlexibleChunkSourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_next_chunk: |p0| unsafe { (*p0).get_next_chunk() },
        },
    },));

/// Checks that Lock() / unlock() pairs are balanced. Not thread-safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockChecker {
    pub lock_depth: i32,
}

impl LockChecker {
    #[inline]
    pub unsafe fn new() -> Self { Self { lock_depth: 0 } }

    #[inline]
    pub unsafe fn destroy(&self) {
        check_eq!(0, self.lock_depth, c"0 == lock_depth_");
    }

    #[inline]
    pub unsafe fn lock(&self) { self.m().lock_depth = self.lock_depth.wrapping_add(1); }

    #[inline]
    pub unsafe fn unlock(&self) {
        check_gt!(self.lock_depth, 0, c"lock_depth_ > 0");
        self.m().lock_depth = self.lock_depth.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn is_locked(&self) -> bool { self.lock_depth > 0 }

    #[inline]
    pub unsafe fn lock_depth(&self) -> i32 { self.lock_depth }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestExternalResource {
    pub base_external_string_resource: ExternalStringResource,
    pub base_lock_checker: LockChecker,
    pub data: Ptr<u16>,
    pub length: usize,
}

#[cfg(feature = "unittests")]
rt::derives!(TestExternalResource, base_external_string_resource: ExternalStringResource);

#[cfg(feature = "unittests")]
impl TestExternalResource {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.base_lock_checker.destroy();
        ExternalStringResource::destroy(self);
    }

    #[inline]
    pub unsafe fn new(data: Ptr<u16>, length: i32) -> Self {
        let mut this = Self {
            base_external_string_resource: ExternalStringResource::new(),
            base_lock_checker: LockChecker::new(),
            data,
            length: length as usize,
        };
        this.vptr = Ptr::new(rt::table!(TEST_EXTERNAL_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u16> {
        check!(self.base_lock_checker.is_locked(), c"IsLocked()");
        self.data
    }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }

    #[inline]
    pub unsafe fn is_cacheable(&self) -> bool { false }

    #[inline]
    pub unsafe fn lock(&self) { self.base_lock_checker.lock(); }

    #[inline]
    pub unsafe fn unlock(&self) { self.base_lock_checker.unlock(); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestExternalResourceVtable {
    pub destroy: unsafe fn(*mut TestExternalResource),
    pub delete: unsafe fn(*mut TestExternalResource),
    pub is_cacheable: unsafe fn(*const TestExternalResource) -> bool,
    pub unaccount: unsafe fn(*mut TestExternalResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const TestExternalResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const TestExternalResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut TestExternalResource),
    pub lock: unsafe fn(*const TestExternalResource),
    pub unlock: unsafe fn(*const TestExternalResource),
    pub data: unsafe fn(*const TestExternalResource) -> *const u16,
    pub length: unsafe fn(*const TestExternalResource) -> usize,
}

#[cfg(feature = "unittests")]
impl rt::Destroy for TestExternalResource {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestExternalResource) { TestExternalResource::destroy(&*this) }
}

#[cfg(feature = "unittests")]
pub static TEST_EXTERNAL_RESOURCE_VTABLE: rt::Const<(rt::VTable<TestExternalResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestExternalResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { (*p0).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { (*p0).lock() },
            unlock: |p0| unsafe { (*p0).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const u16 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestExternalOneByteResource {
    pub base_external_one_byte_string_resource: ExternalOneByteStringResource,
    pub base_lock_checker: LockChecker,
    pub data: Ptr<i8>,
    pub length: usize,
}

#[cfg(feature = "unittests")]
rt::derives!(TestExternalOneByteResource, base_external_one_byte_string_resource: ExternalOneByteStringResource);

#[cfg(feature = "unittests")]
impl TestExternalOneByteResource {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.base_lock_checker.destroy();
        ExternalOneByteStringResource::destroy(self);
    }

    #[inline]
    pub unsafe fn new(data: Ptr<i8>, length: usize) -> Self {
        let mut this = Self {
            base_external_one_byte_string_resource: ExternalOneByteStringResource::new(),
            base_lock_checker: LockChecker::new(),
            data,
            length,
        };
        this.vptr = Ptr::new(rt::table!(TEST_EXTERNAL_ONE_BYTE_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> {
        check!(self.base_lock_checker.is_locked(), c"IsLocked()");
        self.data
    }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }

    #[inline]
    pub unsafe fn is_cacheable(&self) -> bool { false }

    #[inline]
    pub unsafe fn lock(&self) { self.base_lock_checker.lock(); }

    #[inline]
    pub unsafe fn unlock(&self) { self.base_lock_checker.unlock(); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestExternalOneByteResourceVtable {
    pub destroy: unsafe fn(*mut TestExternalOneByteResource),
    pub delete: unsafe fn(*mut TestExternalOneByteResource),
    pub is_cacheable: unsafe fn(*const TestExternalOneByteResource) -> bool,
    pub unaccount: unsafe fn(*mut TestExternalOneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const TestExternalOneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const TestExternalOneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut TestExternalOneByteResource),
    pub lock: unsafe fn(*const TestExternalOneByteResource),
    pub unlock: unsafe fn(*const TestExternalOneByteResource),
    pub data: unsafe fn(*const TestExternalOneByteResource) -> *const i8,
    pub length: unsafe fn(*const TestExternalOneByteResource) -> usize,
}

#[cfg(feature = "unittests")]
impl rt::Destroy for TestExternalOneByteResource {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestExternalOneByteResource) { TestExternalOneByteResource::destroy(&*this) }
}

#[cfg(feature = "unittests")]
pub static TEST_EXTERNAL_ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<TestExternalOneByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestExternalOneByteResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { (*p0).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { (*p0).lock() },
            unlock: |p0| unsafe { (*p0).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const i8 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

/// A test string with all lengths of utf-8 encodings.
/// 3x ascii again.
pub static UNICODE_UTF8: rt::Const<[i8; 16]> =
    rt::Const::new([97, 98, 99, -61, -92, -30, -88, -96, -16, -97, -110, -87, 100, 101, 102, 0]);

pub static UNICODE_UCS2: rt::Const<[u16; 11]> =
    rt::Const::new([97, 98, 99, 228, 10784, 55357, 56489, 100, 101, 102, 0]);

#[cfg(feature = "unittests")]
pub unsafe fn new_external_two_byte_string_from_resource(
    isolate: Ptr<isolate::Isolate>,
    resource: Ptr<TestExternalResource>,
) -> Handle_2<String> {
    let factory = isolate.factory();
    // String creation accesses the resource.
    resource.lock();
    let uc16_string = factory.new_external_string_from_two_byte(resource.cast()).to_handle_checked();
    resource.unlock();
    uc16_string
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8StreamAsciiOnlyTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestUtf8StreamAsciiOnlyTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8StreamAsciiOnlyTest {
    pub unsafe fn test_body(&self) {
        let mut chunks: [Ptr<i8>; 4] = [c"abc".p(), c"def".p(), c"ghi".p(), Ptr::new(rt::EMPTY.as_ptr())];
        rt::scoped!(ChunkSource, chunk_source = ChunkSource::new::<i8, CharTraitsI8>(chunks.p().cast()));
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source.base.base.p(), StreamedSourceEncoding::UTF8)));
        // Read the data without dying.
        let mut c: u32 = 0;
        loop {
            c = stream.advance();
            if c == Utf16CharacterStream::END_OF_INPUT {
                break;
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Utf8StreamAsciiOnly".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 192)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 192), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 192), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestUtf8StreamAsciiOnlyTest>(TestFactoryImpl::<ScannerStreamsTestUtf8StreamAsciiOnlyTest>::new_scanner_streams_test_utf8_stream_ascii_only_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8StreamAsciiOnlyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_UTF8_STREAM_ASCII_ONLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8StreamAsciiOnlyTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8StreamAsciiOnlyTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8StreamAsciiOnlyTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8StreamAsciiOnlyTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8StreamAsciiOnlyTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8StreamAsciiOnlyTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestUtf8StreamAsciiOnlyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_STREAM_ASCII_ONLY_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8StreamAsciiOnlyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestUtf8StreamAsciiOnlyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest {
    pub unsafe fn test_body(&self) {
        let mut chunks: [Ptr<i8>; 2] = [c"\xef\xbf\xbf\xef\xbf\xbf".p(), Ptr::new(rt::EMPTY.as_ptr())];
        rt::scoped!(ChunkSource, chunk_source = ChunkSource::new::<i8, CharTraitsI8>(chunks.p().cast()));
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source.base.base.p(), StreamedSourceEncoding::UTF8)));
        // Read the correct character.
        let max = Utf16::MAX_NON_SURROGATE_CHAR_CODE as u16;
        let _cmp = max as u32 == stream.advance();
        rt::check!(_cmp, v8_fatal, c"max == static_cast<uint32_t>(stream->Advance())");
        let _cmp = max as u32 == stream.advance();
        rt::check!(_cmp, v8_fatal, c"max == static_cast<uint32_t>(stream->Advance())");
        let _cmp = Utf16CharacterStream::END_OF_INPUT == stream.advance();
        rt::check!(_cmp, v8_fatal, c"i::Utf16CharacterStream::kEndOfInput == stream->Advance()");
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_STREAM_MAX_NON_SURROGATE_CHAR_CODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_utf8_stream_max_non_surrogate_char_code_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_STREAM_MAX_NON_SURROGATE_CHAR_CODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Utf8StreamMaxNonSurrogateCharCode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 206)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 206), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest>(TestFactoryImpl::<ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest>::new_scanner_streams_test_utf8_stream_max_non_surrogate_char_code_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_UTF8_STREAM_MAX_NON_SURROGATE_CHAR_CODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest),
    pub setup:
        unsafe fn(*mut ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_STREAM_MAX_NON_SURROGATE_CHAR_CODE_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8StreamBOMTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestUtf8StreamBOMTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8StreamBOMTest {
    pub unsafe fn test_body(&self) {
        // Construct test string w/ UTF-8 BOM (byte order mark)
        let mut data: [i8; 3 + rt::len(UNICODE_UTF8.p())] =
            [-17, -69, -65, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        strncpy(data.p().cast::<i8>().add(3).raw(), UNICODE_UTF8.p().raw() as *const i8, rt::len(UNICODE_UTF8.p()));
        let mut chunks: [Ptr<i8>; 2] = [data.p().cast(), Ptr::new(b"\0\0".as_ptr() as *mut i8)];
        rt::scoped!(ChunkSource, chunk_source = ChunkSource::new::<i8, CharTraitsI8>(chunks.p().cast()));
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source.base.base.p(), StreamedSourceEncoding::UTF8)));
        // Read the data without tripping over the BOM.
        let mut i: usize = 0;
        while *UNICODE_UCS2.p().cast::<u16>().add(i) != 0 {
            let _cmp = *UNICODE_UCS2.p().cast::<u16>().add(i) as u32 == stream.advance();
            rt::check!(_cmp, v8_fatal, c"unicode_ucs2[i] == stream->Advance()");
            i = i.wrapping_add(1);
        }
        let _cmp = Utf16CharacterStream::END_OF_INPUT == stream.advance();
        rt::check!(_cmp, v8_fatal, c"v8::internal::Utf16CharacterStream::kEndOfInput == stream->Advance()");
        // Make sure seek works.
        stream.seek(0);
        let _cmp = UNICODE_UCS2.p()[0] as u32 == stream.advance();
        rt::check!(_cmp, v8_fatal, c"unicode_ucs2[0] == stream->Advance()");
        stream.seek(5);
        let _cmp = UNICODE_UCS2.p()[5] as u32 == stream.advance();
        rt::check!(_cmp, v8_fatal, c"unicode_ucs2[5] == stream->Advance()");
        // Try again, but make sure we have to seek 'backwards'.
        while Utf16CharacterStream::END_OF_INPUT != stream.advance() {
            // Do nothing. We merely advance the stream to the end of its input.
        }
        stream.seek(5);
        let _cmp = UNICODE_UCS2.p()[5] as u32 == stream.advance();
        rt::check!(_cmp, v8_fatal, c"unicode_ucs2[5] == stream->Advance()");
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_STREAM_BOM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_utf8_stream_bom_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_STREAM_BOM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Utf8StreamBOM".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 220)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 220), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 220), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestUtf8StreamBOMTest>(TestFactoryImpl::<ScannerStreamsTestUtf8StreamBOMTest>::new_scanner_streams_test_utf8_stream_bom_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8StreamBOMTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCANNER_STREAMS_TEST_UTF8_STREAM_BOM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8StreamBOMTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8StreamBOMTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8StreamBOMTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8StreamBOMTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8StreamBOMTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8StreamBOMTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestUtf8StreamBOMTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_STREAM_BOM_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8StreamBOMTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestUtf8StreamBOMTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8SplitBOMTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestUtf8SplitBOMTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8SplitBOMTest {
    pub unsafe fn test_body(&self) {
        // Construct chunks with a BOM split into two chunks.
        let mut partial_bom: [i8; 3] = [-17, -69, 0];
        let mut data: [i8; 1 + rt::len(UNICODE_UTF8.p())] = [-65, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        strncpy(data.p().cast::<i8>().add(1).raw(), UNICODE_UTF8.p().raw() as *const i8, rt::len(UNICODE_UTF8.p()));
        {
            let mut chunks: [Ptr<i8>; 3] =
                [partial_bom.p().cast(), data.p().cast(), Ptr::new(b"\0\0".as_ptr() as *mut i8)];
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::new::<i8, CharTraitsI8>(chunks.p().cast()));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source.base.base.p(), StreamedSourceEncoding::UTF8)));
            // Read the data without tripping over the BOM.
            let mut i: usize = 0;
            while *UNICODE_UCS2.p().cast::<u16>().add(i) != 0 {
                let _cmp = *UNICODE_UCS2.p().cast::<u16>().add(i) as u32 == stream.advance();
                rt::check!(_cmp, v8_fatal, c"unicode_ucs2[i] == stream->Advance()");
                i = i.wrapping_add(1);
            }
        }
        // And now with single-byte BOM chunks.
        let mut bom_byte_1: [i8; 2] = [-17, 0];
        let mut bom_byte_2: [i8; 2] = [-69, 0];
        let mut chunks: [Ptr<i8>; 4] =
            [bom_byte_1.p().cast(), bom_byte_2.p().cast(), data.p().cast(), Ptr::new(b"\0\0".as_ptr() as *mut i8)];
        rt::scoped!(ChunkSource, chunk_source = ChunkSource::new::<i8, CharTraitsI8>(chunks.p().cast()));
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source.base.base.p(), StreamedSourceEncoding::UTF8)));
        // Read the data without tripping over the BOM.
        let mut i: usize = 0;
        while *UNICODE_UCS2.p().cast::<u16>().add(i) != 0 {
            let _cmp = *UNICODE_UCS2.p().cast::<u16>().add(i) as u32 == stream.advance();
            rt::check!(_cmp, v8_fatal, c"unicode_ucs2[i] == stream->Advance()");
            i = i.wrapping_add(1);
        }
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_SPLIT_BOM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_utf8_split_bom_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_SPLIT_BOM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Utf8SplitBOM".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    252,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".p(),
                252,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".p(),
                252,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestUtf8SplitBOMTest>(
                    TestFactoryImpl::<ScannerStreamsTestUtf8SplitBOMTest>::new_scanner_streams_test_utf8_split_bom_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8SplitBOMTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCANNER_STREAMS_TEST_UTF8_SPLIT_BOM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8SplitBOMTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8SplitBOMTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8SplitBOMTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8SplitBOMTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8SplitBOMTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8SplitBOMTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestUtf8SplitBOMTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_SPLIT_BOM_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8SplitBOMTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestUtf8SplitBOMTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8SplitMultiBOMTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestUtf8SplitMultiBOMTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8SplitMultiBOMTest {
    pub unsafe fn test_body(&self) {
        // Construct chunks with a split BOM followed by another split BOM.
        let mut chunks: [Ptr<i8>; 4] =
            [c"\xef\xbb".p(), c"\xbf\xef\xbb".p(), c"\xbf".p(), Ptr::new(rt::EMPTY.as_ptr())];
        rt::scoped!(ChunkSource, chunk_source = ChunkSource::new::<i8, CharTraitsI8>(chunks.p().cast()));
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source.base.base.p(), StreamedSourceEncoding::UTF8)));
        // Read the data, ensuring we get exactly one of the two BOMs back.
        check_eq_4!(0xFEFF, stream.advance(), c"0xFEFF == stream->Advance()");
        let _cmp = Utf16CharacterStream::END_OF_INPUT == stream.advance();
        rt::check!(_cmp, v8_fatal, c"i::Utf16CharacterStream::kEndOfInput == stream->Advance()");
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_SPLIT_MULTI_BOM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_utf8_split_multi_bom_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_SPLIT_MULTI_BOM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Utf8SplitMultiBOM".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 288)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 288), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 288), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestUtf8SplitMultiBOMTest>(TestFactoryImpl::<ScannerStreamsTestUtf8SplitMultiBOMTest>::new_scanner_streams_test_utf8_split_multi_bom_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8SplitMultiBOMTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_UTF8_SPLIT_MULTI_BOM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8SplitMultiBOMTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8SplitMultiBOMTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8SplitMultiBOMTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8SplitMultiBOMTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8SplitMultiBOMTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8SplitMultiBOMTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestUtf8SplitMultiBOMTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_SPLIT_MULTI_BOM_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8SplitMultiBOMTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestUtf8SplitMultiBOMTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8AdvanceUntilTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestUtf8AdvanceUntilTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8AdvanceUntilTest {
    pub unsafe fn test_body(&self) {
        // Test utf-8 advancing until a certain char.

        let line_term = b'\n' as i8;
        let len: usize = rt::len(UNICODE_UTF8.p());
        rt::local!(data, [i8; 17]);
        strncpy(data.raw() as *mut i8, UNICODE_UTF8.p().raw() as *const i8, len);
        data.m()[15] = line_term;
        data.m()[16] = 0;
        let mut chunks: [Ptr<i8>; 2] = [data.cast(), Ptr::new(b"\0\0".as_ptr() as *mut i8)];
        rt::scoped!(ChunkSource, chunk_source = ChunkSource::new::<i8, CharTraitsI8>(chunks.p().cast()));
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source.base.base.p(), StreamedSourceEncoding::UTF8)));
        let res = stream.advance_until(ScannerStreamsTestUtf8AdvanceUntilTestTestBodyClosure { _empty: 0 }) as i32;
        let _cmp = line_term as i32 == res;
        rt::check!(_cmp, v8_fatal, c"line_term == res");
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_utf8_advance_until_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Utf8AdvanceUntil".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 301)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 301), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 301), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestUtf8AdvanceUntilTest>(TestFactoryImpl::<ScannerStreamsTestUtf8AdvanceUntilTest>::new_scanner_streams_test_utf8_advance_until_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8AdvanceUntilTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl ScannerStreamsTestUtf8AdvanceUntilTestTestBodyClosure {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, c0_: i32) -> bool { is_line_terminator(c0_ as u32) }
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8AdvanceUntilTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8AdvanceUntilTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8AdvanceUntilTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestUtf8AdvanceUntilTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestAdvanceMatchAdvanceUntilTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestAdvanceMatchAdvanceUntilTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestAdvanceMatchAdvanceUntilTest {
    pub unsafe fn test_body(&self) {
        // Test if single advance and advanceUntil behave the same

        let mut data: [i8; 5] = [b'a' as i8, b'b' as i8, b'\n' as i8, b'c' as i8, 0];
        let mut chunks: [Ptr<i8>; 2] = [data.p().cast(), Ptr::new(b"\0\0".as_ptr() as *mut i8)];
        rt::scoped!(ChunkSource, chunk_source_a = ChunkSource::new::<i8, CharTraitsI8>(chunks.p().cast()));
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream_advance = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source_a.base.base.p(), StreamedSourceEncoding::UTF8)));
        rt::scoped!(ChunkSource, chunk_source_au = ChunkSource::new::<i8, CharTraitsI8>(chunks.p().cast()));
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream_advance_until = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source_au.base.base.p(), StreamedSourceEncoding::UTF8)));
        let mut au_c0_ = stream_advance_until
            .advance_until(ScannerStreamsTestAdvanceMatchAdvanceUntilTestTestBodyClosure { _empty: 0 })
            as i32;
        let mut a_c0_ = b'0' as i32;
        while !is_line_terminator(a_c0_ as u32) {
            a_c0_ = stream_advance.advance() as i32;
        }
        // Check both advances methods have the same output
        check_eq!(a_c0_, au_c0_, c"a_c0_ == au_c0_");
        // Check if both set the cursor to the correct position by advancing both
        // streams by one character.
        a_c0_ = stream_advance.advance() as i32;
        au_c0_ = stream_advance_until.advance() as i32;
        check_eq!(a_c0_, au_c0_, c"a_c0_ == au_c0_");
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_ADVANCE_MATCH_ADVANCE_UNTIL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_advance_match_advance_until_test_test_info() {
    *SCANNER_STREAMS_TEST_ADVANCE_MATCH_ADVANCE_UNTIL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"AdvanceMatchAdvanceUntil".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 324)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 324), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 324), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestAdvanceMatchAdvanceUntilTest>(TestFactoryImpl::<ScannerStreamsTestAdvanceMatchAdvanceUntilTest>::new_scanner_streams_test_advance_match_advance_until_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestAdvanceMatchAdvanceUntilTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl ScannerStreamsTestAdvanceMatchAdvanceUntilTestTestBodyClosure {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, c0_: i32) -> bool { is_line_terminator(c0_ as u32) }
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestAdvanceMatchAdvanceUntilTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_ADVANCE_MATCH_ADVANCE_UNTIL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestAdvanceMatchAdvanceUntilTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestAdvanceMatchAdvanceUntilTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestAdvanceMatchAdvanceUntilTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestAdvanceMatchAdvanceUntilTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestAdvanceMatchAdvanceUntilTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestAdvanceMatchAdvanceUntilTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestAdvanceMatchAdvanceUntilTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_ADVANCE_MATCH_ADVANCE_UNTIL_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestAdvanceMatchAdvanceUntilTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestAdvanceMatchAdvanceUntilTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest {
    pub unsafe fn test_body(&self) {
        // Test utf-8 advancing until a certain char, crossing chunk boundaries.

        // Split the test string at each byte and pass it to the stream. This way,
        // we'll have a split at each possible boundary.
        let len: usize = 15;
        rt::local!(buffer, [i8; rt::len(UNICODE_UTF8.p()) + 4]);
        for i in 1..len {
            // Copy source string into buffer, splitting it at i.
            // Then add three chunks, 0..i-1, i..strlen-1, empty.
            rt::memcpy(buffer.cast::<rt::c_void>(), UNICODE_UTF8.p().cast::<rt::c_void>(), i);
            rt::memcpy(
                buffer.cast::<i8>().add(i).add(1).cast::<rt::c_void>(),
                UNICODE_UTF8.p().cast::<i8>().add(i).cast::<rt::c_void>(),
                len.wrapping_sub(i),
            );
            *buffer.cast::<i8>().add(i).m() = 0;
            *buffer.cast::<i8>().add(len.wrapping_add(1)).m() = b'\n' as i8;
            *buffer.cast::<i8>().add(len.wrapping_add(2)).m() = 0;
            *buffer.cast::<i8>().add(len.wrapping_add(3)).m() = 0;
            let mut chunks: [Ptr<i8>; 3] =
                [buffer.cast(), buffer.cast::<i8>().add(i).add(1), buffer.cast::<i8>().add(len).add(2)];
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::new::<i8, CharTraitsI8>(chunks.p().cast()));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source.base.base.p(), StreamedSourceEncoding::UTF8)));
            let res = stream
                .advance_until(ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTestTestBodyClosure { _empty: 0 })
                as i32;
            let _cmp = *buffer.cast::<i8>().add(len.wrapping_add(1)) as i32 == res;
            rt::check!(_cmp, v8_fatal, c"buffer[len + 1] == res");
        }
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_OVER_CHUNK_BOUNDARIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_utf8_advance_until_over_chunk_boundaries_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_OVER_CHUNK_BOUNDARIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Utf8AdvanceUntilOverChunkBoundaries".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 361)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 361), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 361), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest>(TestFactoryImpl::<ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest>::new_scanner_streams_test_utf8_advance_until_over_chunk_boundaries_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTestTestBodyClosure {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTestTestBodyClosure {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, c0_: i32) -> bool { is_line_terminator(c0_ as u32) }
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_OVER_CHUNK_BOUNDARIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest),
    pub setup:
        unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_OVER_CHUNK_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8ChunkBoundariesTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestUtf8ChunkBoundariesTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8ChunkBoundariesTest {
    pub unsafe fn test_body(&self) {
        // Test utf-8 parsing at chunk boundaries.

        // Split the test string at each byte and pass it to the stream. This way,
        // we'll have a split at each possible boundary.
        let len: usize = 15;
        rt::local!(buffer, [i8; rt::len(UNICODE_UTF8.p()) + 3]);
        for i in 1..len {
            // Copy source string into buffer, splitting it at i.
            // Then add three chunks, 0..i-1, i..strlen-1, empty.
            rt::memcpy(buffer.cast::<rt::c_void>(), UNICODE_UTF8.p().cast::<rt::c_void>(), i);
            rt::memcpy(
                buffer.cast::<i8>().add(i).add(1).cast::<rt::c_void>(),
                UNICODE_UTF8.p().cast::<i8>().add(i).cast::<rt::c_void>(),
                len.wrapping_sub(i),
            );
            *buffer.cast::<i8>().add(i).m() = 0;
            *buffer.cast::<i8>().add(len.wrapping_add(1)).m() = 0;
            *buffer.cast::<i8>().add(len.wrapping_add(2)).m() = 0;
            let mut chunks: [Ptr<i8>; 3] =
                [buffer.cast(), buffer.cast::<i8>().add(i).add(1), buffer.cast::<i8>().add(len).add(2)];
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::new::<i8, CharTraitsI8>(chunks.p().cast()));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source.base.base.p(), StreamedSourceEncoding::UTF8)));
            let mut j: usize = 0;
            while *UNICODE_UCS2.p().cast::<u16>().add(j) != 0 {
                let _cmp = *UNICODE_UCS2.p().cast::<u16>().add(j) as u32 == stream.advance();
                rt::check!(_cmp, v8_fatal, c"unicode_ucs2[j] == stream->Advance()");
                j = j.wrapping_add(1);
            }
            let _cmp = Utf16CharacterStream::END_OF_INPUT == stream.advance();
            rt::check!(_cmp, v8_fatal, c"v8::internal::Utf16CharacterStream::kEndOfInput == stream->Advance()");
        }
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_CHUNK_BOUNDARIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_utf8_chunk_boundaries_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_CHUNK_BOUNDARIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Utf8ChunkBoundaries".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 390)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 390), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 390), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestUtf8ChunkBoundariesTest>(TestFactoryImpl::<ScannerStreamsTestUtf8ChunkBoundariesTest>::new_scanner_streams_test_utf8_chunk_boundaries_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8ChunkBoundariesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_UTF8_CHUNK_BOUNDARIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8ChunkBoundariesTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8ChunkBoundariesTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8ChunkBoundariesTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8ChunkBoundariesTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8ChunkBoundariesTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8ChunkBoundariesTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestUtf8ChunkBoundariesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_CHUNK_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8ChunkBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestUtf8ChunkBoundariesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8SingleByteChunksTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestUtf8SingleByteChunksTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8SingleByteChunksTest {
    pub unsafe fn test_body(&self) {
        // Have each byte as a single-byte chunk.
        let len: usize = 15;
        rt::local!(buffer, [i8; rt::len(UNICODE_UTF8.p()) + 4]);
        for i in 1..len.wrapping_sub(1) {
            // Copy source string into buffer, make a single-byte chunk at i.
            rt::memcpy(buffer.cast::<rt::c_void>(), UNICODE_UTF8.p().cast::<rt::c_void>(), i);
            rt::memcpy(
                buffer.cast::<i8>().add(i).add(3).cast::<rt::c_void>(),
                UNICODE_UTF8.p().cast::<i8>().add(i).add(1).cast::<rt::c_void>(),
                len.wrapping_sub(i).wrapping_sub(1),
            );
            *buffer.cast::<i8>().add(i).m() = 0;
            *buffer.cast::<i8>().add(i + 1).m() = *UNICODE_UTF8.p().cast::<i8>().add(i);
            *buffer.cast::<i8>().add(i.wrapping_add(2)).m() = 0;
            *buffer.cast::<i8>().add(len.wrapping_add(2)).m() = 0;
            *buffer.cast::<i8>().add(len.wrapping_add(3)).m() = 0;
            let mut chunks: [Ptr<i8>; 4] = [
                buffer.cast(),
                buffer.cast::<i8>().add(i).add(1),
                buffer.cast::<i8>().add(i).add(3),
                buffer.cast::<i8>().add(len).add(3),
            ];
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::new::<i8, CharTraitsI8>(chunks.p().cast()));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source.base.base.p(), StreamedSourceEncoding::UTF8)));
            let mut j: usize = 0;
            while *UNICODE_UCS2.p().cast::<u16>().add(j) != 0 {
                let _cmp = *UNICODE_UCS2.p().cast::<u16>().add(j) as u32 == stream.advance();
                rt::check!(_cmp, v8_fatal, c"unicode_ucs2[j] == stream->Advance()");
                j = j.wrapping_add(1);
            }
            let _cmp = Utf16CharacterStream::END_OF_INPUT == stream.advance();
            rt::check!(_cmp, v8_fatal, c"v8::internal::Utf16CharacterStream::kEndOfInput == stream->Advance()");
        }
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_SINGLE_BYTE_CHUNKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_utf8_single_byte_chunks_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_SINGLE_BYTE_CHUNKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Utf8SingleByteChunks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 420)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 420), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 420), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestUtf8SingleByteChunksTest>(TestFactoryImpl::<ScannerStreamsTestUtf8SingleByteChunksTest>::new_scanner_streams_test_utf8_single_byte_chunks_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestUtf8SingleByteChunksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_UTF8_SINGLE_BYTE_CHUNKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8SingleByteChunksTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8SingleByteChunksTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8SingleByteChunksTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8SingleByteChunksTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8SingleByteChunksTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8SingleByteChunksTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestUtf8SingleByteChunksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_UTF8_SINGLE_BYTE_CHUNKS_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8SingleByteChunksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestUtf8SingleByteChunksTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

macro_rules! check_equ {
    ($v1:expr, $v2:expr, $text:literal) => {
        let _cmp = $v1 == $v2;
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_equ;

#[cfg(feature = "unittests")]
pub unsafe fn test_character_stream(
    reference: Ptr<i8>,
    stream: Ptr<Utf16CharacterStream>,
    length: u32,
    start: u32,
    end: u32,
) {
    // Read streams one char at a time
    let mut i = start;
    while i < end {
        check_equ!(i as i32, stream.pos() as i32, c"static_cast<int>(i) == static_cast<int>(stream->pos())");
        check_equ!(
            *reference.offset(i as isize) as i32,
            stream.advance() as i32,
            c"static_cast<int>(reference[i]) == static_cast<int>(stream->Advance())"
        );
        i += 1;
    }
    check_equ!(end as i32, stream.pos() as i32, c"static_cast<int>(end) == static_cast<int>(stream->pos())");
    check_equ!(
        Utf16CharacterStream::END_OF_INPUT,
        stream.advance(),
        c"static_cast<int>(i::Utf16CharacterStream::kEndOfInput) == static_cast<int>(stream->Advance())"
    );
    check_equ!(
        end.wrapping_add(1) as i32,
        stream.pos() as i32,
        c"static_cast<int>(end + 1) == static_cast<int>(stream->pos())"
    );
    stream.back();
    // Pushback, re-read, pushback again.
    while i > end / 4 {
        let c0 = *reference.offset((i - 1) as isize) as i32;
        check_equ!(i as i32, stream.pos() as i32, c"static_cast<int>(i) == static_cast<int>(stream->pos())");
        stream.back();
        i -= 1;
        check_equ!(i as i32, stream.pos() as i32, c"static_cast<int>(i) == static_cast<int>(stream->pos())");
        let c1 = stream.advance() as i32;
        i = i.wrapping_add(1);
        check_equ!(i as i32, stream.pos() as i32, c"static_cast<int>(i) == static_cast<int>(stream->pos())");
        check_eq!(c0, c1, c"c0 == c1");
        stream.back();
        i = i.wrapping_sub(1);
        check_equ!(i as i32, stream.pos() as i32, c"static_cast<int>(i) == static_cast<int>(stream->pos())");
    }
    // Seek + read streams one char at a time.
    let halfway = end / 2;
    stream.seek(stream.pos().wrapping_add(halfway as usize).wrapping_sub(i as usize));
    i = halfway;
    while i < end {
        check_equ!(i as i32, stream.pos() as i32, c"static_cast<int>(i) == static_cast<int>(stream->pos())");
        check_equ!(
            *reference.offset(i as isize) as i32,
            stream.advance() as i32,
            c"static_cast<int>(reference[i]) == static_cast<int>(stream->Advance())"
        );
        i += 1;
    }
    check_equ!(i as i32, stream.pos() as i32, c"static_cast<int>(i) == static_cast<int>(stream->pos())");
    check!(Scanner::is_invalid(stream.advance()), c"i::Scanner::IsInvalid(stream->Advance())");
    // Seek back, then seek beyond end of stream.
    stream.seek(start as usize);
    if start < length {
        check_equ!(
            stream.advance() as i32,
            *reference.offset(start as isize) as i32,
            c"static_cast<int>(stream->Advance()) == static_cast<int>(reference[start])"
        );
    } else {
        check!(Scanner::is_invalid(stream.advance()), c"i::Scanner::IsInvalid(stream->Advance())");
    }
    stream.seek(length.wrapping_add(5) as usize);
    check!(Scanner::is_invalid(stream.advance()), c"i::Scanner::IsInvalid(stream->Advance())");
}

#[cfg(feature = "unittests")]
pub unsafe fn test_clone_character_stream(reference: Ptr<i8>, stream: Ptr<Utf16CharacterStream>, length: u32) {
    // Test original stream through to the end.
    test_character_stream(reference, stream, length, 0, length);
    // Clone the stream after it completes.
    rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, clone = (*stream).clone());
    // Test that the clone through to the end.
    test_character_stream(reference, clone.get(), length, 0, length);
    // Rewind original stream to a third.
    stream.seek((length / 3) as usize);
    // Rewind clone stream to two thirds.
    clone.seek((2u32.wrapping_mul(length) / 3) as usize);
    // Test seeking clone didn't affect original stream.
    test_character_stream(reference, stream, length, length / 3, length);
    // Test seeking original stream didn't affect clone.
    test_character_stream(reference, clone.get(), length, 2u32.wrapping_mul(length) / 3, length);
}

#[cfg(feature = "unittests")]
pub unsafe fn test_character_streams(one_byte_source: Ptr<i8>, length: u32, start: u32, mut end: u32) {
    if end == 0 {
        end = length;
    }
    let isolate = Isolate::get_current().cast::<isolate::Isolate>();
    let factory = isolate.factory();
    // 2-byte external string
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>,
        uc16_buffer = UniquePtrArray::<DefaultDeleteArray<[u16; 0]>, u16>::with_ptr(
            rt::operator_new_array(rt::array_size::<u16>(length as usize, 0)).cast()
        )
    );
    let two_byte_vector = Vector::with_data(uc16_buffer.get(), length as i32 as usize);
    {
        for i in 0..length {
            *uc16_buffer.index(i as usize).m() = *one_byte_source.offset(i as isize) as u16;
        }
        rt::scoped!(TestExternalResource, resource = TestExternalResource::new(uc16_buffer.get(), length as i32));
        let uc16_string = new_external_two_byte_string_from_resource(isolate, resource.p());
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, uc16_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_with_start_pos(isolate, uc16_string, start as i32, end as i32)));
        test_character_stream(one_byte_source, uc16_stream.get(), length, start, end);
        // This avoids the GC from trying to free a stack allocated resource.
        if is_external_string_heap_object(uc16_string.deref().base) {
            cast::<ExternalString, String, _, Handle_2<ExternalString>>(uc16_string)
                .release_resource_for_testing(isolate);
        }
    }
    // 1-byte external string
    let one_byte_vector = one_byte_vector_with_length(one_byte_source, length as i32 as usize);
    let one_byte_string = factory.new_string_from_one_byte(one_byte_vector, AllocationType::Young).to_handle_checked();
    {
        rt::scoped!(
            TestExternalOneByteResource,
            one_byte_resource = TestExternalOneByteResource::new(one_byte_source, length as usize)
        );
        let ext_one_byte_string =
            factory.new_external_string_from_one_byte(one_byte_resource.p().cast()).to_handle_checked();
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, one_byte_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_with_start_pos(isolate, ext_one_byte_string, start as i32, end as i32)));
        test_character_stream(one_byte_source, one_byte_stream.get(), length, start, end);
        // This avoids the GC from trying to free a stack allocated resource.
        if is_external_string_heap_object(ext_one_byte_string.deref().base) {
            cast::<ExternalString, String, _, Handle_2<ExternalString>>(ext_one_byte_string)
                .release_resource_for_testing(isolate);
        }
    }
    // 1-byte generic i::String
    {
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_with_start_pos(isolate, one_byte_string, start as i32, end as i32)));
        test_character_stream(one_byte_source, string_stream.get(), length, start, end);
    }
    // 2-byte generic i::String
    {
        let two_byte_string =
            factory.new_string_from_two_byte(two_byte_vector, AllocationType::Young).to_handle_checked();
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_with_start_pos(isolate, two_byte_string, start as i32, end as i32)));
        test_character_stream(one_byte_source, two_byte_string_stream.get(), length, start, end);
    }
    // Streaming has no notion of start/end, so let's skip streaming tests for
    // these cases.
    if start != 0 || end != length {
        return;
    }
    // 1-byte streaming stream, single + many chunks.
    {
        let data = one_byte_vector.begin();
        let data_end = one_byte_vector.end();
        rt::scoped!(
            ChunkSource,
            single_chunk = ChunkSource::with_data(data, 1, rt::ptr_diff(data_end, data) as usize, false)
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, one_byte_streaming_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(single_chunk.base.base.p(), StreamedSourceEncoding::ONE_BYTE)));
        test_character_stream(one_byte_source, one_byte_streaming_stream.get(), length, start, end);
        rt::scoped!(
            ChunkSource,
            many_chunks = ChunkSource::with_data(data, 1, rt::ptr_diff(data_end, data) as usize, true)
        );
        one_byte_streaming_stream.reset::<(), (), (), ()>(ScannerStream::for_external_source_stream_base(
            many_chunks.base.base.p(),
            StreamedSourceEncoding::ONE_BYTE,
        ));
        test_character_stream(one_byte_source, one_byte_streaming_stream.get(), length, start, end);
    }
    // UTF-8 streaming stream, single + many chunks.
    {
        let data = one_byte_vector.begin();
        let data_end = one_byte_vector.end();
        rt::scoped!(
            ChunkSource,
            chunks = ChunkSource::with_data(data, 1, rt::ptr_diff(data_end, data) as usize, false)
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, utf8_streaming_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunks.base.base.p(), StreamedSourceEncoding::UTF8)));
        test_character_stream(one_byte_source, utf8_streaming_stream.get(), length, start, end);
        rt::scoped!(
            ChunkSource,
            many_chunks = ChunkSource::with_data(data, 1, rt::ptr_diff(data_end, data) as usize, true)
        );
        utf8_streaming_stream.reset::<(), (), (), ()>(ScannerStream::for_external_source_stream_base(
            many_chunks.base.base.p(),
            StreamedSourceEncoding::UTF8,
        ));
        test_character_stream(one_byte_source, utf8_streaming_stream.get(), length, start, end);
    }
    // 2-byte streaming stream, single + many chunks.
    {
        let data = two_byte_vector.begin().cast::<u8>();
        let data_end = two_byte_vector.end().cast::<u8>();
        rt::scoped!(
            ChunkSource,
            chunks = ChunkSource::with_data(data, 2, rt::ptr_diff(data_end, data) as usize, false)
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_streaming_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunks.base.base.p(), StreamedSourceEncoding::TWO_BYTE)));
        test_character_stream(one_byte_source, two_byte_streaming_stream.get(), length, start, end);
        rt::scoped!(
            ChunkSource,
            many_chunks = ChunkSource::with_data(data, 2, rt::ptr_diff(data_end, data) as usize, true)
        );
        two_byte_streaming_stream.reset::<(), (), (), ()>(ScannerStream::for_external_source_stream_base(
            many_chunks.base.base.p(),
            StreamedSourceEncoding::TWO_BYTE,
        ));
        test_character_stream(one_byte_source, two_byte_streaming_stream.get(), length, start, end);
    }
    // Flexible UTF-16 streaming stream: pure 1-byte chunks
    {
        let data = one_byte_vector.begin();
        let data_end = one_byte_vector.end();
        rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, chunks = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
        chunks.push_back(Ptr::to(&mut FlexibleExternalSourceStreamChunk::new(
            data,
            0,
            rt::ptr_diff(data_end, data) as usize,
            ChunkEncoding::OneByte,
        )));
        rt::scoped!(
            FlexibleChunkSource,
            single_chunk =
                FlexibleChunkSource::new(Ptr::to(&mut rt::scoped(vector::new_copy_vector_2::<28>(chunks.p())).0))
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(single_chunk.base.base.p(), StreamedSourceEncoding::FLEXIBLE_UTF16)));
        test_character_stream(one_byte_source, stream.get(), length, start, end);
        rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, many_chunks_vec = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
        let mut chunk_size: usize = 1;
        let mut i: usize = 0;
        while i < length as usize {
            let len = chunk_size.min((length as usize).wrapping_sub(i));
            many_chunks_vec.push_back(Ptr::to(&mut FlexibleExternalSourceStreamChunk::new(
                data.add(i),
                i,
                len,
                ChunkEncoding::OneByte,
            )));
            i = i.wrapping_add(chunk_size);
            chunk_size = chunk_size.wrapping_add(1);
        }
        rt::scoped!(
            FlexibleChunkSource,
            many_chunks = FlexibleChunkSource::new(Ptr::to(
                &mut rt::scoped(vector::new_copy_vector_2::<28>(many_chunks_vec.p())).0
            ))
        );
        stream.reset::<(), (), (), ()>(ScannerStream::for_external_source_stream_base(
            many_chunks.base.base.p(),
            StreamedSourceEncoding::FLEXIBLE_UTF16,
        ));
        test_character_stream(one_byte_source, stream.get(), length, start, end);
    }
    // Flexible UTF-16 streaming stream: pure 2-byte chunks
    {
        rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, chunks = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
        chunks.push_back(Ptr::to(&mut FlexibleExternalSourceStreamChunk::new(
            two_byte_vector.begin().cast(),
            0,
            length as usize,
            ChunkEncoding::TwoByte,
        )));
        rt::scoped!(
            FlexibleChunkSource,
            single_chunk =
                FlexibleChunkSource::new(Ptr::to(&mut rt::scoped(vector::new_copy_vector_2::<28>(chunks.p())).0))
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(single_chunk.base.base.p(), StreamedSourceEncoding::FLEXIBLE_UTF16)));
        test_character_stream(one_byte_source, stream.get(), length, start, end);
    }
    // Flexible UTF-16 streaming stream: alternating mixed chunks
    rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, chunks = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
    let mut i: usize = 0;
    while i < length as usize {
        let chunk_len = (length as usize).wrapping_sub(i).min(2);
        let encoding: ChunkEncoding = if i % 4 == 0 { ChunkEncoding::OneByte } else { ChunkEncoding::TwoByte };
        let chunk_data: Ptr<u8> = if matches!(encoding, ChunkEncoding::OneByte) {
            one_byte_vector.begin().add(i)
        } else {
            two_byte_vector.begin().add(i).cast()
        };
        chunks.push_back(Ptr::to(&mut FlexibleExternalSourceStreamChunk::new(chunk_data, i, chunk_len, encoding)));
        i = i.wrapping_add(chunk_len);
    }
    rt::scoped!(
        FlexibleChunkSource,
        mixed_chunks =
            FlexibleChunkSource::new(Ptr::to(&mut rt::scoped(vector::new_copy_vector_2::<28>(chunks.p())).0))
    );
    rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(mixed_chunks.base.base.p(), StreamedSourceEncoding::FLEXIBLE_UTF16)));
    test_character_stream(one_byte_source, stream.get(), length, start, end);
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestCharacterStreamsTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestCharacterStreamsTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestCharacterStreamsTest {
    pub unsafe fn test_body(&self) {
        let _handles = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        test_character_streams(c"abcdefghi".p(), 9, 0, 0);
        test_character_streams(Ptr::new(b"abc\0\n\r\x7f\0".as_ptr() as *mut i8), 7, 0, 0);
        test_character_streams(Ptr::new(b"\0\0".as_ptr() as *mut i8), 1, 0, 0);
        test_character_streams(Ptr::new(rt::EMPTY.as_ptr()), 0, 0, 0);
        // 4k large buffer.
        rt::local!(buffer, [i8; 4097]);
        let mut i: u32 = 0;
        while (i as usize) < rt::len(buffer) {
            *buffer.cast::<i8>().offset(i as isize).m() = (i & 0x7F) as i8;
            i += 1;
        }
        buffer.m()[rt::len(buffer) - 1] = 0;
        test_character_streams(buffer.cast(), (rt::len(buffer) - 1) as u32, 0, 0);
        test_character_streams(buffer.cast(), (rt::len(buffer) - 1) as u32, 576, 3298);
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_CHARACTER_STREAMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_character_streams_test_test_info() {
    *SCANNER_STREAMS_TEST_CHARACTER_STREAMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CharacterStreams".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 728)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 728), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 728), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestCharacterStreamsTest>(TestFactoryImpl::<ScannerStreamsTestCharacterStreamsTest>::new_scanner_streams_test_character_streams_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestCharacterStreamsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_CHARACTER_STREAMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestCharacterStreamsTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestCharacterStreamsTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestCharacterStreamsTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestCharacterStreamsTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestCharacterStreamsTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestCharacterStreamsTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestCharacterStreamsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_CHARACTER_STREAMS_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestCharacterStreamsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestCharacterStreamsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Regression test for crbug.com/651333. Read invalid utf-8.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress651333Test {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestRegress651333Test, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestRegress651333Test {
    pub unsafe fn test_body(&self) {
        // Run the test for all sub-strings 0..N of bytes, to make sure we hit the
        // error condition in and at chunk boundaries.
        let mut len: usize = 0;
        while len < rt::len(TEST_BODY_BYTES.p()) {
            {
                // Read len bytes from bytes, and compare against the expected unicode
                // characters. Expect BAD_CHAR ( == Unicode replacement char == code point
                // 65533) instead of the incorrectly coded Latin1 char.
                rt::scoped!(ChunkSource, chunks = ChunkSource::with_data(TEST_BODY_BYTES.p().cast(), 1, len, false));
                rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunks.base.base.p(), StreamedSourceEncoding::UTF8)));
                for i in 0..len {
                    let _cmp = *TEST_BODY_UNICODE.p().cast::<u16>().add(i) as u32 == stream.advance();
                    rt::check!(_cmp, v8_fatal, c"unicode[i] == stream->Advance()");
                }
                let _cmp = Utf16CharacterStream::END_OF_INPUT == stream.advance();
                rt::check!(_cmp, v8_fatal, c"i::Utf16CharacterStream::kEndOfInput == stream->Advance()");
            }
            len += 1;
        }
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_REGRESS651333_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_regress651333_test_test_info() {
    *SCANNER_STREAMS_TEST_REGRESS651333_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regress651333".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    749,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".p(),
                749,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".p(),
                749,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestRegress651333Test>(
                    TestFactoryImpl::<ScannerStreamsTestRegress651333Test>::new_scanner_streams_test_regress651333_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

/// Anad, with n == n-with-tilde.
pub static TEST_BODY_BYTES: rt::Const<[u8; 5]> = rt::Const::new([65, 241, 97, 100, 0]);

pub static TEST_BODY_UNICODE: rt::Const<[u16; 4]> = rt::Const::new([65, 65533, 97, 100]);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestRegress651333Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCANNER_STREAMS_TEST_REGRESS651333_TEST_VTABLE));
        // Regression test for crbug.com/651333. Read invalid utf-8.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress651333TestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestRegress651333Test),
    pub delete: unsafe fn(*mut ScannerStreamsTestRegress651333Test),
    pub set_up: unsafe fn(*mut ScannerStreamsTestRegress651333Test),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestRegress651333Test),
    pub test_body: unsafe fn(*mut ScannerStreamsTestRegress651333Test),
    pub setup: unsafe fn(*mut ScannerStreamsTestRegress651333Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_REGRESS651333_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestRegress651333TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestRegress651333TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
pub unsafe fn test_chunk_stream_against_reference(cases: Ptr<Ptr<i8>>, unicode_expected: Ptr<VectorU16Vector>) {
    let mut c: usize = 0;
    while c < unicode_expected.size() {
        {
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_str(*cases.add(c)));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source.base.base.p(), StreamedSourceEncoding::UTF8)));
            let mut i: usize = 0;
            while i < unicode_expected.index(c).size() {
                let _cmp = *unicode_expected.index(c).index(i) as u32 == stream.advance();
                rt::check!(_cmp, v8_fatal, c"unicode_expected[c][i] == stream->Advance()");
                i += 1;
            }
            let _cmp = Utf16CharacterStream::END_OF_INPUT == stream.advance();
            rt::check!(_cmp, v8_fatal, c"i::Utf16CharacterStream::kEndOfInput == stream->Advance()");
            stream.seek(0);
            let mut i: usize = 0;
            while i < unicode_expected.index(c).size() {
                let _cmp = *unicode_expected.index(c).index(i) as u32 == stream.advance();
                rt::check!(_cmp, v8_fatal, c"unicode_expected[c][i] == stream->Advance()");
                i += 1;
            }
            let _cmp = Utf16CharacterStream::END_OF_INPUT == stream.advance();
            rt::check!(_cmp, v8_fatal, c"i::Utf16CharacterStream::kEndOfInput == stream->Advance()");
        }
        c += 1;
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress6377Test {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestRegress6377Test, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestRegress6377Test {
    pub unsafe fn test_body(&self) {
        // first chunk - start of 4-byte seq
        // second chunk - end of 4-byte seq
        // first chunk - start of 3-byte seq
        // second chunk - one-byte end of 3-byte seq
        // first chunk - start of 2-byte seq
        // second chunk - end of 2-byte seq
        // first chunk - start of 4-byte seq
        // second chunk - one-byte end of 4-byte seq
        // and an 'a' + start of 2-byte seq
        let mut cases: [Ptr<i8>; 4] = [
            /* and an 'a' */ Ptr::new(b"\xf0\x90\0\x80\x80a\0\0".as_ptr() as *mut i8),
            /* and an 'a' */ Ptr::new(b"\xe0\xbf\0\xbfa\0\0".as_ptr() as *mut i8),
            /* and an 'a' */ Ptr::new(b"\xc3\0\xbfa\0\0".as_ptr() as *mut i8),
            /* third chunk - end of 2-byte seq */
            Ptr::new(b"\xf0\x90\x80\0\x80a\xc3\0\xbf\0\0".as_ptr() as *mut i8),
        ];
        rt::scoped!(
            VectorU16Vector,
            unicode_expected = VectorU16Vector::from_initializer_list_initializer_list(initializer_list::<
                vector<u16, allocator<u16>>,
            >::of(
                &rt::scoped([
                    vector::from_initializer_list(initializer_list::<u16>::of(&[0xD800, 0xDC00, 97])),
                    vector::from_initializer_list(initializer_list::<u16>::of(&[0xFFF, 97])),
                    vector::from_initializer_list(initializer_list::<u16>::of(&[0xFF, 97])),
                    vector::from_initializer_list(initializer_list::<u16>::of(&[0xD800, 0xDC00, 97, 0xFF]))
                ])
                .0
            ))
        );
        check_eq!(
            unicode_expected.size(),
            arraysize!(cases),
            c"unicode_expected.size() == (sizeof(ArraySizeHelper(cases)))"
        );
        test_chunk_stream_against_reference(cases.p().cast(), unicode_expected.p());
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_REGRESS6377_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_regress6377_test_test_info() {
    *SCANNER_STREAMS_TEST_REGRESS6377_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regress6377".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    790,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".p(),
                790,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".p(),
                790,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestRegress6377Test>(
                    TestFactoryImpl::<ScannerStreamsTestRegress6377Test>::new_scanner_streams_test_regress6377_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestRegress6377Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCANNER_STREAMS_TEST_REGRESS6377_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress6377TestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestRegress6377Test),
    pub delete: unsafe fn(*mut ScannerStreamsTestRegress6377Test),
    pub set_up: unsafe fn(*mut ScannerStreamsTestRegress6377Test),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestRegress6377Test),
    pub test_body: unsafe fn(*mut ScannerStreamsTestRegress6377Test),
    pub setup: unsafe fn(*mut ScannerStreamsTestRegress6377Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_REGRESS6377_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestRegress6377TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestRegress6377TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress6836Test {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestRegress6836Test, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestRegress6836Test {
    pub unsafe fn test_body(&self) {
        // 0xC2 is a lead byte, but there's no continuation. The bug occurs when
        // this happens near the chunk end.
        // Last chunk ends with a 2-byte char lead.
        // Last chunk ends with a 3-byte char lead and only one continuation
        // character.
        let mut cases: [Ptr<i8>; 3] = [
            Ptr::new(b"X\xc2Y\0\0".as_ptr() as *mut i8),
            Ptr::new(b"X\xc2\0\0".as_ptr() as *mut i8),
            Ptr::new(b"X\xe0\xbf\0\0".as_ptr() as *mut i8),
        ];
        rt::scoped!(
            VectorU16Vector,
            unicode_expected = VectorU16Vector::from_initializer_list_initializer_list(initializer_list::<
                vector<u16, allocator<u16>>,
            >::of(
                &rt::scoped([
                    vector::from_initializer_list(initializer_list::<u16>::of(&[0x58, 0xFFFD, 0x59])),
                    vector::from_initializer_list(initializer_list::<u16>::of(&[0x58, 0xFFFD])),
                    vector::from_initializer_list(initializer_list::<u16>::of(&[0x58, 0xFFFD]))
                ])
                .0
            ))
        );
        check_eq!(
            unicode_expected.size(),
            arraysize!(cases),
            c"unicode_expected.size() == (sizeof(ArraySizeHelper(cases)))"
        );
        test_chunk_stream_against_reference(cases.p().cast(), unicode_expected.p());
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_REGRESS6836_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_regress6836_test_test_info() {
    *SCANNER_STREAMS_TEST_REGRESS6836_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regress6836".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    819,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".p(),
                819,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".p(),
                819,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestRegress6836Test>(
                    TestFactoryImpl::<ScannerStreamsTestRegress6836Test>::new_scanner_streams_test_regress6836_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestRegress6836Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCANNER_STREAMS_TEST_REGRESS6836_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress6836TestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestRegress6836Test),
    pub delete: unsafe fn(*mut ScannerStreamsTestRegress6836Test),
    pub set_up: unsafe fn(*mut ScannerStreamsTestRegress6836Test),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestRegress6836Test),
    pub test_body: unsafe fn(*mut ScannerStreamsTestRegress6836Test),
    pub setup: unsafe fn(*mut ScannerStreamsTestRegress6836Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_REGRESS6836_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestRegress6836TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestRegress6836TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestTestOverlongAndInvalidSequencesTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestTestOverlongAndInvalidSequencesTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestTestOverlongAndInvalidSequencesTest {
    pub unsafe fn test_body(&self) {
        // Overlong 2-byte sequence.
        // Another overlong 2-byte sequence.
        // Overlong 3-byte sequence.
        // Overlong 4-byte sequence.
        // Invalid 3-byte sequence (reserved for surrogates).
        // Invalid 4-bytes sequence (value out of range).
        let mut cases: [Ptr<i8>; 6] = [
            Ptr::new(b"X\xc0\xbfY\0\0".as_ptr() as *mut i8),
            Ptr::new(b"X\xc1\xbfY\0\0".as_ptr() as *mut i8),
            Ptr::new(b"X\xe0\x9f\xbfY\0\0".as_ptr() as *mut i8),
            Ptr::new(b"X\xf0\x89\xbf\xbfY\0\0".as_ptr() as *mut i8),
            Ptr::new(b"X\xed\xa0\x80Y\0\0".as_ptr() as *mut i8),
            Ptr::new(b"X\xf4\x90\x80\x80Y\0\0".as_ptr() as *mut i8),
        ];
        rt::scoped!(
            VectorU16Vector,
            unicode_expected = {
                rt::temp!(t, [vector<u16, allocator<u16>>; 6]);
                let a = t.p().cast::<vector<u16, allocator<u16>>>();
                let mut t_2: [u16; 4] = [0x58, 0xFFFD, 0xFFFD, 0x59];
                *a.m() = vector::from_initializer_list(initializer_list::<u16>::of(t_2.p().raw()));
                let mut t_3: [u16; 4] = [0x58, 0xFFFD, 0xFFFD, 0x59];
                *a.add(1).m() = vector::from_initializer_list(initializer_list::<u16>::of(t_3.p().raw()));
                let mut t_4: [u16; 5] = [0x58, 0xFFFD, 0xFFFD, 0xFFFD, 0x59];
                *a.add(2).m() = vector::from_initializer_list(initializer_list::<u16>::of(t_4.p().raw()));
                let mut t_5: [u16; 6] = [0x58, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x59];
                *a.add(3).m() = vector::from_initializer_list(initializer_list::<u16>::of(t_5.p().raw()));
                let mut t_6: [u16; 5] = [0x58, 0xFFFD, 0xFFFD, 0xFFFD, 0x59];
                *a.add(4).m() = vector::from_initializer_list(initializer_list::<u16>::of(t_6.p().raw()));
                let mut t_7: [u16; 6] = [0x58, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x59];
                *a.add(5).m() = vector::from_initializer_list(initializer_list::<u16>::of(t_7.p().raw()));
                VectorU16Vector::from_initializer_list_initializer_list(
                    initializer_list::<vector<u16, allocator<u16>>>::of(t.live().raw()),
                )
            }
        );
        check_eq!(
            unicode_expected.size(),
            arraysize!(cases),
            c"unicode_expected.size() == (sizeof(ArraySizeHelper(cases)))"
        );
        test_chunk_stream_against_reference(cases.p().cast(), unicode_expected.p());
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_TEST_OVERLONG_AND_INVALID_SEQUENCES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_test_overlong_and_invalid_sequences_test_test_info() {
    *SCANNER_STREAMS_TEST_TEST_OVERLONG_AND_INVALID_SEQUENCES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestOverlongAndInvalidSequences".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 839)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 839), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 839), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestTestOverlongAndInvalidSequencesTest>(TestFactoryImpl::<ScannerStreamsTestTestOverlongAndInvalidSequencesTest>::new_scanner_streams_test_test_overlong_and_invalid_sequences_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestTestOverlongAndInvalidSequencesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_TEST_OVERLONG_AND_INVALID_SEQUENCES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestTestOverlongAndInvalidSequencesTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestTestOverlongAndInvalidSequencesTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestTestOverlongAndInvalidSequencesTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestTestOverlongAndInvalidSequencesTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestTestOverlongAndInvalidSequencesTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestTestOverlongAndInvalidSequencesTest),
    pub setup:
        unsafe fn(*mut ScannerStreamsTestTestOverlongAndInvalidSequencesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_TEST_OVERLONG_AND_INVALID_SEQUENCES_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestTestOverlongAndInvalidSequencesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestTestOverlongAndInvalidSequencesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRelocatingCharacterStreamTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestRelocatingCharacterStreamTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestRelocatingCharacterStreamTest {
    pub unsafe fn test_body(&self) {
        // This test relies on the invariant that GC will move objects.
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        V8_FLAGS.manual_evacuation_candidates_selection.set(true);
        rt::object!(manual_gc_scope = ManualGCScope::construct(self.i_isolate()));
        let string = c"abcd".p();
        let length = rt::strlen(string) as i32;
        rt::scoped!(Global<v8_primitive::String>, two_byte_string_global = Global::<v8_primitive::String>::new());
        let raw_string_address: usize = {
            let _scope = rt::scoped(HandleScope::new(self.isolate()));
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>,
                uc16_buffer = UniquePtrArray::<DefaultDeleteArray<[u16; 0]>, u16>::with_ptr(
                    rt::operator_new_array(rt::array_size::<u16>(length as usize, 0)).cast()
                )
            );
            for i in 0..length {
                *uc16_buffer.index(i as usize).m() = *string.offset(i as isize) as u16;
            }
            let two_byte_vector = Vector::with_data(uc16_buffer.get(), length as usize);
            let two_byte_string = self
                .i_isolate()
                .factory()
                .new_string_from_two_byte(two_byte_vector, AllocationType::Young)
                .to_handle_checked();
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_with_start_pos(self.i_isolate(), two_byte_string, 0, length)));
            let _cmp = cmp_eq_impl_i8(b'a' as i8, two_byte_string_stream.advance());
            rt::check!(_cmp, v8_fatal, c"'a' == two_byte_string_stream->Advance()");
            let _cmp = cmp_eq_impl_i8(b'b' as i8, two_byte_string_stream.advance());
            rt::check!(_cmp, v8_fatal, c"'b' == two_byte_string_stream->Advance()");
            check_eq!(2, two_byte_string_stream.pos(), c"size_t{2} == two_byte_string_stream->pos()");
            two_byte_string_global.reset_with_isolate(
                self.isolate(),
                Ptr::to(&mut Utils::to_local::<String, _, v8_primitive::String>(two_byte_string)),
            );
            two_byte_string.address()
        };
        // We need to invoke GC without stack, otherwise no compaction is performed.
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(self.i_isolate().heap_mut())
        );
        // 1st GC moves `two_byte_string` to old space and 2nd GC evacuates it within
        // old space.
        self.invoke_major_gc(Ptr::null());
        {
            let _scope = rt::scoped(HandleScope::new(self.isolate()));
            let two_byte_string = Utils::open_handle_ptr(two_byte_string_global.get(self.isolate()).deref());
            MutablePage::from_heap_object(self.i_isolate(), two_byte_string.deref().base)
                .set_forced_evacuation_candidate_for_testing(true);
        }
        self.invoke_major_gc(Ptr::null());
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let two_byte_string = Utils::open_handle_ptr(two_byte_string_global.get(self.isolate()).deref());
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_with_start_pos(self.i_isolate(), two_byte_string, 2, length)));
        // GC moved the string.
        check_ne!(
            raw_string_address,
            two_byte_string.base.address(),
            c"raw_string_address != two_byte_string.address()"
        );
        let _cmp = cmp_eq_impl_i8(b'c' as i8, two_byte_string_stream.advance());
        rt::check!(_cmp, v8_fatal, c"'c' == two_byte_string_stream->Advance()");
        let _cmp = cmp_eq_impl_i8(b'd' as i8, two_byte_string_stream.advance());
        rt::check!(_cmp, v8_fatal, c"'d' == two_byte_string_stream->Advance()");
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_RELOCATING_CHARACTER_STREAM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_relocating_character_stream_test_test_info() {
    *SCANNER_STREAMS_TEST_RELOCATING_CHARACTER_STREAM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RelocatingCharacterStream".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 866)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 866), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 866), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestRelocatingCharacterStreamTest>(TestFactoryImpl::<ScannerStreamsTestRelocatingCharacterStreamTest>::new_scanner_streams_test_relocating_character_stream_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestRelocatingCharacterStreamTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_RELOCATING_CHARACTER_STREAM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRelocatingCharacterStreamTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestRelocatingCharacterStreamTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestRelocatingCharacterStreamTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestRelocatingCharacterStreamTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestRelocatingCharacterStreamTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestRelocatingCharacterStreamTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestRelocatingCharacterStreamTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_RELOCATING_CHARACTER_STREAM_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestRelocatingCharacterStreamTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestRelocatingCharacterStreamTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest {
    pub unsafe fn test_body(&self) {
        // This test relies on the invariant that GC will move objects.
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        V8_FLAGS.manual_evacuation_candidates_selection.set(true);
        rt::object!(manual_gc_scope = ManualGCScope::construct(self.i_isolate()));
        let string = Ptr::new((const { &rt::utf16::<5>("abc☃") }).as_ptr());
        let length = CharTraitsU16::length(string) as i32;
        rt::scoped!(Global<v8_primitive::String>, two_byte_string_global = Global::<v8_primitive::String>::new());
        let raw_string_address: usize = {
            let _scope = rt::scoped(HandleScope::new(self.isolate()));
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>,
                uc16_buffer = UniquePtrArray::<DefaultDeleteArray<[u16; 0]>, u16>::with_ptr(
                    rt::operator_new_array(rt::array_size::<u16>(length as usize, 0)).cast()
                )
            );
            for i in 0..length {
                *uc16_buffer.index(i as usize).m() = *string.offset(i as isize);
            }
            let two_byte_vector = Vector::with_data(uc16_buffer.get(), length as usize);
            let two_byte_string = self
                .i_isolate()
                .factory()
                .new_string_from_two_byte(two_byte_vector, AllocationType::Young)
                .to_handle_checked();
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_with_start_pos(self.i_isolate(), two_byte_string, 0, length)));
            // Seek to offset 2 so that the buffer_pos is not zero initially.
            two_byte_string_stream.seek(2);
            let _cmp = cmp_eq_impl_i8(b'c' as i8, two_byte_string_stream.advance());
            rt::check!(_cmp, v8_fatal, c"'c' == two_byte_string_stream->Advance()");
            check_eq!(3, two_byte_string_stream.pos(), c"size_t{3} == two_byte_string_stream->pos()");
            two_byte_string_global.reset_with_isolate(
                self.isolate(),
                Ptr::to(&mut Utils::to_local::<String, _, v8_primitive::String>(two_byte_string)),
            );
            two_byte_string.address()
        };
        // We need to invoke GC without stack, otherwise no compaction is performed.
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(self.i_isolate().heap_mut())
        );
        // 1st GC moves `two_byte_string` to old space and 2nd GC evacuates it within
        // old space.
        self.invoke_major_gc(Ptr::null());
        {
            let _scope = rt::scoped(HandleScope::new(self.isolate()));
            let two_byte_string = Utils::open_handle_ptr(two_byte_string_global.get(self.isolate()).deref());
            MutablePage::from_heap_object(self.i_isolate(), two_byte_string.deref().base)
                .set_forced_evacuation_candidate_for_testing(true);
        }
        self.invoke_major_gc(Ptr::null());
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let two_byte_string = Utils::open_handle_ptr(two_byte_string_global.get(self.isolate()).deref());
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_with_start_pos(self.i_isolate(), two_byte_string, 3, length)));
        // GC moved the string and buffer was updated to the correct location.
        check_ne!(
            raw_string_address,
            two_byte_string.base.address(),
            c"raw_string_address != two_byte_string.address()"
        );
        // Check that we correctly moved based on buffer_pos, not based on a
        // position of zero.
        check_eq!(9731, two_byte_string_stream.advance(), c"u'\\u2603' == two_byte_string_stream->Advance()");
        check_eq!(4, two_byte_string_stream.pos(), c"size_t{4} == two_byte_string_stream->pos()");
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_RELOCATING_UNBUFFERED_CHARACTER_STREAM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_relocating_unbuffered_character_stream_test_test_info() {
    *SCANNER_STREAMS_TEST_RELOCATING_UNBUFFERED_CHARACTER_STREAM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RelocatingUnbufferedCharacterStream".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 926)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 926), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 926), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestRelocatingUnbufferedCharacterStreamTest>(TestFactoryImpl::<ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest>::new_scanner_streams_test_relocating_unbuffered_character_stream_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_RELOCATING_UNBUFFERED_CHARACTER_STREAM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRelocatingUnbufferedCharacterStreamTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest),
    pub setup:
        unsafe fn(*mut ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_RELOCATING_UNBUFFERED_CHARACTER_STREAM_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestRelocatingUnbufferedCharacterStreamTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestRelocatingUnbufferedCharacterStreamTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestCloneCharacterStreamsTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestCloneCharacterStreamsTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestCloneCharacterStreamsTest {
    pub unsafe fn test_body(&self) {
        let _handles = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let factory = self.i_isolate().factory();
        let one_byte_source = c"abcdefghi".p();
        let length = rt::strlen(one_byte_source) as u32;
        // Check that cloning a character stream does not update

        // 2-byte external string
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>,
            uc16_buffer = UniquePtrArray::<DefaultDeleteArray<[u16; 0]>, u16>::with_ptr(
                rt::operator_new_array(rt::array_size::<u16>(length as usize, 0)).cast()
            )
        );
        let two_byte_vector = Vector::with_data(uc16_buffer.get(), length as i32 as usize);
        {
            for i in 0..length {
                *uc16_buffer.index(i as usize).m() = *one_byte_source.offset(i as isize) as u16;
            }
            rt::scoped!(TestExternalResource, resource = TestExternalResource::new(uc16_buffer.get(), length as i32));
            let uc16_string = new_external_two_byte_string_from_resource(self.i_isolate(), resource.p());
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, uc16_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_with_start_pos(self.i_isolate(), uc16_string, 0, length as i32)));
            check!(resource.base_lock_checker.is_locked(), c"resource.IsLocked()");
            check_eq!(1, resource.base_lock_checker.lock_depth(), c"1 == resource.LockDepth()");
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, cloned = (*uc16_stream.arrow()).clone());
            check_eq!(2, resource.base_lock_checker.lock_depth(), c"2 == resource.LockDepth()");
            uc16_stream.assign_move::<(), (), ()>(cloned.p());
            check_eq!(1, resource.base_lock_checker.lock_depth(), c"1 == resource.LockDepth()");
            test_clone_character_stream(one_byte_source, uc16_stream.get(), length);
            // This avoids the GC from trying to free a stack allocated resource.
            if is_external_string_heap_object(uc16_string.deref().base) {
                cast::<ExternalString, String, _, Handle_2<ExternalString>>(uc16_string)
                    .release_resource_for_testing(self.i_isolate());
            }
        }
        // 1-byte external string
        let one_byte_vector = one_byte_vector_with_length(one_byte_source, length as i32 as usize);
        let one_byte_string =
            factory.new_string_from_one_byte(one_byte_vector, AllocationType::Young).to_handle_checked();
        {
            rt::scoped!(
                TestExternalOneByteResource,
                one_byte_resource = TestExternalOneByteResource::new(one_byte_source, length as usize)
            );
            let ext_one_byte_string =
                factory.new_external_string_from_one_byte(one_byte_resource.p().cast()).to_handle_checked();
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, one_byte_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_with_start_pos(self.i_isolate(), ext_one_byte_string, 0, length as i32)));
            test_clone_character_stream(one_byte_source, one_byte_stream.get(), length);
            // This avoids the GC from trying to free a stack allocated resource.
            if is_external_string_heap_object(ext_one_byte_string.deref().base) {
                cast::<ExternalString, String, _, Handle_2<ExternalString>>(ext_one_byte_string)
                    .release_resource_for_testing(self.i_isolate());
            }
        }
        // Relocatable streams are't clonable.
        {
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_with_start_pos(self.i_isolate(), one_byte_string, 0, length as i32)));
            check!(!string_stream.can_be_cloned(), c"!string_stream->can_be_cloned()");
            let two_byte_string =
                factory.new_string_from_two_byte(two_byte_vector, AllocationType::Young).to_handle_checked();
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_with_start_pos(self.i_isolate(), two_byte_string, 0, length as i32)));
            check!(!two_byte_string_stream.can_be_cloned(), c"!two_byte_string_stream->can_be_cloned()");
        }
        // Chunk sources are cloneable.
        {
            let mut chunks: [Ptr<i8>; 3] = [c"1234".p(), c"5678".p(), Ptr::new(rt::EMPTY.as_ptr())];
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::new::<i8, CharTraitsI8>(chunks.p().cast()));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, one_byte_streaming_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source.base.base.p(), StreamedSourceEncoding::ONE_BYTE)));
            test_clone_character_stream(c"12345678".p(), one_byte_streaming_stream.get(), 8);
        }
        {
            let mut chunks: [Ptr<i8>; 3] = [c"1234".p(), c"5678".p(), Ptr::new(rt::EMPTY.as_ptr())];
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::new::<i8, CharTraitsI8>(chunks.p().cast()));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, utf8_streaming_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source.base.base.p(), StreamedSourceEncoding::UTF8)));
            check!(utf8_streaming_stream.can_be_cloned(), c"utf8_streaming_stream->can_be_cloned()");
            test_clone_character_stream(c"12345678".p(), utf8_streaming_stream.get(), 8);
        }
        let mut chunks: [Ptr<u16>; 3] = [
            Ptr::new((const { &rt::utf16::<5>("1234") }).as_ptr()),
            Ptr::new((const { &rt::utf16::<5>("5678") }).as_ptr()),
            Ptr::new((const { &rt::utf16::<1>("") }).as_ptr()),
        ];
        rt::scoped!(ChunkSource, chunk_source = ChunkSource::new::<u16, CharTraitsU16>(chunks.p().cast()));
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_streaming_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source.base.base.p(), StreamedSourceEncoding::TWO_BYTE)));
        check!(two_byte_streaming_stream.can_be_cloned(), c"two_byte_streaming_stream->can_be_cloned()");
        test_clone_character_stream(c"12345678".p(), two_byte_streaming_stream.get(), 8);
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_CLONE_CHARACTER_STREAMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_clone_character_streams_test_test_info() {
    *SCANNER_STREAMS_TEST_CLONE_CHARACTER_STREAMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CloneCharacterStreams".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 992)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 992), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 992), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestCloneCharacterStreamsTest>(TestFactoryImpl::<ScannerStreamsTestCloneCharacterStreamsTest>::new_scanner_streams_test_clone_character_streams_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestCloneCharacterStreamsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_CLONE_CHARACTER_STREAMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestCloneCharacterStreamsTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestCloneCharacterStreamsTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestCloneCharacterStreamsTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestCloneCharacterStreamsTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestCloneCharacterStreamsTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestCloneCharacterStreamsTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestCloneCharacterStreamsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_CLONE_CHARACTER_STREAMS_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestCloneCharacterStreamsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestCloneCharacterStreamsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OverlongMockSource {
    pub base: ExternalSourceStream,
    pub returned: bool,
}

#[cfg(feature = "unittests")]
rt::derives!(OverlongMockSource, base: ExternalSourceStream);

#[cfg(feature = "unittests")]
impl OverlongMockSource {
    #[inline]
    pub unsafe fn destroy(&self) { ExternalSourceStream::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalSourceStream::new(), returned: false };
        this.vptr = Ptr::new(rt::table!(OVERLONG_MOCK_SOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_more_data(&self, src: Ptr<Ptr<u8>>) -> usize {
        if self.returned {
            return 0;
        }
        let size = v8_primitive::String::MAX_LENGTH as usize + 100;
        let buffer = rt::operator_new_array(rt::array_size::<u8>(size, 0)).cast::<u8>();
        rt::memset(buffer.cast::<rt::c_void>(), b'a' as i32, size);
        *buffer.add(size - 2).m() = 0xC4;
        *buffer.add(size - 1).m() = 0x80;
        *src.m() = buffer;
        self.m().returned = true;
        size
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OverlongMockSourceVtable {
    pub destroy: unsafe fn(*mut OverlongMockSource),
    pub delete: unsafe fn(*mut OverlongMockSource),
    pub get_more_data: unsafe fn(*mut OverlongMockSource, *mut Ptr<u8>) -> usize,
}

#[cfg(feature = "unittests")]
pub static OVERLONG_MOCK_SOURCE_VTABLE: rt::Const<(rt::VTable<OverlongMockSourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OverlongMockSourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_more_data: |p0, p1| unsafe { (*p0).get_more_data(Ptr::new(p1)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestStreamSizeExceedsMaxBoundsTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestStreamSizeExceedsMaxBoundsTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestStreamSizeExceedsMaxBoundsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let mut source = OverlongMockSource::new();
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(c"{ std::unique_ptr<v8::internal::Utf16CharacterStream> stream( v8::internal::ScannerStream::For( &source, v8::ScriptCompiler::StreamedSource::UTF8)); stream->Advance(); }".p(), t, c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 1124, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(source.base.base.p(), StreamedSourceEncoding::UTF8)));
                                stream.advance();
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".p(),
                            1124,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_STREAM_SIZE_EXCEEDS_MAX_BOUNDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_stream_size_exceeds_max_bounds_test_test_info() {
    *SCANNER_STREAMS_TEST_STREAM_SIZE_EXCEEDS_MAX_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"StreamSizeExceedsMaxBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1115)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 1115), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 1115), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestStreamSizeExceedsMaxBoundsTest>(TestFactoryImpl::<ScannerStreamsTestStreamSizeExceedsMaxBoundsTest>::new_scanner_streams_test_stream_size_exceeds_max_bounds_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestStreamSizeExceedsMaxBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_STREAM_SIZE_EXCEEDS_MAX_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestStreamSizeExceedsMaxBoundsTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestStreamSizeExceedsMaxBoundsTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestStreamSizeExceedsMaxBoundsTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestStreamSizeExceedsMaxBoundsTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestStreamSizeExceedsMaxBoundsTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestStreamSizeExceedsMaxBoundsTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestStreamSizeExceedsMaxBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_STREAM_SIZE_EXCEEDS_MAX_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestStreamSizeExceedsMaxBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestStreamSizeExceedsMaxBoundsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress523440299Test {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestRegress523440299Test, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestRegress523440299Test {
    pub unsafe fn test_body(&self) {
        let chunk_size: usize = 4096;
        rt::scoped!(vector<u8, allocator<u8>>, c0 = vector::<u8, allocator<u8>>::new());
        c0.reserve(chunk_size);
        c0.push_back_move(b'/');
        c0.push_back_move(b'*');
        for _ in 0..chunk_size - 3 {
            c0.push_back_move(b'a');
        }
        c0.push_back_move(0xE0);
        check_eq!(c0.size(), chunk_size, c"c0.size() == kChunkSize");
        rt::scoped!(vector<u8, allocator<u8>>, c1 = vector::<u8, allocator<u8>>::new());
        c1.reserve(chunk_size);
        rt::scoped!(
            string,
            head = string::with_value(c"*/\nfunction f(arguments){\"use strict\";".p(), rt::zeroed!(allocator<i8>))
        );
        for c in rt::values(head.begin_mut().__i, head.end_mut().__i) {
            c1.push_back_move(c as u8);
        }
        let m: usize = 50;
        while c1.size() < m {
            c1.push_back_move(b' ');
        }
        c1.push_back_move(0xC2);
        c1.push_back_move(0xA0);
        while c1.size() < chunk_size {
            c1.push_back_move(b' ');
        }
        check_eq!(c1.size(), chunk_size, c"c1.size() == kChunkSize");
        rt::scoped!(vector<u8, allocator<u8>>, c2 = vector::<u8, allocator<u8>>::new());
        for _ in 0..200usize {
            c2.push_back_move(b' ');
        }
        c2.push_back_move(b'}');
        c2.push_back_move(b'\n');
        rt::scoped!(
            VectorU8Vector,
            chunks = VectorU8Vector::from_initializer_list_initializer_list(initializer_list::<
                vector<u8, allocator<u8>>,
            >::of(
                &rt::scoped([vector::new_copy(c0.p()), vector::new_copy(c1.p()), vector::new_copy(c2.p())]).0
            ))
        );
        rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_u8(chunks.p()));
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(chunk_source.base.base.p(), StreamedSourceEncoding::UTF8)));
        // Advance into chunk 2 to force chunk 1 and chunk 2 to be fetched and
        // processed. We advance 8200 times (which is into chunk 2, since chunk 0
        // and chunk 1 together only have 4095 + 4095 = 8190 chars).
        for _ in 0..8200usize {
            stream.advance();
        }
        // Now seek backwards to position 4109 (the '(' character in head).
        // Because chunk 1 is already in the chunks list, search_position will try to
        // optimize the seek.
        // Without the fix, search_position treats chunk 1 as ASCII-only and
        // incorrectly sets the decoder state to ACCEPT mid-character, leading to a
        // parser desync. With the fix, it correctly realizes chunk 1 did not start in
        // ACCEPT, and falls back to the exact skip_to_position logic.
        stream.seek(4109);
        // Character 4109 should be '(' (0x28).
        // Without the fix, the seek desyncs and skips '(' so it reads 'a' (0x61)
        // instead.
        let _cmp = cmp_eq_impl_10(stream.advance(), b'(' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == '('");
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_REGRESS523440299_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_regress523440299_test_test_info() {
    *SCANNER_STREAMS_TEST_REGRESS523440299_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Regress523440299".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1127)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 1127), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 1127), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestRegress523440299Test>(TestFactoryImpl::<ScannerStreamsTestRegress523440299Test>::new_scanner_streams_test_regress523440299_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestRegress523440299Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_REGRESS523440299_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress523440299TestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestRegress523440299Test),
    pub delete: unsafe fn(*mut ScannerStreamsTestRegress523440299Test),
    pub set_up: unsafe fn(*mut ScannerStreamsTestRegress523440299Test),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestRegress523440299Test),
    pub test_body: unsafe fn(*mut ScannerStreamsTestRegress523440299Test),
    pub setup: unsafe fn(*mut ScannerStreamsTestRegress523440299Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_REGRESS523440299_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestRegress523440299TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestRegress523440299TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest {
    pub unsafe fn test_body(&self) {
        let large_size: usize = 1025;
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
            large_data = UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::with_ptr(
                rt::operator_new_array(large_size * size_of::<u8>()).cast()
            )
        );
        for i in 0..large_size {
            *large_data.index(i).m() = ((i % 26) as u8).wrapping_add(b'a');
        }
        rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, chunks = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
        chunks.push_back(Ptr::to(&mut FlexibleExternalSourceStreamChunk::new(
            large_data.get(),
            0,
            large_size,
            ChunkEncoding::OneByte,
        )));
        rt::scoped!(
            FlexibleChunkSource,
            source = FlexibleChunkSource::new(Ptr::to(&mut rt::scoped(vector::new_copy_vector_2::<28>(chunks.p())).0))
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(source.base.base.p(), StreamedSourceEncoding::FLEXIBLE_UTF16)));
        for i in 0..large_size {
            check_eq!(stream.pos(), i, c"stream->pos() == i");
            let _cmp = stream.advance() == (i % 26 + b'a' as usize) as u16 as u32;
            rt::check!(_cmp, v8_fatal, c"stream->Advance() == static_cast<uint16_t>((i % 26) + 'a')");
        }
        let _cmp = stream.advance() == Utf16CharacterStream::END_OF_INPUT;
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_LOCAL_BUFFER_OVERFLOW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_flexible_stream_local_buffer_overflow_test_test_info() {
    *SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_LOCAL_BUFFER_OVERFLOW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"FlexibleStreamLocalBufferOverflow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1183)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 1183), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 1183), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestFlexibleStreamLocalBufferOverflowTest>(TestFactoryImpl::<ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest>::new_scanner_streams_test_flexible_stream_local_buffer_overflow_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_LOCAL_BUFFER_OVERFLOW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamLocalBufferOverflowTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest),
    pub setup:
        unsafe fn(*mut ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_LOCAL_BUFFER_OVERFLOW_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestFlexibleStreamLocalBufferOverflowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestFlexibleStreamLocalBufferOverflowTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamCloneAndSeekTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestFlexibleStreamCloneAndSeekTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestFlexibleStreamCloneAndSeekTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, chunks = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
        chunks.push_back(Ptr::to(&mut FlexibleExternalSourceStreamChunk::new(
            TEST_BODY_C1.p().cast(),
            0,
            3,
            ChunkEncoding::OneByte,
        )));
        chunks.push_back(Ptr::to(&mut FlexibleExternalSourceStreamChunk::new(
            TEST_BODY_C2.p().cast(),
            3,
            3,
            ChunkEncoding::TwoByte,
        )));
        chunks.push_back(Ptr::to(&mut FlexibleExternalSourceStreamChunk::new(
            TEST_BODY_C3.p().cast(),
            6,
            3,
            ChunkEncoding::OneByte,
        )));
        rt::scoped!(
            FlexibleChunkSource,
            source = FlexibleChunkSource::new(Ptr::to(&mut rt::scoped(vector::new_copy_vector_2::<28>(chunks.p())).0))
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(source.base.base.p(), StreamedSourceEncoding::FLEXIBLE_UTF16)));
        let _cmp = cmp_eq_impl_10(stream.advance(), b'a' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'a'");
        let _cmp = cmp_eq_impl_10(stream.advance(), b'b' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'b'");
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, clone = (*stream.arrow()).clone());
        check_eq_3!(clone.pos(), 2, c"clone->pos() == 2");
        let _cmp = cmp_eq_impl_10(clone.advance(), b'c' as i8);
        rt::check!(_cmp, v8_fatal, c"clone->Advance() == 'c'");
        let _cmp = cmp_eq_impl_10(stream.advance(), b'c' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'c'");
        let _cmp = cmp_eq_impl_10(stream.advance(), b'd' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'd'");
        let _cmp = cmp_eq_impl_10(stream.advance(), b'e' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'e'");
        let _cmp = cmp_eq_impl_10(stream.advance(), b'f' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'f'");
        let _cmp = cmp_eq_impl_10(stream.advance(), b'g' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'g'");
        let _cmp = cmp_eq_impl_10(stream.advance(), b'h' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'h'");
        let _cmp = cmp_eq_impl_10(stream.advance(), b'i' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'i'");
        let _cmp = stream.advance() == Utf16CharacterStream::END_OF_INPUT;
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, clone2 = (*stream.arrow()).clone());
        clone2.seek(0);
        check_eq_3!(clone2.pos(), 0, c"clone2->pos() == 0");
        let _cmp = cmp_eq_impl_10(clone2.advance(), b'a' as i8);
        rt::check!(_cmp, v8_fatal, c"clone2->Advance() == 'a'");
        clone2.seek(4);
        check_eq_3!(clone2.pos(), 4, c"clone2->pos() == 4");
        let _cmp = cmp_eq_impl_10(clone2.advance(), b'e' as i8);
        rt::check!(_cmp, v8_fatal, c"clone2->Advance() == 'e'");
        clone2.seek(1);
        check_eq_3!(clone2.pos(), 1, c"clone2->pos() == 1");
        let _cmp = cmp_eq_impl_10(clone2.advance(), b'b' as i8);
        rt::check!(_cmp, v8_fatal, c"clone2->Advance() == 'b'");
        clone2.seek(3);
        let _cmp = cmp_eq_impl_10(clone2.advance(), b'd' as i8);
        rt::check!(_cmp, v8_fatal, c"clone2->Advance() == 'd'");
        clone2.back();
        check_eq_3!(clone2.pos(), 3, c"clone2->pos() == 3");
        let _cmp = cmp_eq_impl_10(clone2.advance(), b'd' as i8);
        rt::check!(_cmp, v8_fatal, c"clone2->Advance() == 'd'");
        clone2.back();
        clone2.back();
        check_eq_3!(clone2.pos(), 2, c"clone2->pos() == 2");
        let _cmp = cmp_eq_impl_10(clone2.advance(), b'c' as i8);
        rt::check!(_cmp, v8_fatal, c"clone2->Advance() == 'c'");
        clone2.seek(9);
        let _cmp = clone2.advance() == Utf16CharacterStream::END_OF_INPUT;
        rt::check!(_cmp, v8_fatal, c"clone2->Advance() == i::Utf16CharacterStream::kEndOfInput");
        check_eq_3!(stream.pos(), 10, c"stream->pos() == 10");
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_CLONE_AND_SEEK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_flexible_stream_clone_and_seek_test_test_info() {
    *SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_CLONE_AND_SEEK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"FlexibleStreamCloneAndSeek".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1206)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 1206), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 1206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestFlexibleStreamCloneAndSeekTest>(TestFactoryImpl::<ScannerStreamsTestFlexibleStreamCloneAndSeekTest>::new_scanner_streams_test_flexible_stream_clone_and_seek_test())).0).release().cast())
    };
}

pub static TEST_BODY_C1: rt::Const<[u8; 3]> = rt::Const::new([b'a', b'b', b'c']);

pub static TEST_BODY_C2: rt::Const<[u16; 3]> = rt::Const::new([b'd' as u16, b'e' as u16, b'f' as u16]);

pub static TEST_BODY_C3: rt::Const<[u8; 3]> = rt::Const::new([b'g', b'h', b'i']);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestFlexibleStreamCloneAndSeekTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_CLONE_AND_SEEK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamCloneAndSeekTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestFlexibleStreamCloneAndSeekTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestFlexibleStreamCloneAndSeekTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestFlexibleStreamCloneAndSeekTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestFlexibleStreamCloneAndSeekTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestFlexibleStreamCloneAndSeekTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestFlexibleStreamCloneAndSeekTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_CLONE_AND_SEEK_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestFlexibleStreamCloneAndSeekTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestFlexibleStreamCloneAndSeekTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, chunks = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
        chunks.push_back(Ptr::to(&mut FlexibleExternalSourceStreamChunk::new(
            SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_TEST_BODY_C1.p().cast(),
            0,
            3,
            ChunkEncoding::OneByte,
        )));
        chunks.push_back(Ptr::to(&mut FlexibleExternalSourceStreamChunk::new(
            Ptr::null(),
            3,
            0,
            ChunkEncoding::TwoByte,
        )));
        chunks.push_back(Ptr::to(&mut FlexibleExternalSourceStreamChunk::new(
            SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_TEST_BODY_C3.p().cast(),
            3,
            3,
            ChunkEncoding::TwoByte,
        )));
        rt::scoped!(
            FlexibleChunkSource,
            source = FlexibleChunkSource::new(Ptr::to(&mut rt::scoped(vector::new_copy_vector_2::<28>(chunks.p())).0))
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(source.base.base.p(), StreamedSourceEncoding::FLEXIBLE_UTF16)));
        let _cmp = cmp_eq_impl_10(stream.advance(), b'a' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'a'");
        let _cmp = cmp_eq_impl_10(stream.advance(), b'b' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'b'");
        let _cmp = cmp_eq_impl_10(stream.advance(), b'c' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'c'");
        let _cmp = stream.advance() == Utf16CharacterStream::END_OF_INPUT;
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_flexible_stream_empty_chunk_terminates_test_test_info() {
    *SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"FlexibleStreamEmptyChunkTerminates".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1273)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 1273), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 1273), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest>(TestFactoryImpl::<ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest>::new_scanner_streams_test_flexible_stream_empty_chunk_terminates_test())).0).release().cast())
    };
}

pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_TEST_BODY_C1: rt::Const<[u8; 3]> =
    rt::Const::new([b'a', b'b', b'c']);

pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_TEST_BODY_C3: rt::Const<[u16; 3]> =
    rt::Const::new([b'd' as u16, b'e' as u16, b'f' as u16]);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest),
    pub setup:
        unsafe fn(*mut ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamPastEndTest {
    pub base: TestWithIsolate,
}

#[cfg(feature = "unittests")]
rt::derives!(ScannerStreamsTestFlexibleStreamPastEndTest, base: TestWithIsolate);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestFlexibleStreamPastEndTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, chunks = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
        chunks.push_back(Ptr::to(&mut FlexibleExternalSourceStreamChunk::new(
            SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_PAST_END_TEST_TEST_BODY_C1.p().cast(),
            0,
            3,
            ChunkEncoding::OneByte,
        )));
        rt::scoped!(
            FlexibleChunkSource,
            source = FlexibleChunkSource::new(Ptr::to(&mut rt::scoped(vector::new_copy_vector_2::<28>(chunks.p())).0))
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_external_source_stream_base(source.base.base.p(), StreamedSourceEncoding::FLEXIBLE_UTF16)));
        let _cmp = cmp_eq_impl_10(stream.advance(), b'a' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'a'");
        let _cmp = cmp_eq_impl_10(stream.advance(), b'b' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'b'");
        let _cmp = cmp_eq_impl_10(stream.advance(), b'c' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'c'");
        let _cmp = stream.advance() == Utf16CharacterStream::END_OF_INPUT;
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
        // Advancing again past the end should return END_OF_INPUT and not
        // crash/assert.
        let _cmp = stream.advance() == Utf16CharacterStream::END_OF_INPUT;
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
        check_eq!(stream.pos(), 5, c"stream->pos() == 5u");
        // Seeking past the end should not crash/assert.
        stream.seek(10);
        check_eq!(stream.pos(), 10, c"stream->pos() == 10u");
        let _cmp = stream.advance() == Utf16CharacterStream::END_OF_INPUT;
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
        check_eq!(stream.pos(), 11, c"stream->pos() == 11u");
    }
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_PAST_END_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_scanner_streams_test_flexible_stream_past_end_test_test_info() {
    *SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_PAST_END_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerStreamsTest".p(), rt::zeroed!(allocator<i8>))).0), c"FlexibleStreamPastEnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1298)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 1298), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".p(), 1298), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerStreamsTestFlexibleStreamPastEndTest>(TestFactoryImpl::<ScannerStreamsTestFlexibleStreamPastEndTest>::new_scanner_streams_test_flexible_stream_past_end_test())).0).release().cast())
    };
}

pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_PAST_END_TEST_TEST_BODY_C1: rt::Const<[u8; 3]> =
    rt::Const::new([b'a', b'b', b'c']);

#[cfg(feature = "unittests")]
impl ScannerStreamsTestFlexibleStreamPastEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_PAST_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamPastEndTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestFlexibleStreamPastEndTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestFlexibleStreamPastEndTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestFlexibleStreamPastEndTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestFlexibleStreamPastEndTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestFlexibleStreamPastEndTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestFlexibleStreamPastEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_PAST_END_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestFlexibleStreamPastEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScannerStreamsTestFlexibleStreamPastEndTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
