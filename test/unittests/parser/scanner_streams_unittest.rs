// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/scanner-streams-unittest.cc

use crate::imports::strncpy;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{
    String__ExternalOneByteStringResource, String__ExternalStringResource, String__ExternalStringResourceBase,
    String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
};
use crate::include::v8_script::{
    ScriptCompiler_ExternalSourceStream, ScriptCompiler_FlexibleExternalSourceStream,
    ScriptCompiler_FlexibleExternalSourceStream_Chunk, ScriptCompiler_FlexibleExternalSourceStream_ChunkEncoding,
    ScriptCompiler_StreamedSource, script_compiler_flexible_external_source_stream_chunk_encoding,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3a57_a3a57, __Cr_unique_ptr_8fc3_58fc3, __Cr_unique_ptr_91eb_491eb, __Cr_unique_ptr_fcd9_4fcd9,
    __Cr_unique_ptr_fe15_efe15, make_unique_T_712, unique_ptr_1727, unique_ptr_1939, unique_ptr_2a18, unique_ptr_3645,
    unique_ptr_4bc9, unique_ptr_5231, unique_ptr_5f4e, unique_ptr_69c6, unique_ptr_9811, unique_ptr_99e9,
    unique_ptr_9b02, unique_ptr_9b96, unique_ptr_DeathTest, unique_ptr_Utf16CharacterStream, unique_ptr_a5f7,
    unique_ptr_a957, unique_ptr_b3d1, unique_ptr_b56f, unique_ptr_e3ed, unique_ptr_fc29, unique_ptr_fccf,
    unique_ptr_u16_array, unique_ptr_u8_array,
};
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::__vector::vector::{
    __Cr_vector_Chunk_1a623, __Cr_vector_Chunk_9d677, vector_JsType, vector_u16, vector_vector_u16, vector_vector_u8,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    CmpEQImpl_i8_i32_424, CmpEQImpl_i8_u32_443, CmpEQImpl_u16, CmpEQImpl_u32, CmpEQImpl_usize_usize, CmpGTImpl_i32_i32,
    CmpNEImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3,
    base_CmpEQImpl_i32_T_443_64a3b,
};
use crate::src::base::vector::{OneByteVector_usize, base_Vector_d161b};
use crate::src::common::globals::allocation_type;
use crate::src::copies::base::logging::{CmpEQImpl_usize_i32, CmpEQImpl_usize_u32};
use crate::src::flags::flags::{FlagValue, FlagValues, v8_flags};
use crate::src::handles::handles::Handle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::heap_object::{HeapObject, IsExternalString_Tagged_HeapObject};
use crate::src::objects::string::{ExternalString, String_};
use crate::src::parsing::scanner::{Scanner, Utf16CharacterStream, Utf16CharacterStream_vtable};
use crate::src::parsing::scanner_character_streams::ScannerStream;
use crate::src::strings::unicode::{IsLineTerminator, Utf16};
use crate::src::utils::memcopy::MemMove;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_u32_u16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_8eb79;
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

/// Implement ExternalSourceStream based on const char**.
/// This will take each string as one chunk. The last chunk must be empty.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkSource {
    pub base: ScriptCompiler_ExternalSourceStream,
    pub chunks_: __Cr_vector_Chunk_1a623,
    pub current_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkSource_vtable {
    pub destroy: unsafe fn(*mut ChunkSource),
    pub delete: unsafe fn(*mut ChunkSource),
    pub GetMoreData: unsafe fn(*mut ChunkSource, *mut *const u8) -> usize,
}

impl rt::Destroy for ChunkSource {
    #[inline(always)]
    unsafe fn destroy(this: *mut ChunkSource) { ChunkSource::dtor(this) }
}

pub static ChunkSource_VTABLE: rt::Const<(rt::VTable<ChunkSource_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ChunkSource_vtable {
        destroy: ChunkSource::dtor,
        delete: |p0| unsafe {
            ChunkSource::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetMoreData: ChunkSource::GetMoreData,
    },
},));

impl ChunkSource {
    #[inline]
    pub unsafe fn ctor_u16(this: *mut Self, mut chunks: *mut *const u16) {
        *(this as *mut ScriptCompiler_ExternalSourceStream) = ScriptCompiler_ExternalSourceStream::new();
        (*this).base.base.vptr = &raw const ChunkSource_VTABLE.0.0.slots as *const rt::Table;
        (*this).chunks_ = __Cr_vector_Chunk_1a623::new();
        (*this).current_ = 0;
        loop {
            __Cr_vector_Chunk_1a623::__Cr_push_back_T_780bf(
                &raw mut (*this).chunks_,
                ChunkSource_Chunk {
                    ptr: *chunks as *const u8,
                    len: (size_of::<u16>() / size_of::<u8>()).wrapping_mul(char_traits_u16::length(*chunks)),
                },
            );
            chunks = chunks.add(1);
            if (*__Cr_vector_Chunk_1a623::back(&raw mut (*this).chunks_)).len <= 0 {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor_i8(this: *mut Self, mut chunks: *mut *const i8) {
        *(this as *mut ScriptCompiler_ExternalSourceStream) = ScriptCompiler_ExternalSourceStream::new();
        (*this).base.base.vptr = &raw const ChunkSource_VTABLE.0.0.slots as *const rt::Table;
        (*this).chunks_ = __Cr_vector_Chunk_1a623::new();
        (*this).current_ = 0;
        loop {
            __Cr_vector_Chunk_1a623::__Cr_push_back_T_780bf(
                &raw mut (*this).chunks_,
                ChunkSource_Chunk {
                    ptr: *chunks as *const u8,
                    len: (size_of::<i8>() / size_of::<u8>())
                        .wrapping_mul(char_traits_i8::__Cr_length_i8_ptr_e0c70(*chunks)),
                },
            );
            chunks = chunks.add(1);
            if (*__Cr_vector_Chunk_1a623::back(&raw mut (*this).chunks_)).len <= 0 {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut chunks: *const i8) {
        *(this as *mut ScriptCompiler_ExternalSourceStream) = ScriptCompiler_ExternalSourceStream::new();
        (*this).base.base.vptr = &raw const ChunkSource_VTABLE.0.0.slots as *const rt::Table;
        (*this).chunks_ = __Cr_vector_Chunk_1a623::new();
        (*this).current_ = 0;
        loop {
            __Cr_vector_Chunk_1a623::__Cr_push_back_T_780bf(
                &raw mut (*this).chunks_,
                ChunkSource_Chunk { ptr: chunks as *const u8, len: rt::strlen(chunks) },
            );
            chunks = chunks.add(rt::strlen(chunks).wrapping_add(1));
            if (*__Cr_vector_Chunk_1a623::back(&raw mut (*this).chunks_)).len <= 0 {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor_u8_ptr(this: *mut Self, data: *const u8, char_size: usize, len: usize, extra_chunky: bool) {
        *(this as *mut ScriptCompiler_ExternalSourceStream) = ScriptCompiler_ExternalSourceStream::new();
        (*this).base.base.vptr = &raw const ChunkSource_VTABLE.0.0.slots as *const rt::Table;
        (*this).chunks_ = __Cr_vector_Chunk_1a623::new();
        (*this).current_ = 0;
        // If extra_chunky, we'll use increasingly large chunk sizes.  If not, we'll
        // have a single chunk of full length. Make sure that chunks are always
        // aligned to char-size though.
        let mut chunk_size: usize = if extra_chunky { char_size } else { len };
        let mut i: usize = 0;
        while i < len {
            __Cr_vector_Chunk_1a623::__Cr_push_back_T_780bf(
                &raw mut (*this).chunks_,
                ChunkSource_Chunk { ptr: data.add(i), len: chunk_size.min(len.wrapping_sub(i)) },
            );
            i = i.wrapping_add(chunk_size);
            chunk_size = chunk_size.wrapping_add(char_size);
        }
        __Cr_vector_Chunk_1a623::__Cr_push_back_T_780bf(
            &raw mut (*this).chunks_,
            ChunkSource_Chunk { ptr: std::ptr::null::<u8>(), len: 0 },
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_vector_u8_ref(this: *mut Self, chunks: *const vector_vector_u8) {
        *(this as *mut ScriptCompiler_ExternalSourceStream) = ScriptCompiler_ExternalSourceStream::new();
        (*this).base.base.vptr = &raw const ChunkSource_VTABLE.0.0.slots as *const rt::Table;
        (*this).chunks_ = __Cr_vector_Chunk_1a623::new();
        (*this).current_ = 0;
        for c in rt::each(vector_vector_u8::begin_const(chunks).__i_, vector_vector_u8::end_const(chunks).__i_) {
            __Cr_vector_Chunk_1a623::__Cr_push_back_T_780bf(
                &raw mut (*this).chunks_,
                ChunkSource_Chunk { ptr: vector_JsType::data_const(c), len: vector_JsType::size(c) },
            );
        }
        __Cr_vector_Chunk_1a623::__Cr_push_back_T_780bf(
            &raw mut (*this).chunks_,
            ChunkSource_Chunk { ptr: std::ptr::null::<u8>(), len: 0 },
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const ChunkSource_VTABLE.0.0.slots as *const rt::Table;
        __Cr_vector_Chunk_1a623::__Cr_dtor_6810b(&raw mut (*this).chunks_);
        ScriptCompiler_ExternalSourceStream::dtor(this as *mut ScriptCompiler_ExternalSourceStream);
    }

    #[inline]
    pub unsafe fn GetMoreData(this: *mut Self, src: *mut *const u8) -> usize {
        let v_1 = (*this).current_;
        (*this).current_ = v_1.wrapping_add(1);
        let next = __Cr_vector_Chunk_1a623::op_index(&raw mut (*this).chunks_, v_1);
        let chunk = rt::operator_new(rt::array_size::<u8>((*next).len, 0)) as *mut u8;
        if (*next).len > 0 {
            MemMove(chunk as *mut rt::c_void, (*next).ptr as *const rt::c_void, (*next).len);
        }
        *src = chunk;
        (*next).len
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkSource_Chunk {
    pub ptr: *const u8,
    pub len: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleChunkSource {
    pub base: ScriptCompiler_FlexibleExternalSourceStream,
    pub chunks_: __Cr_vector_Chunk_9d677,
    pub current_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleChunkSource_vtable {
    pub destroy: unsafe fn(*mut FlexibleChunkSource),
    pub delete: unsafe fn(*mut FlexibleChunkSource),
    pub GetNextChunk: unsafe fn(*mut FlexibleChunkSource) -> ScriptCompiler_FlexibleExternalSourceStream_Chunk,
}

impl rt::Destroy for FlexibleChunkSource {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlexibleChunkSource) { FlexibleChunkSource::dtor(this) }
}

pub static FlexibleChunkSource_VTABLE: rt::Const<(rt::VTable<FlexibleChunkSource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlexibleChunkSource_vtable {
            destroy: FlexibleChunkSource::dtor,
            delete: |p0| unsafe {
                FlexibleChunkSource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetNextChunk: FlexibleChunkSource::GetNextChunk,
        },
    },));

impl FlexibleChunkSource {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, chunks: *mut __Cr_vector_Chunk_9d677) {
        *(this as *mut ScriptCompiler_FlexibleExternalSourceStream) =
            ScriptCompiler_FlexibleExternalSourceStream::new();
        (*this).base.base.vptr = &raw const FlexibleChunkSource_VTABLE.0.0.slots as *const rt::Table;
        (*this).chunks_ = __Cr_vector_Chunk_9d677::__Cr_new_T_8c437(chunks);
        (*this).current_ = 0;
        if __Cr_vector_Chunk_9d677::empty(&raw const (*this).chunks_)
            || (*__Cr_vector_Chunk_9d677::back(&raw mut (*this).chunks_)).length_in_characters > 0
        {
            __Cr_vector_Chunk_9d677::__Cr_push_back_T_6da8b(
                &raw mut (*this).chunks_,
                &mut ScriptCompiler_FlexibleExternalSourceStream_Chunk::new(
                    std::ptr::null::<u8>(),
                    if __Cr_vector_Chunk_9d677::empty(&raw const (*this).chunks_) {
                        0
                    } else {
                        ScriptCompiler_FlexibleExternalSourceStream_Chunk::end_position(__Cr_vector_Chunk_9d677::back(
                            &raw mut (*this).chunks_,
                        ))
                    },
                    0,
                    script_compiler_flexible_external_source_stream_chunk_encoding::kOneByte,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FlexibleChunkSource_VTABLE.0.0.slots as *const rt::Table;
        __Cr_vector_Chunk_9d677::__Cr_dtor_6810b(&raw mut (*this).chunks_);
        ScriptCompiler_FlexibleExternalSourceStream::dtor(this as *mut ScriptCompiler_FlexibleExternalSourceStream);
    }

    #[inline]
    pub unsafe fn GetNextChunk(this: *mut Self) -> ScriptCompiler_FlexibleExternalSourceStream_Chunk {
        let v_1 = (*this).current_;
        (*this).current_ = v_1.wrapping_add(1);
        *__Cr_vector_Chunk_9d677::op_index(&raw mut (*this).chunks_, v_1)
    }
}

/// Checks that Lock() / Unlock() pairs are balanced. Not thread-safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockChecker {
    pub lock_depth_: i32,
}

impl LockChecker {
    #[inline]
    pub unsafe fn new() -> Self { Self { lock_depth_: 0 } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, (*this).lock_depth_);
        rt::check!(_cmp, V8_Fatal, c"0 == lock_depth_");
    }

    #[inline]
    pub unsafe fn Lock(this: *const Self) {
        (*(this as *mut Self)).lock_depth_ = (*(this as *mut Self)).lock_depth_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn Unlock(this: *const Self) {
        let _cmp = CmpGTImpl_i32_i32((*(this as *mut Self)).lock_depth_, 0);
        rt::check!(_cmp, V8_Fatal, c"lock_depth_ > 0");
        (*(this as *mut Self)).lock_depth_ = (*(this as *mut Self)).lock_depth_.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn IsLocked(this: *const Self) -> bool { (*(this as *mut Self)).lock_depth_ > 0 }

    #[inline]
    pub unsafe fn LockDepth(this: *const Self) -> i32 { (*(this as *mut Self)).lock_depth_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestExternalResource {
    pub base_ExternalStringResource: String__ExternalStringResource,
    pub base_LockChecker: LockChecker,
    pub data_: *mut u16,
    pub length_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestExternalResource_vtable {
    pub destroy: unsafe fn(*mut TestExternalResource),
    pub delete: unsafe fn(*mut TestExternalResource),
    pub IsCacheable: unsafe fn(*const TestExternalResource) -> bool,
    pub Unaccount: unsafe fn(*mut TestExternalResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const TestExternalResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const TestExternalResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut TestExternalResource),
    pub Lock: unsafe fn(*const TestExternalResource),
    pub Unlock: unsafe fn(*const TestExternalResource),
    pub data: unsafe fn(*const TestExternalResource) -> *const u16,
    pub length: unsafe fn(*const TestExternalResource) -> usize,
}

impl rt::Destroy for TestExternalResource {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestExternalResource) { TestExternalResource::dtor(this) }
}

pub static TestExternalResource_VTABLE: rt::Const<(rt::VTable<TestExternalResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestExternalResource_vtable {
            destroy: TestExternalResource::dtor,
            delete: |p0| unsafe {
                TestExternalResource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: TestExternalResource::IsCacheable,
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: TestExternalResource::Lock,
            Unlock: TestExternalResource::Unlock,
            data: TestExternalResource::data,
            length: TestExternalResource::length,
        },
    },));

impl TestExternalResource {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LockChecker::dtor(&raw mut (*this).base_LockChecker);
        String__ExternalStringResource::dtor(this as *mut String__ExternalStringResource);
    }

    #[inline]
    pub unsafe fn new(data: *mut u16, length: i32) -> Self {
        let mut this = Self {
            base_ExternalStringResource: String__ExternalStringResource::new(),
            base_LockChecker: LockChecker::new(),
            data_: data,
            length_: length as usize,
        };
        this.base_ExternalStringResource.base.vptr =
            &raw const TestExternalResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 {
        rt::check!(LockChecker::IsLocked(&raw const (*this).base_LockChecker), V8_Fatal, c"IsLocked()");
        (*this).data_
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }

    #[inline]
    pub unsafe fn IsCacheable(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn Lock(this: *const Self) { LockChecker::Lock(&raw const (*this).base_LockChecker); }

    #[inline]
    pub unsafe fn Unlock(this: *const Self) { LockChecker::Unlock(&raw const (*this).base_LockChecker); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestExternalOneByteResource {
    pub base_ExternalOneByteStringResource: String__ExternalOneByteStringResource,
    pub base_LockChecker: LockChecker,
    pub data_: *const i8,
    pub length_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestExternalOneByteResource_vtable {
    pub destroy: unsafe fn(*mut TestExternalOneByteResource),
    pub delete: unsafe fn(*mut TestExternalOneByteResource),
    pub IsCacheable: unsafe fn(*const TestExternalOneByteResource) -> bool,
    pub Unaccount: unsafe fn(*mut TestExternalOneByteResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const TestExternalOneByteResource) -> usize,
    pub EstimateSharedMemoryUsage: unsafe fn(
        *const TestExternalOneByteResource,
        *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ),
    pub Dispose: unsafe fn(*mut TestExternalOneByteResource),
    pub Lock: unsafe fn(*const TestExternalOneByteResource),
    pub Unlock: unsafe fn(*const TestExternalOneByteResource),
    pub data: unsafe fn(*const TestExternalOneByteResource) -> *const i8,
    pub length: unsafe fn(*const TestExternalOneByteResource) -> usize,
}

impl rt::Destroy for TestExternalOneByteResource {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestExternalOneByteResource) { TestExternalOneByteResource::dtor(this) }
}

pub static TestExternalOneByteResource_VTABLE: rt::Const<(rt::VTable<TestExternalOneByteResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestExternalOneByteResource_vtable {
            destroy: TestExternalOneByteResource::dtor,
            delete: |p0| unsafe {
                TestExternalOneByteResource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: TestExternalOneByteResource::IsCacheable,
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: TestExternalOneByteResource::Lock,
            Unlock: TestExternalOneByteResource::Unlock,
            data: TestExternalOneByteResource::data,
            length: TestExternalOneByteResource::length,
        },
    },));

impl TestExternalOneByteResource {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LockChecker::dtor(&raw mut (*this).base_LockChecker);
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn new(data: *const i8, length: usize) -> Self {
        let mut this = Self {
            base_ExternalOneByteStringResource: String__ExternalOneByteStringResource::new(),
            base_LockChecker: LockChecker::new(),
            data_: data,
            length_: length,
        };
        this.base_ExternalOneByteStringResource.base.vptr =
            &raw const TestExternalOneByteResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 {
        rt::check!(LockChecker::IsLocked(&raw const (*this).base_LockChecker), V8_Fatal, c"IsLocked()");
        (*this).data_
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }

    #[inline]
    pub unsafe fn IsCacheable(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn Lock(this: *const Self) { LockChecker::Lock(&raw const (*this).base_LockChecker); }

    #[inline]
    pub unsafe fn Unlock(this: *const Self) { LockChecker::Unlock(&raw const (*this).base_LockChecker); }
}

/// A test string with all lengths of utf-8 encodings.
/// 3x ascii again.
pub static unicode_utf8: rt::Const<[i8; 16]> =
    rt::Const::new([97, 98, 99, -61, -92, -30, -88, -96, -16, -97, -110, -87, 100, 101, 102, 0]);

pub static unicode_ucs2: rt::Const<[u16; 11]> =
    rt::Const::new([97, 98, 99, 228, 10784, 55357, 56489, 100, 101, 102, 0]);

pub unsafe fn NewExternalTwoByteStringFromResource(
    isolate: *mut crate::src::execution::isolate::Isolate,
    resource: *mut TestExternalResource,
) -> Handle<String_> {
    let factory = crate::src::execution::isolate::Isolate::factory(isolate);
    // String creation accesses the resource.
    TestExternalResource::Lock(resource);
    let uc16_string = Factory::NewExternalStringFromTwoByte(factory, resource as *mut String__ExternalStringResource)
        .ToHandleChecked();
    TestExternalResource::Unlock(resource);
    uc16_string
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8StreamAsciiOnly_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8StreamAsciiOnly_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_Utf8StreamAsciiOnly_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_Utf8StreamAsciiOnly_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_Utf8StreamAsciiOnly_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_Utf8StreamAsciiOnly_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_Utf8StreamAsciiOnly_Test),
    pub Setup: unsafe fn(*mut ScannerStreamsTest_Utf8StreamAsciiOnly_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_Utf8StreamAsciiOnly_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_Utf8StreamAsciiOnly_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_Utf8StreamAsciiOnly_Test_vtable {
        destroy: ScannerStreamsTest_Utf8StreamAsciiOnly_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_Utf8StreamAsciiOnly_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_Utf8StreamAsciiOnly_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_Utf8StreamAsciiOnly_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_Utf8StreamAsciiOnly_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut chunks: [*const i8; 4] = [c"abc".as_ptr(), c"def".as_ptr(), c"ghi".as_ptr(), rt::EMPTY.as_ptr()];
        rt::local!(chunk_source, ChunkSource);
        ChunkSource::ctor_i8(chunk_source, &raw mut chunks as *mut *const i8);
        let _chunk_source = rt::guard(chunk_source);
        let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
            &raw mut (*chunk_source).base.base,
            ScriptCompiler_StreamedSource::UTF8,
        ));
        let _stream = rt::guard(&raw mut stream);
        // Read the data without dying.
        let mut c: u32 = 0;
        loop {
            c = Utf16CharacterStream::Advance(stream.op_arrow());
            if c == Utf16CharacterStream::kEndOfInput {
                break;
            }
        }
    }
}

pub static ScannerStreamsTest_Utf8StreamAsciiOnly_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_Utf8StreamAsciiOnly_Test_test_info_() {
    *ScannerStreamsTest_Utf8StreamAsciiOnly_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_99e9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Utf8StreamAsciiOnly".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    192,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                192,
            ),
            unique_ptr_99e9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_Utf8StreamAsciiOnly_Test>>(
                    TestFactoryImpl::<ScannerStreamsTest_Utf8StreamAsciiOnly_Test>::internal_new_695ac(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_Utf8StreamAsciiOnly_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test),
    pub Setup: unsafe fn(
        *mut ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test_vtable {
        destroy: ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut chunks: [*const i8; 2] = [c"\xef\xbf\xbf\xef\xbf\xbf".as_ptr(), rt::EMPTY.as_ptr()];
        rt::local!(chunk_source, ChunkSource);
        ChunkSource::ctor_i8(chunk_source, &raw mut chunks as *mut *const i8);
        let _chunk_source = rt::guard(chunk_source);
        let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
            &raw mut (*chunk_source).base.base,
            ScriptCompiler_StreamedSource::UTF8,
        ));
        let _stream = rt::guard(&raw mut stream);
        // Read the correct character.
        let max = Utf16::kMaxNonSurrogateCharCode as u16;
        let _cmp = CmpEQImpl_u16(max, Utf16CharacterStream::Advance(stream.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"max == static_cast<uint32_t>(stream->Advance())");
        let _cmp = CmpEQImpl_u16(max, Utf16CharacterStream::Advance(stream.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"max == static_cast<uint32_t>(stream->Advance())");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Utf16CharacterStream::kEndOfInput,
            Utf16CharacterStream::Advance(stream.op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"i::Utf16CharacterStream::kEndOfInput == stream->Advance()");
    }
}

pub static ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test_test_info_() {
    *ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8fc3_58fc3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Utf8StreamMaxNonSurrogateCharCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                206,
            ),
            __Cr_unique_ptr_8fc3_58fc3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test>,
                >(TestFactoryImpl::<
                    ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test,
                >::internal_new_f52d8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_Utf8StreamMaxNonSurrogateCharCode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8StreamBOM_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8StreamBOM_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_Utf8StreamBOM_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_Utf8StreamBOM_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_Utf8StreamBOM_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_Utf8StreamBOM_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_Utf8StreamBOM_Test),
    pub Setup: unsafe fn(*mut ScannerStreamsTest_Utf8StreamBOM_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_Utf8StreamBOM_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_Utf8StreamBOM_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_Utf8StreamBOM_Test_vtable {
        destroy: ScannerStreamsTest_Utf8StreamBOM_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_Utf8StreamBOM_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_Utf8StreamBOM_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_Utf8StreamBOM_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_Utf8StreamBOM_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Construct test string w/ UTF-8 BOM (byte order mark)
        let mut data: [i8; 3 + rt::len(unicode_utf8.p())] =
            [-17, -69, -65, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        strncpy((&raw mut data as *mut i8).add(3), unicode_utf8.p() as *const i8, rt::len(unicode_utf8.p()));
        let mut chunks: [*const i8; 2] = [&raw mut data as *const i8, b"\0\0".as_ptr() as *const i8];
        rt::local!(chunk_source, ChunkSource);
        ChunkSource::ctor_i8(chunk_source, &raw mut chunks as *mut *const i8);
        let _chunk_source = rt::guard(chunk_source);
        let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
            &raw mut (*chunk_source).base.base,
            ScriptCompiler_StreamedSource::UTF8,
        ));
        let _stream = rt::guard(&raw mut stream);
        // Read the data without tripping over the BOM.
        let mut i: usize = 0;
        while *(unicode_ucs2.p() as *const u16).add(i) != 0 {
            let _cmp = CmpEQImpl_u16(
                *(unicode_ucs2.p() as *const u16).add(i),
                Utf16CharacterStream::Advance(stream.op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"unicode_ucs2[i] == stream->Advance()");
            i = i.wrapping_add(1);
        }
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Utf16CharacterStream::kEndOfInput,
            Utf16CharacterStream::Advance(stream.op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"v8::internal::Utf16CharacterStream::kEndOfInput == stream->Advance()");
        // Make sure seek works.
        Utf16CharacterStream::Seek(stream.op_arrow(), 0);
        let _cmp = CmpEQImpl_u16((*unicode_ucs2.p())[0], Utf16CharacterStream::Advance(stream.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"unicode_ucs2[0] == stream->Advance()");
        Utf16CharacterStream::Seek(stream.op_arrow(), 5);
        let _cmp = CmpEQImpl_u16((*unicode_ucs2.p())[5], Utf16CharacterStream::Advance(stream.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"unicode_ucs2[5] == stream->Advance()");
        // Try again, but make sure we have to seek 'backwards'.
        while Utf16CharacterStream::kEndOfInput != Utf16CharacterStream::Advance(stream.op_arrow()) {
            // Do nothing. We merely advance the stream to the end of its input.
        }
        Utf16CharacterStream::Seek(stream.op_arrow(), 5);
        let _cmp = CmpEQImpl_u16((*unicode_ucs2.p())[5], Utf16CharacterStream::Advance(stream.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"unicode_ucs2[5] == stream->Advance()");
    }
}

pub static ScannerStreamsTest_Utf8StreamBOM_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_Utf8StreamBOM_Test_test_info_() {
    *ScannerStreamsTest_Utf8StreamBOM_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9811);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Utf8StreamBOM".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    220,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                220,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                220,
            ),
            unique_ptr_9811::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_Utf8StreamBOM_Test>>(TestFactoryImpl::<
                        ScannerStreamsTest_Utf8StreamBOM_Test,
                    >::internal_new_e312b(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_Utf8StreamBOM_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8SplitBOM_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8SplitBOM_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_Utf8SplitBOM_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_Utf8SplitBOM_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_Utf8SplitBOM_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_Utf8SplitBOM_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_Utf8SplitBOM_Test),
    pub Setup: unsafe fn(*mut ScannerStreamsTest_Utf8SplitBOM_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_Utf8SplitBOM_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_Utf8SplitBOM_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_Utf8SplitBOM_Test_vtable {
        destroy: ScannerStreamsTest_Utf8SplitBOM_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_Utf8SplitBOM_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_Utf8SplitBOM_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_Utf8SplitBOM_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_Utf8SplitBOM_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Construct chunks with a BOM split into two chunks.
        let mut partial_bom: [i8; 3] = [-17, -69, 0];
        let mut data: [i8; 1 + rt::len(unicode_utf8.p())] = [-65, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        strncpy((&raw mut data as *mut i8).add(1), unicode_utf8.p() as *const i8, rt::len(unicode_utf8.p()));
        {
            let mut chunks: [*const i8; 3] =
                [&raw mut partial_bom as *const i8, &raw mut data as *const i8, b"\0\0".as_ptr() as *const i8];
            rt::local!(chunk_source, ChunkSource);
            ChunkSource::ctor_i8(chunk_source, &raw mut chunks as *mut *const i8);
            let _chunk_source = rt::guard(chunk_source);
            let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                &raw mut (*chunk_source).base.base,
                ScriptCompiler_StreamedSource::UTF8,
            ));
            let _stream = rt::guard(&raw mut stream);
            // Read the data without tripping over the BOM.
            let mut i: usize = 0;
            while *(unicode_ucs2.p() as *const u16).add(i) != 0 {
                let _cmp = CmpEQImpl_u16(
                    *(unicode_ucs2.p() as *const u16).add(i),
                    Utf16CharacterStream::Advance(stream.op_arrow()),
                );
                rt::check!(_cmp, V8_Fatal, c"unicode_ucs2[i] == stream->Advance()");
                i = i.wrapping_add(1);
            }
        }
        // And now with single-byte BOM chunks.
        let mut bom_byte_1: [i8; 2] = [-17, 0];
        let mut bom_byte_2: [i8; 2] = [-69, 0];
        {
            let mut chunks: [*const i8; 4] = [
                &raw mut bom_byte_1 as *const i8,
                &raw mut bom_byte_2 as *const i8,
                &raw mut data as *const i8,
                b"\0\0".as_ptr() as *const i8,
            ];
            rt::local!(chunk_source, ChunkSource);
            ChunkSource::ctor_i8(chunk_source, &raw mut chunks as *mut *const i8);
            let _chunk_source_2 = rt::guard(chunk_source);
            let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                &raw mut (*chunk_source).base.base,
                ScriptCompiler_StreamedSource::UTF8,
            ));
            let _stream_2 = rt::guard(&raw mut stream);
            // Read the data without tripping over the BOM.
            let mut i: usize = 0;
            while *(unicode_ucs2.p() as *const u16).add(i) != 0 {
                let _cmp = CmpEQImpl_u16(
                    *(unicode_ucs2.p() as *const u16).add(i),
                    Utf16CharacterStream::Advance(stream.op_arrow()),
                );
                rt::check!(_cmp, V8_Fatal, c"unicode_ucs2[i] == stream->Advance()");
                i = i.wrapping_add(1);
            }
        }
    }
}

pub static ScannerStreamsTest_Utf8SplitBOM_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_Utf8SplitBOM_Test_test_info_() {
    *ScannerStreamsTest_Utf8SplitBOM_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1939);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Utf8SplitBOM".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    252,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                252,
            ),
            unique_ptr_1939::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_Utf8SplitBOM_Test>>(TestFactoryImpl::<
                        ScannerStreamsTest_Utf8SplitBOM_Test,
                    >::internal_new_00747(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_Utf8SplitBOM_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8SplitMultiBOM_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8SplitMultiBOM_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_Utf8SplitMultiBOM_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_Utf8SplitMultiBOM_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_Utf8SplitMultiBOM_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_Utf8SplitMultiBOM_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_Utf8SplitMultiBOM_Test),
    pub Setup: unsafe fn(*mut ScannerStreamsTest_Utf8SplitMultiBOM_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_Utf8SplitMultiBOM_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_Utf8SplitMultiBOM_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_Utf8SplitMultiBOM_Test_vtable {
        destroy: ScannerStreamsTest_Utf8SplitMultiBOM_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_Utf8SplitMultiBOM_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_Utf8SplitMultiBOM_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_Utf8SplitMultiBOM_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_Utf8SplitMultiBOM_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Construct chunks with a split BOM followed by another split BOM.
        let mut chunks: [*const i8; 4] =
            [c"\xef\xbb".as_ptr(), c"\xbf\xef\xbb".as_ptr(), c"\xbf".as_ptr(), rt::EMPTY.as_ptr()];
        rt::local!(chunk_source, ChunkSource);
        ChunkSource::ctor_i8(chunk_source, &raw mut chunks as *mut *const i8);
        let _chunk_source = rt::guard(chunk_source);
        let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
            &raw mut (*chunk_source).base.base,
            ScriptCompiler_StreamedSource::UTF8,
        ));
        let _stream = rt::guard(&raw mut stream);
        // Read the data, ensuring we get exactly one of the two BOMs back.
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(0xFEFF, Utf16CharacterStream::Advance(stream.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"0xFEFF == stream->Advance()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Utf16CharacterStream::kEndOfInput,
            Utf16CharacterStream::Advance(stream.op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"i::Utf16CharacterStream::kEndOfInput == stream->Advance()");
    }
}

pub static ScannerStreamsTest_Utf8SplitMultiBOM_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_Utf8SplitMultiBOM_Test_test_info_() {
    *ScannerStreamsTest_Utf8SplitMultiBOM_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a5f7);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Utf8SplitMultiBOM".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        288,
                    );
                    t_2.live()
                },
                internal_GetTypeId_TestWithIsolate_417_8eb79(),
                SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                    288,
                ),
                SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                    288,
                ),
                unique_ptr_a5f7::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_Utf8SplitMultiBOM_Test>>(
                        TestFactoryImpl::<ScannerStreamsTest_Utf8SplitMultiBOM_Test>::internal_new_0e689(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ScannerStreamsTest_Utf8SplitMultiBOM_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8AdvanceUntil_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8AdvanceUntil_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_Utf8AdvanceUntil_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_Utf8AdvanceUntil_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_Utf8AdvanceUntil_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_Utf8AdvanceUntil_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_Utf8AdvanceUntil_Test),
    pub Setup: unsafe fn(*mut ScannerStreamsTest_Utf8AdvanceUntil_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_Utf8AdvanceUntil_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_Utf8AdvanceUntil_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_Utf8AdvanceUntil_Test_vtable {
        destroy: ScannerStreamsTest_Utf8AdvanceUntil_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_Utf8AdvanceUntil_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_Utf8AdvanceUntil_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_Utf8AdvanceUntil_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_Utf8AdvanceUntil_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test utf-8 advancing until a certain char.

        let line_term = b'\n' as i8;
        let kLen: usize = rt::len(unicode_utf8.p());
        rt::local!(data, [i8; 17]);
        strncpy(data as *mut i8, unicode_utf8.p() as *const i8, kLen);
        (*data)[15] = line_term;
        (*data)[16] = 0;
        {
            let mut chunks: [*const i8; 2] = [data as *const i8, b"\0\0".as_ptr() as *const i8];
            rt::local!(chunk_source, ChunkSource);
            ChunkSource::ctor_i8(chunk_source, &raw mut chunks as *mut *const i8);
            let _chunk_source = rt::guard(chunk_source);
            let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                &raw mut (*chunk_source).base.base,
                ScriptCompiler_StreamedSource::UTF8,
            ));
            let _stream = rt::guard(&raw mut stream);
            let res = Utf16CharacterStream::internal_AdvanceUntil_Lambda_Lambda_77_6e591(
                stream.op_arrow(),
                ScannerStreamsTest_Utf8AdvanceUntil_Test_TestBody_Lambda { _empty: 0 },
            ) as i32;
            let _cmp = CmpEQImpl_i8_i32_424(line_term, res);
            rt::check!(_cmp, V8_Fatal, c"line_term == res");
        }
    }
}

pub static ScannerStreamsTest_Utf8AdvanceUntil_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_Utf8AdvanceUntil_Test_test_info_() {
    *ScannerStreamsTest_Utf8AdvanceUntil_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9b96);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Utf8AdvanceUntil".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        301,
                    );
                    t_2.live()
                },
                internal_GetTypeId_TestWithIsolate_417_8eb79(),
                SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                    301,
                ),
                SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                    301,
                ),
                unique_ptr_9b96::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_Utf8AdvanceUntil_Test>>(
                        TestFactoryImpl::<ScannerStreamsTest_Utf8AdvanceUntil_Test>::internal_new_76418(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ScannerStreamsTest_Utf8AdvanceUntil_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8AdvanceUntil_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ScannerStreamsTest_Utf8AdvanceUntil_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c0_: i32) -> bool { IsLineTerminator(c0_ as u32) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test),
    pub Setup:
        unsafe fn(*mut ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_vtable {
        destroy: ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test if single advance and advanceUntil behave the same

        let mut data: [i8; 5] = [b'a' as i8, b'b' as i8, b'\n' as i8, b'c' as i8, 0];
        {
            let mut chunks: [*const i8; 2] = [&raw mut data as *const i8, b"\0\0".as_ptr() as *const i8];
            rt::local!(chunk_source_a, ChunkSource);
            ChunkSource::ctor_i8(chunk_source_a, &raw mut chunks as *mut *const i8);
            let _chunk_source_a = rt::guard(chunk_source_a);
            let mut stream_advance =
                unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                    &raw mut (*chunk_source_a).base.base,
                    ScriptCompiler_StreamedSource::UTF8,
                ));
            let _stream_advance = rt::guard(&raw mut stream_advance);
            rt::local!(chunk_source_au, ChunkSource);
            ChunkSource::ctor_i8(chunk_source_au, &raw mut chunks as *mut *const i8);
            let _chunk_source_au = rt::guard(chunk_source_au);
            let mut stream_advance_until =
                unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                    &raw mut (*chunk_source_au).base.base,
                    ScriptCompiler_StreamedSource::UTF8,
                ));
            let _stream_advance_until = rt::guard(&raw mut stream_advance_until);
            let mut au_c0_ = Utf16CharacterStream::internal_AdvanceUntil_Lambda_Lambda_77_4d9d1(
                stream_advance_until.op_arrow(),
                ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_TestBody_Lambda { _empty: 0 },
            ) as i32;
            let mut a_c0_ = b'0' as i32;
            while !IsLineTerminator(a_c0_ as u32) {
                a_c0_ = Utf16CharacterStream::Advance(stream_advance.op_arrow()) as i32;
            }
            // Check both advances methods have the same output
            let _cmp = base_CmpEQImpl_T_T_424_52daf(a_c0_, au_c0_);
            rt::check!(_cmp, V8_Fatal, c"a_c0_ == au_c0_");
            // Check if both set the cursor to the correct position by advancing both
            // streams by one character.
            a_c0_ = Utf16CharacterStream::Advance(stream_advance.op_arrow()) as i32;
            au_c0_ = Utf16CharacterStream::Advance(stream_advance_until.op_arrow()) as i32;
            let _cmp = base_CmpEQImpl_T_T_424_52daf(a_c0_, au_c0_);
            rt::check!(_cmp, V8_Fatal, c"a_c0_ == au_c0_");
        }
    }
}

pub static ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_test_info_() {
    *ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fccf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AdvanceMatchAdvanceUntil".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    324,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                324,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                324,
            ),
            unique_ptr_fccf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test>>(
                    TestFactoryImpl::<ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test>::internal_new_9be94(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c0_: i32) -> bool { IsLineTerminator(c0_ as u32) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test),
    pub Setup: unsafe fn(
        *mut ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_vtable {
        destroy: ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test utf-8 advancing until a certain char, crossing chunk boundaries.

        // Split the test string at each byte and pass it to the stream. This way,
        // we'll have a split at each possible boundary.
        let len: usize = 15;
        rt::local!(buffer, [i8; rt::len(unicode_utf8.p()) + 4]);
        for i in 1..len {
            // Copy source string into buffer, splitting it at i.
            // Then add three chunks, 0..i-1, i..strlen-1, empty.
            rt::memcpy(buffer as *mut rt::c_void, unicode_utf8.p() as *const rt::c_void, i);
            rt::memcpy(
                (buffer as *mut i8).add(i).add(1) as *mut rt::c_void,
                (unicode_utf8.p() as *const i8).add(i) as *const rt::c_void,
                len.wrapping_sub(i),
            );
            *(buffer as *mut i8).add(i) = 0;
            *(buffer as *mut i8).add(len.wrapping_add(1)) = b'\n' as i8;
            *(buffer as *mut i8).add(len.wrapping_add(2)) = 0;
            *(buffer as *mut i8).add(len.wrapping_add(3)) = 0;
            let mut chunks: [*const i8; 3] = [
                buffer as *const i8,
                (buffer as *mut i8).add(i).add(1) as *const i8,
                (buffer as *mut i8).add(len).add(2) as *const i8,
            ];
            rt::local!(chunk_source, ChunkSource);
            ChunkSource::ctor_i8(chunk_source, &raw mut chunks as *mut *const i8);
            let _chunk_source = rt::guard(chunk_source);
            let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                &raw mut (*chunk_source).base.base,
                ScriptCompiler_StreamedSource::UTF8,
            ));
            let _stream = rt::guard(&raw mut stream);
            let res = Utf16CharacterStream::internal_AdvanceUntil_Lambda_Lambda_77_b6c83(
                stream.op_arrow(),
                ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_TestBody_Lambda { _empty: 0 },
            ) as i32;
            let _cmp = CmpEQImpl_i8_i32_424(*(buffer as *mut i8).add(len.wrapping_add(1)), res);
            rt::check!(_cmp, V8_Fatal, c"buffer[len + 1] == res");
        }
    }
}

pub static ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_test_info_() {
    *ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1727);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Utf8AdvanceUntilOverChunkBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    361,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                361,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                361,
            ),
            unique_ptr_1727::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test>,
                >(TestFactoryImpl::<
                    ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test,
                >::internal_new_a3235());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c0_: i32) -> bool { IsLineTerminator(c0_ as u32) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8ChunkBoundaries_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8ChunkBoundaries_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_Utf8ChunkBoundaries_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_Utf8ChunkBoundaries_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_Utf8ChunkBoundaries_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_Utf8ChunkBoundaries_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_Utf8ChunkBoundaries_Test),
    pub Setup: unsafe fn(*mut ScannerStreamsTest_Utf8ChunkBoundaries_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_Utf8ChunkBoundaries_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_Utf8ChunkBoundaries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_Utf8ChunkBoundaries_Test_vtable {
        destroy: ScannerStreamsTest_Utf8ChunkBoundaries_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_Utf8ChunkBoundaries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_Utf8ChunkBoundaries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_Utf8ChunkBoundaries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_Utf8ChunkBoundaries_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test utf-8 parsing at chunk boundaries.

        // Split the test string at each byte and pass it to the stream. This way,
        // we'll have a split at each possible boundary.
        let len: usize = 15;
        rt::local!(buffer, [i8; rt::len(unicode_utf8.p()) + 3]);
        for i in 1..len {
            // Copy source string into buffer, splitting it at i.
            // Then add three chunks, 0..i-1, i..strlen-1, empty.
            rt::memcpy(buffer as *mut rt::c_void, unicode_utf8.p() as *const rt::c_void, i);
            rt::memcpy(
                (buffer as *mut i8).add(i).add(1) as *mut rt::c_void,
                (unicode_utf8.p() as *const i8).add(i) as *const rt::c_void,
                len.wrapping_sub(i),
            );
            *(buffer as *mut i8).add(i) = 0;
            *(buffer as *mut i8).add(len.wrapping_add(1)) = 0;
            *(buffer as *mut i8).add(len.wrapping_add(2)) = 0;
            let mut chunks: [*const i8; 3] = [
                buffer as *const i8,
                (buffer as *mut i8).add(i).add(1) as *const i8,
                (buffer as *mut i8).add(len).add(2) as *const i8,
            ];
            rt::local!(chunk_source, ChunkSource);
            ChunkSource::ctor_i8(chunk_source, &raw mut chunks as *mut *const i8);
            let _chunk_source = rt::guard(chunk_source);
            let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                &raw mut (*chunk_source).base.base,
                ScriptCompiler_StreamedSource::UTF8,
            ));
            let _stream = rt::guard(&raw mut stream);
            let mut j: usize = 0;
            while *(unicode_ucs2.p() as *const u16).add(j) != 0 {
                let _cmp = CmpEQImpl_u16(
                    *(unicode_ucs2.p() as *const u16).add(j),
                    Utf16CharacterStream::Advance(stream.op_arrow()),
                );
                rt::check!(_cmp, V8_Fatal, c"unicode_ucs2[j] == stream->Advance()");
                j = j.wrapping_add(1);
            }
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Utf16CharacterStream::kEndOfInput,
                Utf16CharacterStream::Advance(stream.op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"v8::internal::Utf16CharacterStream::kEndOfInput == stream->Advance()");
        }
    }
}

pub static ScannerStreamsTest_Utf8ChunkBoundaries_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_Utf8ChunkBoundaries_Test_test_info_() {
    *ScannerStreamsTest_Utf8ChunkBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e3ed);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Utf8ChunkBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    390,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                390,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                390,
            ),
            unique_ptr_e3ed::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_Utf8ChunkBoundaries_Test>>(
                    TestFactoryImpl::<ScannerStreamsTest_Utf8ChunkBoundaries_Test>::internal_new_72851(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_Utf8ChunkBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8SingleByteChunks_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Utf8SingleByteChunks_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_Utf8SingleByteChunks_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_Utf8SingleByteChunks_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_Utf8SingleByteChunks_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_Utf8SingleByteChunks_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_Utf8SingleByteChunks_Test),
    pub Setup: unsafe fn(*mut ScannerStreamsTest_Utf8SingleByteChunks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_Utf8SingleByteChunks_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_Utf8SingleByteChunks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_Utf8SingleByteChunks_Test_vtable {
        destroy: ScannerStreamsTest_Utf8SingleByteChunks_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_Utf8SingleByteChunks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_Utf8SingleByteChunks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_Utf8SingleByteChunks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_Utf8SingleByteChunks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Have each byte as a single-byte chunk.
        let len: usize = 15;
        rt::local!(buffer, [i8; rt::len(unicode_utf8.p()) + 4]);
        for i in 1..len.wrapping_sub(1) {
            // Copy source string into buffer, make a single-byte chunk at i.
            rt::memcpy(buffer as *mut rt::c_void, unicode_utf8.p() as *const rt::c_void, i);
            rt::memcpy(
                (buffer as *mut i8).add(i).add(3) as *mut rt::c_void,
                (unicode_utf8.p() as *const i8).add(i).add(1) as *const rt::c_void,
                len.wrapping_sub(i).wrapping_sub(1),
            );
            *(buffer as *mut i8).add(i) = 0;
            *(buffer as *mut i8).add(i.wrapping_add(1)) = *(unicode_utf8.p() as *const i8).add(i);
            *(buffer as *mut i8).add(i.wrapping_add(2)) = 0;
            *(buffer as *mut i8).add(len.wrapping_add(2)) = 0;
            *(buffer as *mut i8).add(len.wrapping_add(3)) = 0;
            let mut chunks: [*const i8; 4] = [
                buffer as *const i8,
                (buffer as *mut i8).add(i).add(1) as *const i8,
                (buffer as *mut i8).add(i).add(3) as *const i8,
                (buffer as *mut i8).add(len).add(3) as *const i8,
            ];
            rt::local!(chunk_source, ChunkSource);
            ChunkSource::ctor_i8(chunk_source, &raw mut chunks as *mut *const i8);
            let _chunk_source = rt::guard(chunk_source);
            let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                &raw mut (*chunk_source).base.base,
                ScriptCompiler_StreamedSource::UTF8,
            ));
            let _stream = rt::guard(&raw mut stream);
            let mut j: usize = 0;
            while *(unicode_ucs2.p() as *const u16).add(j) != 0 {
                let _cmp = CmpEQImpl_u16(
                    *(unicode_ucs2.p() as *const u16).add(j),
                    Utf16CharacterStream::Advance(stream.op_arrow()),
                );
                rt::check!(_cmp, V8_Fatal, c"unicode_ucs2[j] == stream->Advance()");
                j = j.wrapping_add(1);
            }
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Utf16CharacterStream::kEndOfInput,
                Utf16CharacterStream::Advance(stream.op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"v8::internal::Utf16CharacterStream::kEndOfInput == stream->Advance()");
        }
    }
}

pub static ScannerStreamsTest_Utf8SingleByteChunks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_Utf8SingleByteChunks_Test_test_info_() {
    *ScannerStreamsTest_Utf8SingleByteChunks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b3d1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Utf8SingleByteChunks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    420,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                420,
            ),
            unique_ptr_b3d1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_Utf8SingleByteChunks_Test>>(
                    TestFactoryImpl::<ScannerStreamsTest_Utf8SingleByteChunks_Test>::internal_new_128cd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_Utf8SingleByteChunks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

pub unsafe fn TestCharacterStream(
    reference: *const i8,
    stream: *mut Utf16CharacterStream,
    length: u32,
    start: u32,
    end: u32,
) {
    // Read streams one char at a time
    let mut i = start;
    while i < end {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(i as i32, Utf16CharacterStream::pos(stream) as i32);
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(i) == static_cast<int>(stream->pos())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            *reference.offset(i as isize) as i32,
            Utf16CharacterStream::Advance(stream) as i32,
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(reference[i]) == static_cast<int>(stream->Advance())");
        i = i.wrapping_add(1);
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(end as i32, Utf16CharacterStream::pos(stream) as i32);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int>(end) == static_cast<int>(stream->pos())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        Utf16CharacterStream::kEndOfInput as i32,
        Utf16CharacterStream::Advance(stream) as i32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int>(i::Utf16CharacterStream::kEndOfInput) == static_cast<int>(stream->Advance())"
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(end.wrapping_add(1) as i32, Utf16CharacterStream::pos(stream) as i32);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int>(end + 1) == static_cast<int>(stream->pos())");
    Utf16CharacterStream::Back(stream);
    // Pushback, re-read, pushback again.
    while i > end / 4 {
        let c0 = *reference.offset(i.wrapping_sub(1) as isize) as i32;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(i as i32, Utf16CharacterStream::pos(stream) as i32);
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(i) == static_cast<int>(stream->pos())");
        Utf16CharacterStream::Back(stream);
        i = i.wrapping_sub(1);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(i as i32, Utf16CharacterStream::pos(stream) as i32);
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(i) == static_cast<int>(stream->pos())");
        let c1 = Utf16CharacterStream::Advance(stream) as i32;
        i = i.wrapping_add(1);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(i as i32, Utf16CharacterStream::pos(stream) as i32);
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(i) == static_cast<int>(stream->pos())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(c0, c1);
        rt::check!(_cmp, V8_Fatal, c"c0 == c1");
        Utf16CharacterStream::Back(stream);
        i = i.wrapping_sub(1);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(i as i32, Utf16CharacterStream::pos(stream) as i32);
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(i) == static_cast<int>(stream->pos())");
    }
    // Seek + read streams one char at a time.
    let halfway = end / 2;
    Utf16CharacterStream::Seek(
        stream,
        Utf16CharacterStream::pos(stream).wrapping_add(halfway as usize).wrapping_sub(i as usize),
    );
    i = halfway;
    while i < end {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(i as i32, Utf16CharacterStream::pos(stream) as i32);
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(i) == static_cast<int>(stream->pos())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            *reference.offset(i as isize) as i32,
            Utf16CharacterStream::Advance(stream) as i32,
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(reference[i]) == static_cast<int>(stream->Advance())");
        i = i.wrapping_add(1);
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(i as i32, Utf16CharacterStream::pos(stream) as i32);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int>(i) == static_cast<int>(stream->pos())");
    rt::check!(
        Scanner::IsInvalid(Utf16CharacterStream::Advance(stream)),
        V8_Fatal,
        c"i::Scanner::IsInvalid(stream->Advance())"
    );
    // Seek back, then seek beyond end of stream.
    Utf16CharacterStream::Seek(stream, start as usize);
    if start < length {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Utf16CharacterStream::Advance(stream) as i32,
            *reference.offset(start as isize) as i32,
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(stream->Advance()) == static_cast<int>(reference[start])");
    } else {
        rt::check!(
            Scanner::IsInvalid(Utf16CharacterStream::Advance(stream)),
            V8_Fatal,
            c"i::Scanner::IsInvalid(stream->Advance())"
        );
    }
    Utf16CharacterStream::Seek(stream, length.wrapping_add(5) as usize);
    rt::check!(
        Scanner::IsInvalid(Utf16CharacterStream::Advance(stream)),
        V8_Fatal,
        c"i::Scanner::IsInvalid(stream->Advance())"
    );
}

pub unsafe fn TestCloneCharacterStream(reference: *const i8, stream: *mut Utf16CharacterStream, length: u32) {
    // Test original stream through to the end.
    TestCharacterStream(reference, stream, length, 0, length);
    // Clone the stream after it completes.
    let mut clone: unique_ptr_Utf16CharacterStream =
        ((**(stream as *const *const Utf16CharacterStream_vtable)).Clone_)(stream);
    let _clone = rt::guard(&raw mut clone);
    // Test that the clone through to the end.
    TestCharacterStream(reference, clone.get(), length, 0, length);
    // Rewind original stream to a third.
    Utf16CharacterStream::Seek(stream, (length / 3) as usize);
    // Rewind clone stream to two thirds.
    Utf16CharacterStream::Seek(clone.op_arrow(), (2u32.wrapping_mul(length) / 3) as usize);
    // Test seeking clone didn't affect original stream.
    TestCharacterStream(reference, stream, length, length / 3, length);
    // Test seeking original stream didn't affect clone.
    TestCharacterStream(reference, clone.get(), length, 2u32.wrapping_mul(length) / 3, length);
}

pub unsafe fn TestCharacterStreams(one_byte_source: *const i8, length: u32, start: u32, mut end: u32) {
    if end == 0 {
        end = length;
    }
    let isolate = Isolate::GetCurrent() as *mut crate::src::execution::isolate::Isolate;
    let factory = crate::src::execution::isolate::Isolate::factory(isolate);
    // 2-byte external string
    let mut uc16_buffer =
        unique_ptr_u16_array::new_445(rt::operator_new(rt::array_size::<u16>(length as usize, 0)) as *mut u16);
    let _uc16_buffer = rt::guard(&raw mut uc16_buffer);
    let two_byte_vector = base_Vector_d161b::<u16>::new_T_usize(uc16_buffer.get(), length as i32 as usize);
    {
        for i in 0..length {
            *uc16_buffer.__Cr_op_index_usize_const_49957(i as usize) = *one_byte_source.offset(i as isize) as u16;
        }
        let mut resource = TestExternalResource::new(uc16_buffer.get(), length as i32);
        let _resource = rt::guard(&raw mut resource);
        let uc16_string = NewExternalTwoByteStringFromResource(isolate, &raw mut resource);
        let mut uc16_stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_i32(
            isolate,
            uc16_string,
            start as i32,
            end as i32,
        ));
        let _uc16_stream = rt::guard(&raw mut uc16_stream);
        TestCharacterStream(one_byte_source, uc16_stream.get(), length, start, end);
        // This avoids the GC from trying to free a stack allocated resource.
        if IsExternalString_Tagged_HeapObject(uc16_string.internal_op_deref_const_a21ff().base) {
            ExternalString::ReleaseResourceForTesting(
                internal_Cast_T_SourceLocation_520_d4b93::<String_, ExternalString>(
                    uc16_string,
                    SourceLocation::CurrentIfDebug(),
                )
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                isolate,
            );
        }
    }
    // 1-byte external string
    let one_byte_vector = OneByteVector_usize(one_byte_source, length as i32 as usize);
    let one_byte_string = FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
        factory as *mut FactoryBase<Factory>,
        one_byte_vector,
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    {
        let mut one_byte_resource = TestExternalOneByteResource::new(one_byte_source, length as usize);
        let _one_byte_resource = rt::guard(&raw mut one_byte_resource);
        let ext_one_byte_string = Factory::NewExternalStringFromOneByte(
            factory,
            &raw mut one_byte_resource as *mut String__ExternalOneByteStringResource,
        )
        .ToHandleChecked();
        let mut one_byte_stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_i32(
            isolate,
            ext_one_byte_string,
            start as i32,
            end as i32,
        ));
        let _one_byte_stream = rt::guard(&raw mut one_byte_stream);
        TestCharacterStream(one_byte_source, one_byte_stream.get(), length, start, end);
        // This avoids the GC from trying to free a stack allocated resource.
        if IsExternalString_Tagged_HeapObject(ext_one_byte_string.internal_op_deref_const_a21ff().base) {
            ExternalString::ReleaseResourceForTesting(
                internal_Cast_T_SourceLocation_520_d4b93::<String_, ExternalString>(
                    ext_one_byte_string,
                    SourceLocation::CurrentIfDebug(),
                )
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                isolate,
            );
        }
    }
    // 1-byte generic i::String
    {
        let mut string_stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_i32(
            isolate,
            one_byte_string,
            start as i32,
            end as i32,
        ));
        let _string_stream = rt::guard(&raw mut string_stream);
        TestCharacterStream(one_byte_source, string_stream.get(), length, start, end);
    }
    // 2-byte generic i::String
    {
        let two_byte_string =
            Factory::NewStringFromTwoByte(factory, two_byte_vector, allocation_type::kYoung).ToHandleChecked();
        let mut two_byte_string_stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_i32(
            isolate,
            two_byte_string,
            start as i32,
            end as i32,
        ));
        let _two_byte_string_stream = rt::guard(&raw mut two_byte_string_stream);
        TestCharacterStream(one_byte_source, two_byte_string_stream.get(), length, start, end);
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
        rt::local!(single_chunk, ChunkSource);
        ChunkSource::ctor_u8_ptr(single_chunk, data, 1, rt::ptr_diff(data_end, data) as usize, false);
        let _single_chunk = rt::guard(single_chunk);
        let mut one_byte_streaming_stream =
            unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                &raw mut (*single_chunk).base.base,
                ScriptCompiler_StreamedSource::ONE_BYTE,
            ));
        let _one_byte_streaming_stream = rt::guard(&raw mut one_byte_streaming_stream);
        TestCharacterStream(one_byte_source, one_byte_streaming_stream.get(), length, start, end);
        rt::local!(many_chunks, ChunkSource);
        ChunkSource::ctor_u8_ptr(many_chunks, data, 1, rt::ptr_diff(data_end, data) as usize, true);
        let _many_chunks = rt::guard(many_chunks);
        unique_ptr_Utf16CharacterStream::reset_Utf16CharacterStream_ptr(
            &raw mut one_byte_streaming_stream,
            ScannerStream::For_ExternalSourceStreamBase_ptr(
                &raw mut (*many_chunks).base.base,
                ScriptCompiler_StreamedSource::ONE_BYTE,
            ),
        );
        TestCharacterStream(one_byte_source, one_byte_streaming_stream.get(), length, start, end);
    }
    // UTF-8 streaming stream, single + many chunks.
    {
        let data = one_byte_vector.begin();
        let data_end = one_byte_vector.end();
        rt::local!(chunks, ChunkSource);
        ChunkSource::ctor_u8_ptr(chunks, data, 1, rt::ptr_diff(data_end, data) as usize, false);
        let _chunks = rt::guard(chunks);
        let mut utf8_streaming_stream =
            unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                &raw mut (*chunks).base.base,
                ScriptCompiler_StreamedSource::UTF8,
            ));
        let _utf8_streaming_stream = rt::guard(&raw mut utf8_streaming_stream);
        TestCharacterStream(one_byte_source, utf8_streaming_stream.get(), length, start, end);
        rt::local!(many_chunks, ChunkSource);
        ChunkSource::ctor_u8_ptr(many_chunks, data, 1, rt::ptr_diff(data_end, data) as usize, true);
        let _many_chunks_2 = rt::guard(many_chunks);
        unique_ptr_Utf16CharacterStream::reset_Utf16CharacterStream_ptr(
            &raw mut utf8_streaming_stream,
            ScannerStream::For_ExternalSourceStreamBase_ptr(
                &raw mut (*many_chunks).base.base,
                ScriptCompiler_StreamedSource::UTF8,
            ),
        );
        TestCharacterStream(one_byte_source, utf8_streaming_stream.get(), length, start, end);
    }
    // 2-byte streaming stream, single + many chunks.
    {
        let data = two_byte_vector.begin() as *const u8;
        let data_end = two_byte_vector.end() as *const u8;
        rt::local!(chunks, ChunkSource);
        ChunkSource::ctor_u8_ptr(chunks, data, 2, rt::ptr_diff(data_end, data) as usize, false);
        let _chunks_2 = rt::guard(chunks);
        let mut two_byte_streaming_stream =
            unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                &raw mut (*chunks).base.base,
                ScriptCompiler_StreamedSource::TWO_BYTE,
            ));
        let _two_byte_streaming_stream = rt::guard(&raw mut two_byte_streaming_stream);
        TestCharacterStream(one_byte_source, two_byte_streaming_stream.get(), length, start, end);
        rt::local!(many_chunks, ChunkSource);
        ChunkSource::ctor_u8_ptr(many_chunks, data, 2, rt::ptr_diff(data_end, data) as usize, true);
        let _many_chunks_3 = rt::guard(many_chunks);
        unique_ptr_Utf16CharacterStream::reset_Utf16CharacterStream_ptr(
            &raw mut two_byte_streaming_stream,
            ScannerStream::For_ExternalSourceStreamBase_ptr(
                &raw mut (*many_chunks).base.base,
                ScriptCompiler_StreamedSource::TWO_BYTE,
            ),
        );
        TestCharacterStream(one_byte_source, two_byte_streaming_stream.get(), length, start, end);
    }
    // Flexible UTF-16 streaming stream: pure 1-byte chunks
    {
        let data = one_byte_vector.begin();
        let data_end = one_byte_vector.end();
        let mut chunks = __Cr_vector_Chunk_9d677::new();
        let _chunks_3 = rt::guard(&raw mut chunks);
        __Cr_vector_Chunk_9d677::__Cr_push_back_T_6da8b(
            &raw mut chunks,
            &mut ScriptCompiler_FlexibleExternalSourceStream_Chunk::new(
                data,
                0,
                rt::ptr_diff(data_end, data) as usize,
                script_compiler_flexible_external_source_stream_chunk_encoding::kOneByte,
            ),
        );
        rt::local!(single_chunk, FlexibleChunkSource);
        {
            rt::temp!(t_2, __Cr_vector_Chunk_9d677);
            __Cr_vector_Chunk_9d677::__Cr_ctor_T_44dc3::<28>(t_2.p(), &raw const chunks);
            FlexibleChunkSource::ctor(single_chunk, t_2.live());
        }
        let _single_chunk_2 = rt::guard(single_chunk);
        let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
            &raw mut (*single_chunk).base.base,
            ScriptCompiler_StreamedSource::FLEXIBLE_UTF16,
        ));
        let _stream = rt::guard(&raw mut stream);
        TestCharacterStream(one_byte_source, stream.get(), length, start, end);
        let mut many_chunks_vec = __Cr_vector_Chunk_9d677::new();
        let _many_chunks_vec = rt::guard(&raw mut many_chunks_vec);
        let mut chunk_size: usize = 1;
        let mut i: usize = 0;
        while i < length as usize {
            let len = chunk_size.min((length as usize).wrapping_sub(i));
            __Cr_vector_Chunk_9d677::__Cr_push_back_T_6da8b(
                &raw mut many_chunks_vec,
                &mut ScriptCompiler_FlexibleExternalSourceStream_Chunk::new(
                    data.add(i),
                    i,
                    len,
                    script_compiler_flexible_external_source_stream_chunk_encoding::kOneByte,
                ),
            );
            i = i.wrapping_add(chunk_size);
            chunk_size = chunk_size.wrapping_add(1);
        }
        rt::local!(many_chunks, FlexibleChunkSource);
        {
            rt::temp!(t_3, __Cr_vector_Chunk_9d677);
            __Cr_vector_Chunk_9d677::__Cr_ctor_T_44dc3::<28>(t_3.p(), &raw const many_chunks_vec);
            FlexibleChunkSource::ctor(many_chunks, t_3.live());
        }
        let _many_chunks_4 = rt::guard(many_chunks);
        unique_ptr_Utf16CharacterStream::reset_Utf16CharacterStream_ptr(
            &raw mut stream,
            ScannerStream::For_ExternalSourceStreamBase_ptr(
                &raw mut (*many_chunks).base.base,
                ScriptCompiler_StreamedSource::FLEXIBLE_UTF16,
            ),
        );
        TestCharacterStream(one_byte_source, stream.get(), length, start, end);
    }
    // Flexible UTF-16 streaming stream: pure 2-byte chunks
    {
        let mut chunks = __Cr_vector_Chunk_9d677::new();
        let _chunks_4 = rt::guard(&raw mut chunks);
        __Cr_vector_Chunk_9d677::__Cr_push_back_T_6da8b(
            &raw mut chunks,
            &mut ScriptCompiler_FlexibleExternalSourceStream_Chunk::new(
                two_byte_vector.begin() as *const u8,
                0,
                length as usize,
                script_compiler_flexible_external_source_stream_chunk_encoding::kTwoByte,
            ),
        );
        rt::local!(single_chunk, FlexibleChunkSource);
        {
            rt::temp!(t_4, __Cr_vector_Chunk_9d677);
            __Cr_vector_Chunk_9d677::__Cr_ctor_T_44dc3::<28>(t_4.p(), &raw const chunks);
            FlexibleChunkSource::ctor(single_chunk, t_4.live());
        }
        let _single_chunk_3 = rt::guard(single_chunk);
        let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
            &raw mut (*single_chunk).base.base,
            ScriptCompiler_StreamedSource::FLEXIBLE_UTF16,
        ));
        let _stream_2 = rt::guard(&raw mut stream);
        TestCharacterStream(one_byte_source, stream.get(), length, start, end);
    }
    // Flexible UTF-16 streaming stream: alternating mixed chunks
    {
        let mut chunks = __Cr_vector_Chunk_9d677::new();
        let _chunks_5 = rt::guard(&raw mut chunks);
        let mut i: usize = 0;
        while i < length as usize {
            let chunk_len = (length as usize).wrapping_sub(i).min(2);
            let encoding: ScriptCompiler_FlexibleExternalSourceStream_ChunkEncoding = if i % 4 == 0 {
                script_compiler_flexible_external_source_stream_chunk_encoding::kOneByte
            } else {
                script_compiler_flexible_external_source_stream_chunk_encoding::kTwoByte
            };
            let chunk_data: *const u8 =
                if encoding == script_compiler_flexible_external_source_stream_chunk_encoding::kOneByte {
                    one_byte_vector.begin().add(i)
                } else {
                    two_byte_vector.begin().add(i) as *const u8
                };
            __Cr_vector_Chunk_9d677::__Cr_push_back_T_6da8b(
                &raw mut chunks,
                &mut ScriptCompiler_FlexibleExternalSourceStream_Chunk::new(chunk_data, i, chunk_len, encoding),
            );
            i = i.wrapping_add(chunk_len);
        }
        rt::local!(mixed_chunks, FlexibleChunkSource);
        {
            rt::temp!(t_5, __Cr_vector_Chunk_9d677);
            __Cr_vector_Chunk_9d677::__Cr_ctor_T_44dc3::<28>(t_5.p(), &raw const chunks);
            FlexibleChunkSource::ctor(mixed_chunks, t_5.live());
        }
        let _mixed_chunks = rt::guard(mixed_chunks);
        let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
            &raw mut (*mixed_chunks).base.base,
            ScriptCompiler_StreamedSource::FLEXIBLE_UTF16,
        ));
        let _stream_3 = rt::guard(&raw mut stream);
        TestCharacterStream(one_byte_source, stream.get(), length, start, end);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_CharacterStreams_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_CharacterStreams_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_CharacterStreams_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_CharacterStreams_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_CharacterStreams_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_CharacterStreams_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_CharacterStreams_Test),
    pub Setup: unsafe fn(*mut ScannerStreamsTest_CharacterStreams_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_CharacterStreams_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_CharacterStreams_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_CharacterStreams_Test_vtable {
        destroy: ScannerStreamsTest_CharacterStreams_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_CharacterStreams_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_CharacterStreams_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_CharacterStreams_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_CharacterStreams_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handles = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let context = Context::New(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        TestCharacterStreams(c"abcdefghi".as_ptr(), 9, 0, 0);
        TestCharacterStreams(b"abc\0\n\r\x7f\0".as_ptr() as *const i8, 7, 0, 0);
        TestCharacterStreams(b"\0\0".as_ptr() as *const i8, 1, 0, 0);
        TestCharacterStreams(rt::EMPTY.as_ptr(), 0, 0, 0);
        // 4k large buffer.
        rt::local!(buffer, [i8; 4097]);
        let mut i: u32 = 0;
        while (i as usize) < rt::len(buffer) {
            *(buffer as *mut i8).offset(i as isize) = (i & 0x7F) as i8;
            i = i.wrapping_add(1);
        }
        (*buffer)[4096] = 0;
        TestCharacterStreams(buffer as *const i8, (rt::len(buffer) - 1) as u32, 0, 0);
        TestCharacterStreams(buffer as *const i8, (rt::len(buffer) - 1) as u32, 576, 3298);
    }
}

pub static ScannerStreamsTest_CharacterStreams_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_CharacterStreams_Test_test_info_() {
    *ScannerStreamsTest_CharacterStreams_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_b56f);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CharacterStreams".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        728,
                    );
                    t_2.live()
                },
                internal_GetTypeId_TestWithIsolate_417_8eb79(),
                SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                    728,
                ),
                SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                    728,
                ),
                unique_ptr_b56f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_CharacterStreams_Test>>(
                        TestFactoryImpl::<ScannerStreamsTest_CharacterStreams_Test>::internal_new_241e0(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ScannerStreamsTest_CharacterStreams_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

/// Regression test for crbug.com/651333. Read invalid utf-8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Regress651333_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Regress651333_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_Regress651333_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_Regress651333_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_Regress651333_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_Regress651333_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_Regress651333_Test),
    pub Setup: unsafe fn(*mut ScannerStreamsTest_Regress651333_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_Regress651333_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_Regress651333_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_Regress651333_Test_vtable {
        destroy: ScannerStreamsTest_Regress651333_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_Regress651333_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_Regress651333_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_Regress651333_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_Regress651333_Test_VTABLE.0.0.slots as *const rt::Table;
        // Regression test for crbug.com/651333. Read invalid utf-8.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Run the test for all sub-strings 0..N of bytes, to make sure we hit the
        // error condition in and at chunk boundaries.
        let mut len: usize = 0;
        while len < rt::len(ScannerStreamsTest_Regress651333_Test_TestBody_bytes.p()) {
            {
                // Read len bytes from bytes, and compare against the expected unicode
                // characters. Expect kBadChar ( == Unicode replacement char == code point
                // 65533) instead of the incorrectly coded Latin1 char.
                rt::local!(chunks, ChunkSource);
                ChunkSource::ctor_u8_ptr(
                    chunks,
                    ScannerStreamsTest_Regress651333_Test_TestBody_bytes.p() as *const u8,
                    1,
                    len,
                    false,
                );
                let _chunks = rt::guard(chunks);
                let mut stream =
                    unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                        &raw mut (*chunks).base.base,
                        ScriptCompiler_StreamedSource::UTF8,
                    ));
                let _stream = rt::guard(&raw mut stream);
                for i in 0..len {
                    let _cmp = CmpEQImpl_u16(
                        *(ScannerStreamsTest_Regress651333_Test_TestBody_unicode.p() as *const u16).add(i),
                        Utf16CharacterStream::Advance(stream.op_arrow()),
                    );
                    rt::check!(_cmp, V8_Fatal, c"unicode[i] == stream->Advance()");
                }
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                    Utf16CharacterStream::kEndOfInput,
                    Utf16CharacterStream::Advance(stream.op_arrow()),
                );
                rt::check!(_cmp, V8_Fatal, c"i::Utf16CharacterStream::kEndOfInput == stream->Advance()");
            }
            len = len.wrapping_add(1);
        }
    }
}

pub static ScannerStreamsTest_Regress651333_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_Regress651333_Test_test_info_() {
    *ScannerStreamsTest_Regress651333_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5231);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress651333".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    749,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                749,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                749,
            ),
            unique_ptr_5231::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_Regress651333_Test>>(TestFactoryImpl::<
                        ScannerStreamsTest_Regress651333_Test,
                    >::internal_new_3d170(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_Regress651333_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

/// Anad, with n == n-with-tilde.
pub static ScannerStreamsTest_Regress651333_Test_TestBody_bytes: rt::Const<[u8; 5]> =
    rt::Const::new([65, 241, 97, 100, 0]);

pub static ScannerStreamsTest_Regress651333_Test_TestBody_unicode: rt::Const<[u16; 4]> =
    rt::Const::new([65, 65533, 97, 100]);

pub unsafe fn TestChunkStreamAgainstReference(cases: *mut *const i8, unicode_expected: *const vector_vector_u16) {
    let mut c: usize = 0;
    while c < vector_vector_u16::size(unicode_expected) {
        {
            rt::local!(chunk_source, ChunkSource);
            ChunkSource::ctor(chunk_source, *cases.add(c));
            let _chunk_source = rt::guard(chunk_source);
            let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                &raw mut (*chunk_source).base.base,
                ScriptCompiler_StreamedSource::UTF8,
            ));
            let _stream = rt::guard(&raw mut stream);
            let mut i: usize = 0;
            while i < vector_u16::size(vector_vector_u16::op_index_const(unicode_expected, c)) {
                let _cmp = CmpEQImpl_u16(
                    *vector_u16::op_index_const(vector_vector_u16::op_index_const(unicode_expected, c), i),
                    Utf16CharacterStream::Advance(stream.op_arrow()),
                );
                rt::check!(_cmp, V8_Fatal, c"unicode_expected[c][i] == stream->Advance()");
                i = i.wrapping_add(1);
            }
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Utf16CharacterStream::kEndOfInput,
                Utf16CharacterStream::Advance(stream.op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"i::Utf16CharacterStream::kEndOfInput == stream->Advance()");
            Utf16CharacterStream::Seek(stream.op_arrow(), 0);
            let mut i: usize = 0;
            while i < vector_u16::size(vector_vector_u16::op_index_const(unicode_expected, c)) {
                let _cmp = CmpEQImpl_u16(
                    *vector_u16::op_index_const(vector_vector_u16::op_index_const(unicode_expected, c), i),
                    Utf16CharacterStream::Advance(stream.op_arrow()),
                );
                rt::check!(_cmp, V8_Fatal, c"unicode_expected[c][i] == stream->Advance()");
                i = i.wrapping_add(1);
            }
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Utf16CharacterStream::kEndOfInput,
                Utf16CharacterStream::Advance(stream.op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"i::Utf16CharacterStream::kEndOfInput == stream->Advance()");
        }
        c = c.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Regress6377_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Regress6377_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_Regress6377_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_Regress6377_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_Regress6377_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_Regress6377_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_Regress6377_Test),
    pub Setup: unsafe fn(*mut ScannerStreamsTest_Regress6377_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_Regress6377_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_Regress6377_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_Regress6377_Test_vtable {
        destroy: ScannerStreamsTest_Regress6377_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_Regress6377_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_Regress6377_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_Regress6377_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_Regress6377_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // first chunk - start of 4-byte seq
        // second chunk - end of 4-byte seq
        // first chunk - start of 3-byte seq
        // second chunk - one-byte end of 3-byte seq
        // first chunk - start of 2-byte seq
        // second chunk - end of 2-byte seq
        // first chunk - start of 4-byte seq
        // second chunk - one-byte end of 4-byte seq
        // and an 'a' + start of 2-byte seq
        let mut cases: [*const i8; 4] = [
            /* and an 'a' */ b"\xf0\x90\0\x80\x80a\0\0".as_ptr() as *const i8,
            /* and an 'a' */ b"\xe0\xbf\0\xbfa\0\0".as_ptr() as *const i8,
            /* and an 'a' */ b"\xc3\0\xbfa\0\0".as_ptr() as *const i8,
            /* third chunk - end of 2-byte seq */ b"\xf0\x90\x80\0\x80a\xc3\0\xbf\0\0".as_ptr() as *const i8,
        ];
        rt::local!(unicode_expected, vector_vector_u16);
        {
            let mut t_4 = rt::room!([u16; 2]);
            let mut t_5 = rt::room!([u16; 2]);
            let mut t_6 = rt::room!([u16; 4]);
            rt::temp!(t_1, [vector_u16; 4]);
            let a_2 = t_1.p() as *mut vector_u16;
            let t_3: [u16; 3] = [0xD800, 0xDC00, 97];
            vector_u16::__Cr_ctor_T_494ed(
                a_2,
                initializer_list::<u16> { __begin_: &raw const t_3 as *const u16, __size_: 3 },
            );
            vector_u16::__Cr_ctor_T_494ed(
                a_2.add(1),
                initializer_list::<u16> {
                    __begin_: {
                        t_4 = [0xFFF, 97];
                        &raw const t_4
                    } as *const u16,
                    __size_: 2,
                },
            );
            vector_u16::__Cr_ctor_T_494ed(
                a_2.add(2),
                initializer_list::<u16> {
                    __begin_: {
                        t_5 = [0xFF, 97];
                        &raw const t_5
                    } as *const u16,
                    __size_: 2,
                },
            );
            vector_u16::__Cr_ctor_T_494ed(
                a_2.add(3),
                initializer_list::<u16> {
                    __begin_: {
                        t_6 = [0xD800, 0xDC00, 97, 0xFF];
                        &raw const t_6
                    } as *const u16,
                    __size_: 4,
                },
            );
            vector_vector_u16::__Cr_ctor_T_721cd(
                unicode_expected,
                initializer_list::<vector_u16> { __begin_: t_1.live() as *const vector_u16, __size_: 4 },
            );
        }
        let _unicode_expected = rt::guard(unicode_expected);
        let _cmp = CmpEQImpl_usize_usize(vector_vector_u16::size(unicode_expected), rt::len(&raw const cases));
        rt::check!(_cmp, V8_Fatal, c"unicode_expected.size() == (sizeof(ArraySizeHelper(cases)))");
        TestChunkStreamAgainstReference(&raw mut cases as *mut *const i8, unicode_expected);
    }
}

pub static ScannerStreamsTest_Regress6377_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_Regress6377_Test_test_info_() {
    *ScannerStreamsTest_Regress6377_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2a18);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress6377".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    790,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                790,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                790,
            ),
            unique_ptr_2a18::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_Regress6377_Test>>(TestFactoryImpl::<
                        ScannerStreamsTest_Regress6377_Test,
                    >::internal_new_08cf6(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_Regress6377_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Regress6836_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Regress6836_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_Regress6836_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_Regress6836_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_Regress6836_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_Regress6836_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_Regress6836_Test),
    pub Setup: unsafe fn(*mut ScannerStreamsTest_Regress6836_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_Regress6836_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_Regress6836_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_Regress6836_Test_vtable {
        destroy: ScannerStreamsTest_Regress6836_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_Regress6836_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_Regress6836_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_Regress6836_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_Regress6836_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // 0xC2 is a lead byte, but there's no continuation. The bug occurs when
        // this happens near the chunk end.
        // Last chunk ends with a 2-byte char lead.
        // Last chunk ends with a 3-byte char lead and only one continuation
        // character.
        let mut cases: [*const i8; 3] = [
            b"X\xc2Y\0\0".as_ptr() as *const i8,
            b"X\xc2\0\0".as_ptr() as *const i8,
            b"X\xe0\xbf\0\0".as_ptr() as *const i8,
        ];
        rt::local!(unicode_expected, vector_vector_u16);
        {
            let mut t_4 = rt::room!([u16; 2]);
            let mut t_5 = rt::room!([u16; 2]);
            rt::temp!(t_1, [vector_u16; 3]);
            let a_2 = t_1.p() as *mut vector_u16;
            let t_3: [u16; 3] = [0x58, 0xFFFD, 0x59];
            vector_u16::__Cr_ctor_T_494ed(
                a_2,
                initializer_list::<u16> { __begin_: &raw const t_3 as *const u16, __size_: 3 },
            );
            vector_u16::__Cr_ctor_T_494ed(
                a_2.add(1),
                initializer_list::<u16> {
                    __begin_: {
                        t_4 = [0x58, 0xFFFD];
                        &raw const t_4
                    } as *const u16,
                    __size_: 2,
                },
            );
            vector_u16::__Cr_ctor_T_494ed(
                a_2.add(2),
                initializer_list::<u16> {
                    __begin_: {
                        t_5 = [0x58, 0xFFFD];
                        &raw const t_5
                    } as *const u16,
                    __size_: 2,
                },
            );
            vector_vector_u16::__Cr_ctor_T_721cd(
                unicode_expected,
                initializer_list::<vector_u16> { __begin_: t_1.live() as *const vector_u16, __size_: 3 },
            );
        }
        let _unicode_expected = rt::guard(unicode_expected);
        let _cmp = CmpEQImpl_usize_usize(vector_vector_u16::size(unicode_expected), rt::len(&raw const cases));
        rt::check!(_cmp, V8_Fatal, c"unicode_expected.size() == (sizeof(ArraySizeHelper(cases)))");
        TestChunkStreamAgainstReference(&raw mut cases as *mut *const i8, unicode_expected);
    }
}

pub static ScannerStreamsTest_Regress6836_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_Regress6836_Test_test_info_() {
    *ScannerStreamsTest_Regress6836_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fe15_efe15);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress6836".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    819,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                819,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                819,
            ),
            __Cr_unique_ptr_fe15_efe15::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_Regress6836_Test>>(TestFactoryImpl::<
                        ScannerStreamsTest_Regress6836_Test,
                    >::internal_new_e1b90(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_Regress6836_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_TestOverlongAndInvalidSequences_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_TestOverlongAndInvalidSequences_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_TestOverlongAndInvalidSequences_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_TestOverlongAndInvalidSequences_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_TestOverlongAndInvalidSequences_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_TestOverlongAndInvalidSequences_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_TestOverlongAndInvalidSequences_Test),
    pub Setup: unsafe fn(
        *mut ScannerStreamsTest_TestOverlongAndInvalidSequences_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_TestOverlongAndInvalidSequences_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_TestOverlongAndInvalidSequences_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_TestOverlongAndInvalidSequences_Test_vtable {
        destroy: ScannerStreamsTest_TestOverlongAndInvalidSequences_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_TestOverlongAndInvalidSequences_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_TestOverlongAndInvalidSequences_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_TestOverlongAndInvalidSequences_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_TestOverlongAndInvalidSequences_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Overlong 2-byte sequence.
        // Another overlong 2-byte sequence.
        // Overlong 3-byte sequence.
        // Overlong 4-byte sequence.
        // Invalid 3-byte sequence (reserved for surrogates).
        // Invalid 4-bytes sequence (value out of range).
        let mut cases: [*const i8; 6] = [
            b"X\xc0\xbfY\0\0".as_ptr() as *const i8,
            b"X\xc1\xbfY\0\0".as_ptr() as *const i8,
            b"X\xe0\x9f\xbfY\0\0".as_ptr() as *const i8,
            b"X\xf0\x89\xbf\xbfY\0\0".as_ptr() as *const i8,
            b"X\xed\xa0\x80Y\0\0".as_ptr() as *const i8,
            b"X\xf4\x90\x80\x80Y\0\0".as_ptr() as *const i8,
        ];
        rt::local!(unicode_expected, vector_vector_u16);
        {
            let mut t_4 = rt::room!([u16; 4]);
            let mut t_5 = rt::room!([u16; 5]);
            let mut t_6 = rt::room!([u16; 6]);
            let mut t_7 = rt::room!([u16; 5]);
            let mut t_8 = rt::room!([u16; 6]);
            rt::temp!(t_1, [vector_u16; 6]);
            let a_2 = t_1.p() as *mut vector_u16;
            let t_3: [u16; 4] = [0x58, 0xFFFD, 0xFFFD, 0x59];
            vector_u16::__Cr_ctor_T_494ed(
                a_2,
                initializer_list::<u16> { __begin_: &raw const t_3 as *const u16, __size_: 4 },
            );
            vector_u16::__Cr_ctor_T_494ed(
                a_2.add(1),
                initializer_list::<u16> {
                    __begin_: {
                        t_4 = [0x58, 0xFFFD, 0xFFFD, 0x59];
                        &raw const t_4
                    } as *const u16,
                    __size_: 4,
                },
            );
            vector_u16::__Cr_ctor_T_494ed(
                a_2.add(2),
                initializer_list::<u16> {
                    __begin_: {
                        t_5 = [0x58, 0xFFFD, 0xFFFD, 0xFFFD, 0x59];
                        &raw const t_5
                    } as *const u16,
                    __size_: 5,
                },
            );
            vector_u16::__Cr_ctor_T_494ed(
                a_2.add(3),
                initializer_list::<u16> {
                    __begin_: {
                        t_6 = [0x58, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x59];
                        &raw const t_6
                    } as *const u16,
                    __size_: 6,
                },
            );
            vector_u16::__Cr_ctor_T_494ed(
                a_2.add(4),
                initializer_list::<u16> {
                    __begin_: {
                        t_7 = [0x58, 0xFFFD, 0xFFFD, 0xFFFD, 0x59];
                        &raw const t_7
                    } as *const u16,
                    __size_: 5,
                },
            );
            vector_u16::__Cr_ctor_T_494ed(
                a_2.add(5),
                initializer_list::<u16> {
                    __begin_: {
                        t_8 = [0x58, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x59];
                        &raw const t_8
                    } as *const u16,
                    __size_: 6,
                },
            );
            vector_vector_u16::__Cr_ctor_T_721cd(
                unicode_expected,
                initializer_list::<vector_u16> { __begin_: t_1.live() as *const vector_u16, __size_: 6 },
            );
        }
        let _unicode_expected = rt::guard(unicode_expected);
        let _cmp = CmpEQImpl_usize_usize(vector_vector_u16::size(unicode_expected), rt::len(&raw const cases));
        rt::check!(_cmp, V8_Fatal, c"unicode_expected.size() == (sizeof(ArraySizeHelper(cases)))");
        TestChunkStreamAgainstReference(&raw mut cases as *mut *const i8, unicode_expected);
    }
}

pub static ScannerStreamsTest_TestOverlongAndInvalidSequences_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_TestOverlongAndInvalidSequences_Test_test_info_() {
    *ScannerStreamsTest_TestOverlongAndInvalidSequences_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3645);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestOverlongAndInvalidSequences".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    839,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                839,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                839,
            ),
            unique_ptr_3645::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_TestOverlongAndInvalidSequences_Test>>(
                    TestFactoryImpl::<ScannerStreamsTest_TestOverlongAndInvalidSequences_Test>::internal_new_3a0c7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_TestOverlongAndInvalidSequences_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_RelocatingCharacterStream_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_RelocatingCharacterStream_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_RelocatingCharacterStream_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_RelocatingCharacterStream_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_RelocatingCharacterStream_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_RelocatingCharacterStream_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_RelocatingCharacterStream_Test),
    pub Setup:
        unsafe fn(*mut ScannerStreamsTest_RelocatingCharacterStream_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_RelocatingCharacterStream_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_RelocatingCharacterStream_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_RelocatingCharacterStream_Test_vtable {
        destroy: ScannerStreamsTest_RelocatingCharacterStream_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_RelocatingCharacterStream_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_RelocatingCharacterStream_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_RelocatingCharacterStream_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_RelocatingCharacterStream_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This test relies on the invariant that GC will move objects.
        if FlagValues::single_generation.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).manual_evacuation_candidates_selection, true);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let string: *const i8 = c"abcd".as_ptr();
        let length = rt::strlen(string) as i32;
        let mut two_byte_string_global = Global::<crate::include::v8_primitive::String_>::new();
        let _two_byte_string_global = rt::guard(&raw mut two_byte_string_global);
        let raw_string_address: usize = {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            let mut uc16_buffer =
                unique_ptr_u16_array::new_445(rt::operator_new(rt::array_size::<u16>(length as usize, 0)) as *mut u16);
            let _uc16_buffer = rt::guard(&raw mut uc16_buffer);
            for i in 0..length {
                *uc16_buffer.__Cr_op_index_usize_const_49957(i as usize) = *string.offset(i as isize) as u16;
            }
            let two_byte_vector = base_Vector_d161b::<u16>::new_T_usize(uc16_buffer.get(), length as usize);
            let two_byte_string = Factory::NewStringFromTwoByte(
                crate::src::execution::isolate::Isolate::factory(TestWithIsolate::i_isolate(
                    this as *const TestWithIsolate,
                )),
                two_byte_vector,
                allocation_type::kYoung,
            )
            .ToHandleChecked();
            let mut two_byte_string_stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                two_byte_string,
                0,
                length,
            ));
            let _two_byte_string_stream = rt::guard(&raw mut two_byte_string_stream);
            let _cmp =
                CmpEQImpl_i8_u32_443(b'a' as i8, Utf16CharacterStream::Advance(two_byte_string_stream.op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"'a' == two_byte_string_stream->Advance()");
            let _cmp =
                CmpEQImpl_i8_u32_443(b'b' as i8, Utf16CharacterStream::Advance(two_byte_string_stream.op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"'b' == two_byte_string_stream->Advance()");
            let _cmp = CmpEQImpl_usize_usize(2, Utf16CharacterStream::pos(two_byte_string_stream.op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"size_t{2} == two_byte_string_stream->pos()");
            PersistentBase::<crate::include::v8_primitive::String_>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut two_byte_string_global.base,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &Utils::ToLocal_Handle_String_(two_byte_string),
            );
            HeapObject::address(two_byte_string.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
        };
        // We need to invoke GC without stack, otherwise no compaction is performed.
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            crate::src::execution::isolate::Isolate::heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        // 1st GC moves `two_byte_string` to old space and 2nd GC evacuates it within
        // old space.
        TestWithIsolate::InvokeMajorGC(
            this as *mut TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        {
            let _scope_2 = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            let two_byte_string = Utils::OpenHandle_String__ptr(
                Local::<crate::include::v8_primitive::String_>::op_deref(&PersistentBase::<
                    crate::include::v8_primitive::String_,
                >::Get(
                    &raw const two_byte_string_global.base,
                    TestWithIsolate::isolate(this as *const TestWithIsolate),
                )),
                false,
            );
            BasePage::set_forced_evacuation_candidate_for_testing(
                MutablePage::FromHeapObject(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    two_byte_string.internal_op_deref_const_a21ff().base,
                ) as *mut BasePage,
                true,
            );
        }
        TestWithIsolate::InvokeMajorGC(
            this as *mut TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        {
            let _scope_3 = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            let two_byte_string = Utils::OpenHandle_String__ptr(
                Local::<crate::include::v8_primitive::String_>::op_deref(&PersistentBase::<
                    crate::include::v8_primitive::String_,
                >::Get(
                    &raw const two_byte_string_global.base,
                    TestWithIsolate::isolate(this as *const TestWithIsolate),
                )),
                false,
            );
            let mut two_byte_string_stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                two_byte_string,
                2,
                length,
            ));
            let _two_byte_string_stream_2 = rt::guard(&raw mut two_byte_string_stream);
            // GC moved the string.
            let _cmp = CmpNEImpl_usize_usize(raw_string_address, two_byte_string.base.address());
            rt::check!(_cmp, V8_Fatal, c"raw_string_address != two_byte_string.address()");
            let _cmp =
                CmpEQImpl_i8_u32_443(b'c' as i8, Utf16CharacterStream::Advance(two_byte_string_stream.op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"'c' == two_byte_string_stream->Advance()");
            let _cmp =
                CmpEQImpl_i8_u32_443(b'd' as i8, Utf16CharacterStream::Advance(two_byte_string_stream.op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"'d' == two_byte_string_stream->Advance()");
        }
    }
}

pub static ScannerStreamsTest_RelocatingCharacterStream_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_RelocatingCharacterStream_Test_test_info_() {
    *ScannerStreamsTest_RelocatingCharacterStream_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a957);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RelocatingCharacterStream".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    866,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                866,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                866,
            ),
            unique_ptr_a957::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_RelocatingCharacterStream_Test>>(
                    TestFactoryImpl::<ScannerStreamsTest_RelocatingCharacterStream_Test>::internal_new_296fa(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_RelocatingCharacterStream_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test),
    pub Setup: unsafe fn(
        *mut ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test_vtable {
        destroy: ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This test relies on the invariant that GC will move objects.
        if FlagValues::single_generation.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).manual_evacuation_candidates_selection, true);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let string: *const u16 = (const { &rt::utf16::<5>("abc☃") }).as_ptr();
        let length = char_traits_u16::length(string) as i32;
        let mut two_byte_string_global = Global::<crate::include::v8_primitive::String_>::new();
        let _two_byte_string_global = rt::guard(&raw mut two_byte_string_global);
        let raw_string_address: usize = {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            let mut uc16_buffer =
                unique_ptr_u16_array::new_445(rt::operator_new(rt::array_size::<u16>(length as usize, 0)) as *mut u16);
            let _uc16_buffer = rt::guard(&raw mut uc16_buffer);
            for i in 0..length {
                *uc16_buffer.__Cr_op_index_usize_const_49957(i as usize) = *string.offset(i as isize);
            }
            let two_byte_vector = base_Vector_d161b::<u16>::new_T_usize(uc16_buffer.get(), length as usize);
            let two_byte_string = Factory::NewStringFromTwoByte(
                crate::src::execution::isolate::Isolate::factory(TestWithIsolate::i_isolate(
                    this as *const TestWithIsolate,
                )),
                two_byte_vector,
                allocation_type::kYoung,
            )
            .ToHandleChecked();
            let mut two_byte_string_stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                two_byte_string,
                0,
                length,
            ));
            let _two_byte_string_stream = rt::guard(&raw mut two_byte_string_stream);
            // Seek to offset 2 so that the buffer_pos_ is not zero initially.
            Utf16CharacterStream::Seek(two_byte_string_stream.op_arrow(), 2);
            let _cmp =
                CmpEQImpl_i8_u32_443(b'c' as i8, Utf16CharacterStream::Advance(two_byte_string_stream.op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"'c' == two_byte_string_stream->Advance()");
            let _cmp = CmpEQImpl_usize_usize(3, Utf16CharacterStream::pos(two_byte_string_stream.op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"size_t{3} == two_byte_string_stream->pos()");
            PersistentBase::<crate::include::v8_primitive::String_>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut two_byte_string_global.base,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &Utils::ToLocal_Handle_String_(two_byte_string),
            );
            HeapObject::address(two_byte_string.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
        };
        // We need to invoke GC without stack, otherwise no compaction is performed.
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            crate::src::execution::isolate::Isolate::heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        // 1st GC moves `two_byte_string` to old space and 2nd GC evacuates it within
        // old space.
        TestWithIsolate::InvokeMajorGC(
            this as *mut TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        {
            let _scope_2 = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            let two_byte_string = Utils::OpenHandle_String__ptr(
                Local::<crate::include::v8_primitive::String_>::op_deref(&PersistentBase::<
                    crate::include::v8_primitive::String_,
                >::Get(
                    &raw const two_byte_string_global.base,
                    TestWithIsolate::isolate(this as *const TestWithIsolate),
                )),
                false,
            );
            BasePage::set_forced_evacuation_candidate_for_testing(
                MutablePage::FromHeapObject(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    two_byte_string.internal_op_deref_const_a21ff().base,
                ) as *mut BasePage,
                true,
            );
        }
        TestWithIsolate::InvokeMajorGC(
            this as *mut TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        {
            let _scope_3 = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            let two_byte_string = Utils::OpenHandle_String__ptr(
                Local::<crate::include::v8_primitive::String_>::op_deref(&PersistentBase::<
                    crate::include::v8_primitive::String_,
                >::Get(
                    &raw const two_byte_string_global.base,
                    TestWithIsolate::isolate(this as *const TestWithIsolate),
                )),
                false,
            );
            let mut two_byte_string_stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                two_byte_string,
                3,
                length,
            ));
            let _two_byte_string_stream_2 = rt::guard(&raw mut two_byte_string_stream);
            // GC moved the string and buffer was updated to the correct location.
            let _cmp = CmpNEImpl_usize_usize(raw_string_address, two_byte_string.base.address());
            rt::check!(_cmp, V8_Fatal, c"raw_string_address != two_byte_string.address()");
            // Check that we correctly moved based on buffer_pos_, not based on a
            // position of zero.
            let _cmp = CmpEQImpl_u16(9731, Utf16CharacterStream::Advance(two_byte_string_stream.op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"u'\\u2603' == two_byte_string_stream->Advance()");
            let _cmp = CmpEQImpl_usize_usize(4, Utf16CharacterStream::pos(two_byte_string_stream.op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"size_t{4} == two_byte_string_stream->pos()");
        }
    }
}

pub static ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test_test_info_() {
    *ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fc29);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RelocatingUnbufferedCharacterStream".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    926,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                926,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                926,
            ),
            unique_ptr_fc29::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test>,
                >(TestFactoryImpl::<
                    ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test,
                >::internal_new_38b10());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_RelocatingUnbufferedCharacterStream_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_CloneCharacterStreams_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_CloneCharacterStreams_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_CloneCharacterStreams_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_CloneCharacterStreams_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_CloneCharacterStreams_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_CloneCharacterStreams_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_CloneCharacterStreams_Test),
    pub Setup: unsafe fn(*mut ScannerStreamsTest_CloneCharacterStreams_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_CloneCharacterStreams_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_CloneCharacterStreams_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_CloneCharacterStreams_Test_vtable {
        destroy: ScannerStreamsTest_CloneCharacterStreams_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_CloneCharacterStreams_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_CloneCharacterStreams_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_CloneCharacterStreams_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_CloneCharacterStreams_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handles = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let context = Context::New(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let factory = crate::src::execution::isolate::Isolate::factory(TestWithIsolate::i_isolate(
            this as *const TestWithIsolate,
        ));
        let one_byte_source: *const i8 = c"abcdefghi".as_ptr();
        let length = rt::strlen(one_byte_source) as u32;
        // Check that cloning a character stream does not update

        // 2-byte external string
        let mut uc16_buffer =
            unique_ptr_u16_array::new_445(rt::operator_new(rt::array_size::<u16>(length as usize, 0)) as *mut u16);
        let _uc16_buffer = rt::guard(&raw mut uc16_buffer);
        let two_byte_vector = base_Vector_d161b::<u16>::new_T_usize(uc16_buffer.get(), length as i32 as usize);
        {
            for i in 0..length {
                *uc16_buffer.__Cr_op_index_usize_const_49957(i as usize) = *one_byte_source.offset(i as isize) as u16;
            }
            let mut resource = TestExternalResource::new(uc16_buffer.get(), length as i32);
            let _resource = rt::guard(&raw mut resource);
            let uc16_string = NewExternalTwoByteStringFromResource(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                &raw mut resource,
            );
            let mut uc16_stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                uc16_string,
                0,
                length as i32,
            ));
            let _uc16_stream = rt::guard(&raw mut uc16_stream);
            rt::check!(LockChecker::IsLocked(&raw const resource.base_LockChecker), V8_Fatal, c"resource.IsLocked()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(1, LockChecker::LockDepth(&raw const resource.base_LockChecker));
            rt::check!(_cmp, V8_Fatal, c"1 == resource.LockDepth()");
            let this_2 = uc16_stream.op_arrow() as *const Utf16CharacterStream;
            let mut cloned: unique_ptr_Utf16CharacterStream =
                ((**(this_2 as *const *const Utf16CharacterStream_vtable)).Clone_)(this_2);
            let _cloned = rt::guard(&raw mut cloned);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(2, LockChecker::LockDepth(&raw const resource.base_LockChecker));
            rt::check!(_cmp, V8_Fatal, c"2 == resource.LockDepth()");
            unique_ptr_Utf16CharacterStream::op_assign_unique_ptr_Utf16CharacterStream_ref(
                &raw mut uc16_stream,
                &raw mut cloned,
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(1, LockChecker::LockDepth(&raw const resource.base_LockChecker));
            rt::check!(_cmp, V8_Fatal, c"1 == resource.LockDepth()");
            TestCloneCharacterStream(one_byte_source, uc16_stream.get(), length);
            // This avoids the GC from trying to free a stack allocated resource.
            if IsExternalString_Tagged_HeapObject(uc16_string.internal_op_deref_const_a21ff().base) {
                ExternalString::ReleaseResourceForTesting(
                    internal_Cast_T_SourceLocation_520_d4b93::<String_, ExternalString>(
                        uc16_string,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                );
            }
        }
        // 1-byte external string
        let one_byte_vector = OneByteVector_usize(one_byte_source, length as i32 as usize);
        let one_byte_string =
            FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
                factory as *mut FactoryBase<Factory>,
                one_byte_vector,
                allocation_type::kYoung,
            )
            .ToHandleChecked();
        {
            let mut one_byte_resource = TestExternalOneByteResource::new(one_byte_source, length as usize);
            let _one_byte_resource = rt::guard(&raw mut one_byte_resource);
            let ext_one_byte_string = Factory::NewExternalStringFromOneByte(
                factory,
                &raw mut one_byte_resource as *mut String__ExternalOneByteStringResource,
            )
            .ToHandleChecked();
            let mut one_byte_stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ext_one_byte_string,
                0,
                length as i32,
            ));
            let _one_byte_stream = rt::guard(&raw mut one_byte_stream);
            TestCloneCharacterStream(one_byte_source, one_byte_stream.get(), length);
            // This avoids the GC from trying to free a stack allocated resource.
            if IsExternalString_Tagged_HeapObject(ext_one_byte_string.internal_op_deref_const_a21ff().base) {
                ExternalString::ReleaseResourceForTesting(
                    internal_Cast_T_SourceLocation_520_d4b93::<String_, ExternalString>(
                        ext_one_byte_string,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                );
            }
        }
        // Relocatable streams are't clonable.
        {
            let mut string_stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                one_byte_string,
                0,
                length as i32,
            ));
            let _string_stream = rt::guard(&raw mut string_stream);
            let this_3 = string_stream.op_arrow() as *const Utf16CharacterStream;
            rt::check!(
                !((**(this_3 as *const *const Utf16CharacterStream_vtable)).can_be_cloned)(this_3),
                V8_Fatal,
                c"!string_stream->can_be_cloned()"
            );
            let two_byte_string =
                Factory::NewStringFromTwoByte(factory, two_byte_vector, allocation_type::kYoung).ToHandleChecked();
            let mut two_byte_string_stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                two_byte_string,
                0,
                length as i32,
            ));
            let _two_byte_string_stream = rt::guard(&raw mut two_byte_string_stream);
            let this_4 = two_byte_string_stream.op_arrow() as *const Utf16CharacterStream;
            rt::check!(
                !((**(this_4 as *const *const Utf16CharacterStream_vtable)).can_be_cloned)(this_4),
                V8_Fatal,
                c"!two_byte_string_stream->can_be_cloned()"
            );
        }
        // Chunk sources are cloneable.
        {
            let mut chunks: [*const i8; 3] = [c"1234".as_ptr(), c"5678".as_ptr(), rt::EMPTY.as_ptr()];
            rt::local!(chunk_source, ChunkSource);
            ChunkSource::ctor_i8(chunk_source, &raw mut chunks as *mut *const i8);
            let _chunk_source = rt::guard(chunk_source);
            let mut one_byte_streaming_stream =
                unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                    &raw mut (*chunk_source).base.base,
                    ScriptCompiler_StreamedSource::ONE_BYTE,
                ));
            let _one_byte_streaming_stream = rt::guard(&raw mut one_byte_streaming_stream);
            TestCloneCharacterStream(c"12345678".as_ptr(), one_byte_streaming_stream.get(), 8);
        }
        {
            let mut chunks: [*const i8; 3] = [c"1234".as_ptr(), c"5678".as_ptr(), rt::EMPTY.as_ptr()];
            rt::local!(chunk_source, ChunkSource);
            ChunkSource::ctor_i8(chunk_source, &raw mut chunks as *mut *const i8);
            let _chunk_source_2 = rt::guard(chunk_source);
            let mut utf8_streaming_stream =
                unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                    &raw mut (*chunk_source).base.base,
                    ScriptCompiler_StreamedSource::UTF8,
                ));
            let _utf8_streaming_stream = rt::guard(&raw mut utf8_streaming_stream);
            let this_5 = utf8_streaming_stream.op_arrow() as *const Utf16CharacterStream;
            rt::check!(
                ((**(this_5 as *const *const Utf16CharacterStream_vtable)).can_be_cloned)(this_5),
                V8_Fatal,
                c"utf8_streaming_stream->can_be_cloned()"
            );
            TestCloneCharacterStream(c"12345678".as_ptr(), utf8_streaming_stream.get(), 8);
        }
        {
            let mut chunks: [*const u16; 3] = [
                (const { &rt::utf16::<5>("1234") }).as_ptr(),
                (const { &rt::utf16::<5>("5678") }).as_ptr(),
                (const { &rt::utf16::<1>("") }).as_ptr(),
            ];
            rt::local!(chunk_source, ChunkSource);
            ChunkSource::ctor_u16(chunk_source, &raw mut chunks as *mut *const u16);
            let _chunk_source_3 = rt::guard(chunk_source);
            let mut two_byte_streaming_stream =
                unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
                    &raw mut (*chunk_source).base.base,
                    ScriptCompiler_StreamedSource::TWO_BYTE,
                ));
            let _two_byte_streaming_stream = rt::guard(&raw mut two_byte_streaming_stream);
            let this_6 = two_byte_streaming_stream.op_arrow() as *const Utf16CharacterStream;
            rt::check!(
                ((**(this_6 as *const *const Utf16CharacterStream_vtable)).can_be_cloned)(this_6),
                V8_Fatal,
                c"two_byte_streaming_stream->can_be_cloned()"
            );
            TestCloneCharacterStream(c"12345678".as_ptr(), two_byte_streaming_stream.get(), 8);
        }
    }
}

pub static ScannerStreamsTest_CloneCharacterStreams_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_CloneCharacterStreams_Test_test_info_() {
    *ScannerStreamsTest_CloneCharacterStreams_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4bc9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CloneCharacterStreams".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    992,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                992,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                992,
            ),
            unique_ptr_4bc9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_CloneCharacterStreams_Test>>(
                    TestFactoryImpl::<ScannerStreamsTest_CloneCharacterStreams_Test>::internal_new_e9755(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_CloneCharacterStreams_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OverlongMockSource {
    pub base: ScriptCompiler_ExternalSourceStream,
    pub returned_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OverlongMockSource_vtable {
    pub destroy: unsafe fn(*mut OverlongMockSource),
    pub delete: unsafe fn(*mut OverlongMockSource),
    pub GetMoreData: unsafe fn(*mut OverlongMockSource, *mut *const u8) -> usize,
}

pub static OverlongMockSource_VTABLE: rt::Const<(rt::VTable<OverlongMockSource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OverlongMockSource_vtable {
            destroy: OverlongMockSource::dtor,
            delete: |p0| unsafe {
                OverlongMockSource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetMoreData: OverlongMockSource::GetMoreData,
        },
    },));

impl OverlongMockSource {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ScriptCompiler_ExternalSourceStream::dtor(this as *mut ScriptCompiler_ExternalSourceStream);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ScriptCompiler_ExternalSourceStream::new(), returned_: false };
        this.base.base.vptr = &raw const OverlongMockSource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetMoreData(this: *mut Self, src: *mut *const u8) -> usize {
        if (*this).returned_ {
            return 0;
        }
        let size = crate::include::v8_primitive::String_::kMaxLength as usize + 100;
        let buffer = rt::operator_new(rt::array_size::<u8>(size, 0)) as *mut u8;
        rt::memset(buffer as *mut rt::c_void, b'a' as i32, size);
        *buffer.add(size.wrapping_sub(2)) = 0xC4;
        *buffer.add(size.wrapping_sub(1)) = 0x80;
        *src = buffer;
        (*this).returned_ = true;
        size
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test),
    pub Setup:
        unsafe fn(*mut ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test_vtable {
        destroy: ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut source = OverlongMockSource::new();
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ std::unique_ptr<v8::internal::Utf16CharacterStream> stream( v8::internal::ScannerStream::For( &source, v8::ScriptCompiler::StreamedSource::UTF8)); stream->Advance(); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 1124, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                {
                                    let mut stream = unique_ptr_Utf16CharacterStream::new_165(
                                        ScannerStream::For_ExternalSourceStreamBase_ptr(
                                            &raw mut source.base.base,
                                            ScriptCompiler_StreamedSource::UTF8,
                                        ),
                                    );
                                    let _stream = rt::guard(&raw mut stream);
                                    Utf16CharacterStream::Advance(stream.op_arrow());
                                }
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                        1124,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test_test_info_() {
    *ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3a57_a3a57);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StreamSizeExceedsMaxBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1115,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                1115,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                1115,
            ),
            __Cr_unique_ptr_3a57_a3a57::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test>>(
                    TestFactoryImpl::<ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test>::internal_new_4fa28(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_StreamSizeExceedsMaxBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Regress523440299_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_Regress523440299_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_Regress523440299_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_Regress523440299_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_Regress523440299_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_Regress523440299_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_Regress523440299_Test),
    pub Setup: unsafe fn(*mut ScannerStreamsTest_Regress523440299_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_Regress523440299_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_Regress523440299_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_Regress523440299_Test_vtable {
        destroy: ScannerStreamsTest_Regress523440299_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_Regress523440299_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_Regress523440299_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_Regress523440299_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_Regress523440299_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kChunkSize: usize = 4096;
        let mut c0 = vector_JsType::new();
        let _c0 = rt::guard(&raw mut c0);
        vector_JsType::__Cr_reserve_usize_4df19(&raw mut c0, kChunkSize);
        vector_JsType::__Cr_push_back_T_780bf(&raw mut c0, b'/');
        vector_JsType::__Cr_push_back_T_780bf(&raw mut c0, b'*');
        for _ in 0..kChunkSize.wrapping_sub(3) {
            vector_JsType::__Cr_push_back_T_780bf(&raw mut c0, b'a');
        }
        vector_JsType::__Cr_push_back_T_780bf(&raw mut c0, 0xE0);
        let _cmp = CmpEQImpl_usize_usize(vector_JsType::size(&raw const c0), kChunkSize);
        rt::check!(_cmp, V8_Fatal, c"c0.size() == kChunkSize");
        let mut c1 = vector_JsType::new();
        let _c1 = rt::guard(&raw mut c1);
        vector_JsType::__Cr_reserve_usize_4df19(&raw mut c1, kChunkSize);
        rt::local!(head, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            head,
            c"*/\nfunction f(arguments){\"use strict\";".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _head = rt::guard(head);
        for c in rt::values(<basic_string<i8>>::__Cr_begin_97e26(head).__i_, <basic_string<i8>>::end(head).__i_) {
            vector_JsType::__Cr_push_back_T_780bf(&raw mut c1, c as u8);
        }
        let M: usize = 50;
        while vector_JsType::size(&raw const c1) < M {
            vector_JsType::__Cr_push_back_T_780bf(&raw mut c1, b' ');
        }
        vector_JsType::__Cr_push_back_T_780bf(&raw mut c1, 0xC2);
        vector_JsType::__Cr_push_back_T_780bf(&raw mut c1, 0xA0);
        while vector_JsType::size(&raw const c1) < kChunkSize {
            vector_JsType::__Cr_push_back_T_780bf(&raw mut c1, b' ');
        }
        let _cmp = CmpEQImpl_usize_usize(vector_JsType::size(&raw const c1), kChunkSize);
        rt::check!(_cmp, V8_Fatal, c"c1.size() == kChunkSize");
        let mut c2 = vector_JsType::new();
        let _c2 = rt::guard(&raw mut c2);
        for _ in 0..200usize {
            vector_JsType::__Cr_push_back_T_780bf(&raw mut c2, b' ');
        }
        vector_JsType::__Cr_push_back_T_780bf(&raw mut c2, b'}');
        vector_JsType::__Cr_push_back_T_780bf(&raw mut c2, b'\n');
        rt::local!(chunks, vector_vector_u8);
        {
            rt::temp!(t_1, [vector_JsType; 3]);
            let a_2 = t_1.p() as *mut vector_JsType;
            vector_JsType::__Cr_ctor_T_b7b0f(a_2, &raw const c0);
            vector_JsType::__Cr_ctor_T_b7b0f(a_2.add(1), &raw const c1);
            vector_JsType::__Cr_ctor_T_b7b0f(a_2.add(2), &raw const c2);
            vector_vector_u8::__Cr_ctor_T_721cd(
                chunks,
                initializer_list::<vector_JsType> { __begin_: t_1.live() as *const vector_JsType, __size_: 3 },
            );
        }
        let _chunks = rt::guard(chunks);
        rt::local!(chunk_source, ChunkSource);
        ChunkSource::ctor_vector_vector_u8_ref(chunk_source, chunks);
        let _chunk_source = rt::guard(chunk_source);
        let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
            &raw mut (*chunk_source).base.base,
            ScriptCompiler_StreamedSource::UTF8,
        ));
        let _stream = rt::guard(&raw mut stream);
        // Advance into chunk 2 to force chunk 1 and chunk 2 to be fetched and
        // processed. We advance 8200 times (which is into chunk 2, since chunk 0
        // and chunk 1 together only have 4095 + 4095 = 8190 chars).
        for _ in 0..8200usize {
            Utf16CharacterStream::Advance(stream.op_arrow());
        }
        // Now seek backwards to position 4109 (the '(' character in head).
        // Because chunk 1 is already in the chunks_ list, SearchPosition will try to
        // optimize the seek.
        // Without the fix, SearchPosition treats chunk 1 as ASCII-only and
        // incorrectly sets the decoder state to kAccept mid-character, leading to a
        // parser desync. With the fix, it correctly realizes chunk 1 did not start in
        // kAccept, and falls back to the exact SkipToPosition logic.
        Utf16CharacterStream::Seek(stream.op_arrow(), 4109);
        // Character 4109 should be '(' (0x28).
        // Without the fix, the seek desyncs and skips '(' so it reads 'a' (0x61)
        // instead.
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'(' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == '('");
    }
}

pub static ScannerStreamsTest_Regress523440299_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_Regress523440299_Test_test_info_() {
    *ScannerStreamsTest_Regress523440299_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9b02);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Regress523440299".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1127,
                    );
                    t_2.live()
                },
                internal_GetTypeId_TestWithIsolate_417_8eb79(),
                SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                    1127,
                ),
                SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                    1127,
                ),
                unique_ptr_9b02::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_Regress523440299_Test>>(
                        TestFactoryImpl::<ScannerStreamsTest_Regress523440299_Test>::internal_new_d2dab(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ScannerStreamsTest_Regress523440299_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test),
    pub Setup: unsafe fn(
        *mut ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test_vtable {
        destroy: ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kLargeSize: usize = 1025;
        let mut large_data = unique_ptr_u8_array::new_445(rt::operator_new(size_of::<[u8; 1025]>()) as *mut u8);
        let _large_data = rt::guard(&raw mut large_data);
        for i in 0..kLargeSize {
            *large_data.__Cr_op_index_usize_const_49957(i) = ((i % 26) as u8).wrapping_add(b'a');
        }
        let mut chunks = __Cr_vector_Chunk_9d677::new();
        let _chunks = rt::guard(&raw mut chunks);
        __Cr_vector_Chunk_9d677::__Cr_push_back_T_6da8b(
            &raw mut chunks,
            &mut ScriptCompiler_FlexibleExternalSourceStream_Chunk::new(
                large_data.get(),
                0,
                kLargeSize,
                script_compiler_flexible_external_source_stream_chunk_encoding::kOneByte,
            ),
        );
        rt::local!(source, FlexibleChunkSource);
        {
            rt::temp!(t_2, __Cr_vector_Chunk_9d677);
            __Cr_vector_Chunk_9d677::__Cr_ctor_T_44dc3::<28>(t_2.p(), &raw const chunks);
            FlexibleChunkSource::ctor(source, t_2.live());
        }
        let _source = rt::guard(source);
        let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
            &raw mut (*source).base.base,
            ScriptCompiler_StreamedSource::FLEXIBLE_UTF16,
        ));
        let _stream = rt::guard(&raw mut stream);
        for i in 0..kLargeSize {
            let _cmp = CmpEQImpl_usize_usize(Utf16CharacterStream::pos(stream.op_arrow()), i);
            rt::check!(_cmp, V8_Fatal, c"stream->pos() == i");
            let _cmp = CmpEQImpl_u32_u16(
                Utf16CharacterStream::Advance(stream.op_arrow()),
                (i % 26).wrapping_add(b'a' as usize) as u16,
            );
            rt::check!(_cmp, V8_Fatal, c"stream->Advance() == static_cast<uint16_t>((i % 26) + 'a')");
        }
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Utf16CharacterStream::Advance(stream.op_arrow()),
            Utf16CharacterStream::kEndOfInput,
        );
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
    }
}

pub static ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test_test_info_() {
    *ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_91eb_491eb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FlexibleStreamLocalBufferOverflow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1183,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                1183,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                1183,
            ),
            __Cr_unique_ptr_91eb_491eb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test>,
                >(TestFactoryImpl::<
                    ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test,
                >::internal_new_4787c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_FlexibleStreamLocalBufferOverflow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test),
    pub Setup:
        unsafe fn(*mut ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test_vtable {
        destroy: ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut chunks = __Cr_vector_Chunk_9d677::new();
        let _chunks = rt::guard(&raw mut chunks);
        __Cr_vector_Chunk_9d677::__Cr_push_back_T_6da8b(
            &raw mut chunks,
            &mut ScriptCompiler_FlexibleExternalSourceStream_Chunk::new(
                ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test_TestBody_c1.p() as *const u8,
                0,
                3,
                script_compiler_flexible_external_source_stream_chunk_encoding::kOneByte,
            ),
        );
        __Cr_vector_Chunk_9d677::__Cr_push_back_T_6da8b(
            &raw mut chunks,
            &mut ScriptCompiler_FlexibleExternalSourceStream_Chunk::new(
                ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test_TestBody_c2.p() as *const u8,
                3,
                3,
                script_compiler_flexible_external_source_stream_chunk_encoding::kTwoByte,
            ),
        );
        __Cr_vector_Chunk_9d677::__Cr_push_back_T_6da8b(
            &raw mut chunks,
            &mut ScriptCompiler_FlexibleExternalSourceStream_Chunk::new(
                ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test_TestBody_c3.p() as *const u8,
                6,
                3,
                script_compiler_flexible_external_source_stream_chunk_encoding::kOneByte,
            ),
        );
        rt::local!(source, FlexibleChunkSource);
        {
            rt::temp!(t_1, __Cr_vector_Chunk_9d677);
            __Cr_vector_Chunk_9d677::__Cr_ctor_T_44dc3::<28>(t_1.p(), &raw const chunks);
            FlexibleChunkSource::ctor(source, t_1.live());
        }
        let _source = rt::guard(source);
        let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
            &raw mut (*source).base.base,
            ScriptCompiler_StreamedSource::FLEXIBLE_UTF16,
        ));
        let _stream = rt::guard(&raw mut stream);
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'a' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == 'a'");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'b' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == 'b'");
        let this_2 = stream.op_arrow() as *const Utf16CharacterStream;
        let mut clone: unique_ptr_Utf16CharacterStream =
            ((**(this_2 as *const *const Utf16CharacterStream_vtable)).Clone_)(this_2);
        let _clone = rt::guard(&raw mut clone);
        let _cmp = CmpEQImpl_usize_i32(Utf16CharacterStream::pos(clone.op_arrow()), 2);
        rt::check!(_cmp, V8_Fatal, c"clone->pos() == 2");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(clone.op_arrow()), b'c' as i8);
        rt::check!(_cmp, V8_Fatal, c"clone->Advance() == 'c'");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'c' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == 'c'");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'd' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == 'd'");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'e' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == 'e'");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'f' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == 'f'");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'g' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == 'g'");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'h' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == 'h'");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'i' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == 'i'");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Utf16CharacterStream::Advance(stream.op_arrow()),
            Utf16CharacterStream::kEndOfInput,
        );
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
        let this_3 = stream.op_arrow() as *const Utf16CharacterStream;
        let mut clone2: unique_ptr_Utf16CharacterStream =
            ((**(this_3 as *const *const Utf16CharacterStream_vtable)).Clone_)(this_3);
        let _clone2 = rt::guard(&raw mut clone2);
        Utf16CharacterStream::Seek(clone2.op_arrow(), 0);
        let _cmp = CmpEQImpl_usize_i32(Utf16CharacterStream::pos(clone2.op_arrow()), 0);
        rt::check!(_cmp, V8_Fatal, c"clone2->pos() == 0");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(clone2.op_arrow()), b'a' as i8);
        rt::check!(_cmp, V8_Fatal, c"clone2->Advance() == 'a'");
        Utf16CharacterStream::Seek(clone2.op_arrow(), 4);
        let _cmp = CmpEQImpl_usize_i32(Utf16CharacterStream::pos(clone2.op_arrow()), 4);
        rt::check!(_cmp, V8_Fatal, c"clone2->pos() == 4");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(clone2.op_arrow()), b'e' as i8);
        rt::check!(_cmp, V8_Fatal, c"clone2->Advance() == 'e'");
        Utf16CharacterStream::Seek(clone2.op_arrow(), 1);
        let _cmp = CmpEQImpl_usize_i32(Utf16CharacterStream::pos(clone2.op_arrow()), 1);
        rt::check!(_cmp, V8_Fatal, c"clone2->pos() == 1");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(clone2.op_arrow()), b'b' as i8);
        rt::check!(_cmp, V8_Fatal, c"clone2->Advance() == 'b'");
        Utf16CharacterStream::Seek(clone2.op_arrow(), 3);
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(clone2.op_arrow()), b'd' as i8);
        rt::check!(_cmp, V8_Fatal, c"clone2->Advance() == 'd'");
        Utf16CharacterStream::Back(clone2.op_arrow());
        let _cmp = CmpEQImpl_usize_i32(Utf16CharacterStream::pos(clone2.op_arrow()), 3);
        rt::check!(_cmp, V8_Fatal, c"clone2->pos() == 3");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(clone2.op_arrow()), b'd' as i8);
        rt::check!(_cmp, V8_Fatal, c"clone2->Advance() == 'd'");
        Utf16CharacterStream::Back(clone2.op_arrow());
        Utf16CharacterStream::Back(clone2.op_arrow());
        let _cmp = CmpEQImpl_usize_i32(Utf16CharacterStream::pos(clone2.op_arrow()), 2);
        rt::check!(_cmp, V8_Fatal, c"clone2->pos() == 2");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(clone2.op_arrow()), b'c' as i8);
        rt::check!(_cmp, V8_Fatal, c"clone2->Advance() == 'c'");
        Utf16CharacterStream::Seek(clone2.op_arrow(), 9);
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Utf16CharacterStream::Advance(clone2.op_arrow()),
            Utf16CharacterStream::kEndOfInput,
        );
        rt::check!(_cmp, V8_Fatal, c"clone2->Advance() == i::Utf16CharacterStream::kEndOfInput");
        let _cmp = CmpEQImpl_usize_i32(Utf16CharacterStream::pos(stream.op_arrow()), 10);
        rt::check!(_cmp, V8_Fatal, c"stream->pos() == 10");
    }
}

pub static ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test_test_info_() {
    *ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f4e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FlexibleStreamCloneAndSeek".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1206,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                1206,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                1206,
            ),
            unique_ptr_5f4e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test>>(
                    TestFactoryImpl::<ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test>::internal_new_ca495(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

pub static ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test_TestBody_c1: rt::Const<[u8; 3]> =
    rt::Const::new([b'a', b'b', b'c']);

pub static ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test_TestBody_c2: rt::Const<[u16; 3]> =
    rt::Const::new([b'd' as u16, b'e' as u16, b'f' as u16]);

pub static ScannerStreamsTest_FlexibleStreamCloneAndSeek_Test_TestBody_c3: rt::Const<[u8; 3]> =
    rt::Const::new([b'g', b'h', b'i']);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test),
    pub Setup: unsafe fn(
        *mut ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test_vtable {
        destroy: ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut chunks = __Cr_vector_Chunk_9d677::new();
        let _chunks = rt::guard(&raw mut chunks);
        __Cr_vector_Chunk_9d677::__Cr_push_back_T_6da8b(
            &raw mut chunks,
            &mut ScriptCompiler_FlexibleExternalSourceStream_Chunk::new(
                ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test_TestBody_c1.p() as *const u8,
                0,
                3,
                script_compiler_flexible_external_source_stream_chunk_encoding::kOneByte,
            ),
        );
        __Cr_vector_Chunk_9d677::__Cr_push_back_T_6da8b(
            &raw mut chunks,
            &mut ScriptCompiler_FlexibleExternalSourceStream_Chunk::new(
                std::ptr::null::<u8>(),
                3,
                0,
                script_compiler_flexible_external_source_stream_chunk_encoding::kTwoByte,
            ),
        );
        __Cr_vector_Chunk_9d677::__Cr_push_back_T_6da8b(
            &raw mut chunks,
            &mut ScriptCompiler_FlexibleExternalSourceStream_Chunk::new(
                ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test_TestBody_c3.p() as *const u8,
                3,
                3,
                script_compiler_flexible_external_source_stream_chunk_encoding::kTwoByte,
            ),
        );
        rt::local!(source, FlexibleChunkSource);
        {
            rt::temp!(t_1, __Cr_vector_Chunk_9d677);
            __Cr_vector_Chunk_9d677::__Cr_ctor_T_44dc3::<28>(t_1.p(), &raw const chunks);
            FlexibleChunkSource::ctor(source, t_1.live());
        }
        let _source = rt::guard(source);
        let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
            &raw mut (*source).base.base,
            ScriptCompiler_StreamedSource::FLEXIBLE_UTF16,
        ));
        let _stream = rt::guard(&raw mut stream);
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'a' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == 'a'");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'b' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == 'b'");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'c' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == 'c'");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Utf16CharacterStream::Advance(stream.op_arrow()),
            Utf16CharacterStream::kEndOfInput,
        );
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
    }
}

pub static ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test_test_info_() {
    *ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_69c6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FlexibleStreamEmptyChunkTerminates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1273,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                1273,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                1273,
            ),
            unique_ptr_69c6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test>,
                >(TestFactoryImpl::<
                    ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test,
                >::internal_new_0e8b0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

pub static ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test_TestBody_c1: rt::Const<[u8; 3]> =
    rt::Const::new([b'a', b'b', b'c']);

pub static ScannerStreamsTest_FlexibleStreamEmptyChunkTerminates_Test_TestBody_c3: rt::Const<[u16; 3]> =
    rt::Const::new([b'd' as u16, b'e' as u16, b'f' as u16]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_FlexibleStreamPastEnd_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTest_FlexibleStreamPastEnd_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamPastEnd_Test),
    pub delete: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamPastEnd_Test),
    pub SetUp: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamPastEnd_Test),
    pub TearDown: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamPastEnd_Test),
    pub TestBody: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamPastEnd_Test),
    pub Setup: unsafe fn(*mut ScannerStreamsTest_FlexibleStreamPastEnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerStreamsTest_FlexibleStreamPastEnd_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTest_FlexibleStreamPastEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTest_FlexibleStreamPastEnd_Test_vtable {
        destroy: ScannerStreamsTest_FlexibleStreamPastEnd_Test::dtor,
        delete: |p0| unsafe {
            ScannerStreamsTest_FlexibleStreamPastEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerStreamsTest_FlexibleStreamPastEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerStreamsTest_FlexibleStreamPastEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ScannerStreamsTest_FlexibleStreamPastEnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut chunks = __Cr_vector_Chunk_9d677::new();
        let _chunks = rt::guard(&raw mut chunks);
        __Cr_vector_Chunk_9d677::__Cr_push_back_T_6da8b(
            &raw mut chunks,
            &mut ScriptCompiler_FlexibleExternalSourceStream_Chunk::new(
                ScannerStreamsTest_FlexibleStreamPastEnd_Test_TestBody_c1.p() as *const u8,
                0,
                3,
                script_compiler_flexible_external_source_stream_chunk_encoding::kOneByte,
            ),
        );
        rt::local!(source, FlexibleChunkSource);
        {
            rt::temp!(t_1, __Cr_vector_Chunk_9d677);
            __Cr_vector_Chunk_9d677::__Cr_ctor_T_44dc3::<28>(t_1.p(), &raw const chunks);
            FlexibleChunkSource::ctor(source, t_1.live());
        }
        let _source = rt::guard(source);
        let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_ExternalSourceStreamBase_ptr(
            &raw mut (*source).base.base,
            ScriptCompiler_StreamedSource::FLEXIBLE_UTF16,
        ));
        let _stream = rt::guard(&raw mut stream);
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'a' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == 'a'");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'b' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == 'b'");
        let _cmp = CmpEQImpl_u32(Utf16CharacterStream::Advance(stream.op_arrow()), b'c' as i8);
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == 'c'");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Utf16CharacterStream::Advance(stream.op_arrow()),
            Utf16CharacterStream::kEndOfInput,
        );
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
        // Advancing again past the end should return kEndOfInput and not
        // crash/assert.
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Utf16CharacterStream::Advance(stream.op_arrow()),
            Utf16CharacterStream::kEndOfInput,
        );
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
        let _cmp = CmpEQImpl_usize_u32(Utf16CharacterStream::pos(stream.op_arrow()), 5);
        rt::check!(_cmp, V8_Fatal, c"stream->pos() == 5u");
        // Seeking past the end should not crash/assert.
        Utf16CharacterStream::Seek(stream.op_arrow(), 10);
        let _cmp = CmpEQImpl_usize_u32(Utf16CharacterStream::pos(stream.op_arrow()), 10);
        rt::check!(_cmp, V8_Fatal, c"stream->pos() == 10u");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Utf16CharacterStream::Advance(stream.op_arrow()),
            Utf16CharacterStream::kEndOfInput,
        );
        rt::check!(_cmp, V8_Fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
        let _cmp = CmpEQImpl_usize_u32(Utf16CharacterStream::pos(stream.op_arrow()), 11);
        rt::check!(_cmp, V8_Fatal, c"stream->pos() == 11u");
    }
}

pub static ScannerStreamsTest_FlexibleStreamPastEnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerStreamsTest_FlexibleStreamPastEnd_Test_test_info_() {
    *ScannerStreamsTest_FlexibleStreamPastEnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fcd9_4fcd9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FlexibleStreamPastEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1298,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                1298,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                1298,
            ),
            __Cr_unique_ptr_fcd9_4fcd9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerStreamsTest_FlexibleStreamPastEnd_Test>>(
                    TestFactoryImpl::<ScannerStreamsTest_FlexibleStreamPastEnd_Test>::internal_new_84795(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTest_FlexibleStreamPastEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

pub static ScannerStreamsTest_FlexibleStreamPastEnd_Test_TestBody_c1: rt::Const<[u8; 3]> =
    rt::Const::new([b'a', b'b', b'c']);
