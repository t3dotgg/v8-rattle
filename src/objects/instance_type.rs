// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/instance-type-inl.h, src/objects/instance-type.h

use crate::instance_types;
use crate::lib::__optional::optional::{
    __Cr___optional_copy_assign_base_754c9, __Cr___optional_copy_base_def05, __Cr___optional_destruct_base_48189,
    __Cr___optional_move_assign_base_0df29, __Cr_optional_15d95, __optional_move_base_u16_1,
    __optional_storage_base_u16, optional_pair_u32_u32,
};
use crate::lib::__utility::pair::{pair, pair_60e3};
use crate::lib::array::__Cr_array_b7f31;
use crate::src::base::bounds::{base_IsInRange_T_T_T_20_3e54d, base_IsInRange_T_T_T_20_87e67};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::flags::flags::FlagValues;
use crate::src::objects::instance_type_checker::{kStringMapLowerBound, kStringMapUpperBound};
use crate::src::objects::map::Map;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::roots::roots::{RootIndex, root_index};

impl Map {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn TryGetMapRootIdxFor(type_: InstanceType) -> __Cr_optional_15d95<u16> {
        match type_ {
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kPromiseFulfillReactionJobTaskMap);
            }
            instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kPromiseRejectReactionJobTaskMap);
            }
            instance_types::ASYNC_RESUME_TASK_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kAsyncResumeTaskMap);
            }
            instance_types::CALLABLE_TASK_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kCallableTaskMap);
            }
            instance_types::CALLBACK_TASK_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kCallbackTaskMap);
            }
            instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kPromiseResolveThenableJobTaskMap);
            }
            instance_types::ACCESS_CHECK_INFO_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kAccessCheckInfoMap);
            }
            instance_types::ACCESSOR_PAIR_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kAccessorPairMap);
            }
            instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kAliasedArgumentsEntryMap);
            }
            instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kArrayBoilerplateDescriptionMap);
            }
            instance_types::ASYNC_GENERATOR_REQUEST_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kAsyncGeneratorRequestMap);
            }
            instance_types::BREAK_POINT_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kBreakPointMap);
            }
            instance_types::BREAK_POINT_INFO_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kBreakPointInfoMap);
            }
            instance_types::BYTECODE_WRAPPER_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kBytecodeWrapperMap);
            }
            instance_types::CALL_SITE_INFO_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kCallSiteInfoMap);
            }
            instance_types::CLASS_BOILERPLATE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kClassBoilerplateMap);
            }
            instance_types::CLASS_POSITIONS_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kClassPositionsMap);
            }
            instance_types::CODE_WRAPPER_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kCodeWrapperMap);
            }
            instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kDebugScriptScopeInfoMap);
            }
            instance_types::ENUM_CACHE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kEnumCacheMap);
            }
            instance_types::ERROR_STACK_DATA_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kErrorStackDataMap);
            }
            instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kForInEnumeratorHolderMap);
            }
            instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kFunctionTemplateRareDataMap);
            }
            instance_types::MODULE_REQUEST_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kModuleRequestMap);
            }
            instance_types::PROMISE_CAPABILITY_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kPromiseCapabilityMap);
            }
            instance_types::PROMISE_REACTION_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kPromiseReactionMap);
            }
            instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kPropertyDescriptorObjectMap);
            }
            instance_types::PROTOTYPE_INFO_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kPrototypeInfoMap);
            }
            instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kPrototypeSharedClosureInfoMap);
            }
            instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kRegExpBoilerplateDescriptionMap);
            }
            instance_types::REG_EXP_DATA_WRAPPER_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kRegExpDataWrapperMap);
            }
            instance_types::SCRIPT_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kScriptMap);
            }
            instance_types::SCRIPT_OR_MODULE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kScriptOrModuleMap);
            }
            instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kSourceTextModuleInfoEntryMap);
            }
            instance_types::STACK_FRAME_INFO_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kStackFrameInfoMap);
            }
            instance_types::STACK_TRACE_INFO_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kStackTraceInfoMap);
            }
            instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kTemplateObjectDescriptionMap);
            }
            instance_types::TUPLE2_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kTuple2Map);
            }
            instance_types::WASM_EXCEPTION_TAG_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kWasmExceptionTagMap);
            }
            instance_types::ALLOCATION_SITE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kAllocationSiteMap);
            }
            instance_types::DESCRIPTOR_ARRAY_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kDescriptorArrayMap);
            }
            instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kOnHeapBasicBlockProfilerDataMap);
            }
            instance_types::TURBOFAN_BITSET_TYPE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kTurbofanBitsetTypeMap);
            }
            instance_types::TURBOFAN_UNION_TYPE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kTurbofanUnionTypeMap);
            }
            instance_types::TURBOFAN_RANGE_TYPE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kTurbofanRangeTypeMap);
            }
            instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kTurbofanHeapConstantTypeMap);
            }
            instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(
                    root_index::kTurbofanOtherNumberConstantTypeMap,
                );
            }
            instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kTurboshaftWord32RangeTypeMap);
            }
            instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kTurboshaftWord32SetTypeMap);
            }
            instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kTurboshaftWord64RangeTypeMap);
            }
            instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kTurboshaftWord64SetTypeMap);
            }
            instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kTurboshaftFloat64RangeTypeMap);
            }
            instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kTurboshaftFloat64SetTypeMap);
            }
            instance_types::SORT_STATE_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kSortStateMap);
            }
            instance_types::WASM_FAST_API_CALL_DATA_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kWasmFastApiCallDataMap);
            }
            instance_types::WASM_STRING_VIEW_ITER_TYPE => {
                return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kWasmStringViewIterMap);
            }
            _ => {}
        }
        __Cr_optional_15d95::<u16>::__Cr_new_35b25()
    }
}

#[inline(always)]
pub unsafe fn UniqueMapOfInstanceType(type_: InstanceType) -> __Cr_optional_15d95<u16> {
    if type_ == instance_types::SYMBOL_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kSymbolMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::BIG_INT_BASE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::HEAP_NUMBER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kHeapNumberMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ODDBALL_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ASYNC_RESUME_TASK_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::CALLABLE_TASK_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::CALLBACK_TASK_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::LOAD_HANDLER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::STORE_HANDLER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ACCESS_CHECK_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ACCESSOR_PAIR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kAccessorPairMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kArrayBoilerplateDescriptionMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ASYNC_GENERATOR_REQUEST_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::BREAK_POINT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kBreakPointMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::BREAK_POINT_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kBreakPointInfoMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::BYTECODE_WRAPPER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::CALL_SITE_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::CLASS_BOILERPLATE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::CLASS_POSITIONS_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::CODE_WRAPPER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ENUM_CACHE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ERROR_STACK_DATA_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FEEDBACK_CELL_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::MODULE_REQUEST_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PROMISE_CAPABILITY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PROMISE_REACTION_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PROTOTYPE_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kPrototypeInfoMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::REG_EXP_DATA_WRAPPER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SCRIPT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SCRIPT_OR_MODULE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::STACK_FRAME_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::STACK_TRACE_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TUPLE2_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kTuple2Map,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_EXCEPTION_TAG_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ATOM_REG_EXP_DATA_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::IR_REG_EXP_DATA_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_CAPI_FUNCTION_DATA_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::BYTECODE_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 120, __engaged_: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::CODE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kCodeMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::DEBUG_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kDebugInfoMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::INTERPRETER_DATA_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kInterpreterDataMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_DISPATCH_TABLE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_INTERNAL_FUNCTION_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_SUSPENDER_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PROTECTED_FIXED_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TRUSTED_BYTE_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TRUSTED_FIXED_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::INSTRUCTION_STREAM_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kInstructionStreamMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TRUSTED_FOREIGN_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_IMPORT_DATA_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_CUSTOM_MAP_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FOREIGN_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::EPHEMERON_HASH_TABLE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::GLOBAL_DICTIONARY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kGlobalDictionaryMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::NAME_DICTIONARY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kNameDictionaryMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::NUMBER_DICTIONARY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::REGISTERED_SYMBOL_TABLE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SIMPLE_NAME_DICTIONARY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ORDERED_HASH_MAP_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ORDERED_HASH_SET_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ORDERED_NAME_DICTIONARY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kOrderedNameDictionaryMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TRANSITION_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kTransitionArrayMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::BYTE_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kByteArrayMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FIXED_DOUBLE_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 12, __engaged_: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::REG_EXP_MATCH_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kSloppyArgumentsElementsMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kWeakHomomorphicFixedArrayMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::AWAIT_CONTEXT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::BLOCK_CONTEXT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::CATCH_CONTEXT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::DEBUG_EVALUATE_CONTEXT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::EVAL_CONTEXT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FUNCTION_CONTEXT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::MODULE_CONTEXT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::NATIVE_CONTEXT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SCRIPT_CONTEXT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WITH_CONTEXT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kTurboshaftFloat64RangeTypeMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kTurboshaftFloat64SetTypeMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kTurboshaftWord32RangeTypeMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kTurboshaftWord32SetTypeMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kTurboshaftWord64RangeTypeMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kTurboshaftWord64SetTypeMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOFAN_BITSET_TYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kTurbofanBitsetTypeMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kTurbofanHeapConstantTypeMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kTurbofanOtherNumberConstantTypeMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOFAN_RANGE_TYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kTurbofanRangeTypeMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOFAN_UNION_TYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kTurbofanUnionTypeMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SMALL_ORDERED_HASH_MAP_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kSmallOrderedHashMapMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SMALL_ORDERED_HASH_SET_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kSmallOrderedHashSetMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kSmallOrderedNameDictionaryMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FUNCTION_TEMPLATE_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kFunctionTemplateInfoMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::OBJECT_TEMPLATE_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kObjectTemplateInfoMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::DICTIONARY_TEMPLATE_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kDictionaryTemplateInfoMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SOURCE_TEXT_MODULE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SYNTHETIC_MODULE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ACCESSOR_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kAccessorInfoMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ALLOCATION_SITE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kAllocationSiteMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ARRAY_LIST_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::CELL_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kCellMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::CONTEXT_CELL_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kContextCellMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::COVERAGE_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kCoverageInfoMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::CPP_GCMANAGED_BASE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::DESCRIPTOR_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kDescriptorArrayMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::DOUBLE_STRING_CACHE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::EMBEDDER_DATA_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FEEDBACK_METADATA_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FEEDBACK_VECTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kFeedbackVectorMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FILLER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FREE_SPACE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kFreeSpaceMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::HASH_SEED_WRAPPER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::HOLE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::INTERCEPTOR_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::MEGA_DOM_HANDLER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kMegaDomHandlerMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kOnHeapBasicBlockProfilerDataMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PREPARSE_DATA_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kPreparseDataMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PROPERTY_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kPropertyArrayMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PROPERTY_CELL_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kGlobalPropertyCellMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SCOPE_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kScopeInfoMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SCRIPT_CONTEXT_TABLE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SHARED_FUNCTION_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kSharedFunctionInfoMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SORT_STATE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kSortStateMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SWISS_NAME_DICTIONARY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kSwissNameDictionaryMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kUninitializedHeapNumberMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_CONTINUATION_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_FAST_API_CALL_DATA_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kWasmFastApiCallDataMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_FUNC_REF_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_RESUME_DATA_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_STACK_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_STRING_VIEW_ITER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kWasmStringViewIterMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_TYPE_INFO_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WEAK_ARRAY_LIST_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kWeakArrayListMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WEAK_CELL_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> {
                                    __val_: root_index::kWeakCellMap,
                                    __engaged_: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_STRUCT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_PROXY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_GLOBAL_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_GLOBAL_PROXY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_SPECIAL_API_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_PRIMITIVE_WRAPPER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_DATA_VIEW_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ARRAY_BUFFER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ARRAY_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_PROMISE_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_CLASS_CONSTRUCTOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_BOUND_FUNCTION_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_WRAPPED_FUNCTION_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ITERATOR_PROTOTYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_OBJECT_PROTOTYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_PROMISE_PROTOTYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_REG_EXP_PROTOTYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_SET_PROTOTYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ITERATOR_DROP_HELPER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ITERATOR_FILTER_HELPER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ITERATOR_MAP_HELPER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ITERATOR_TAKE_HELPER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_MAP_KEY_ITERATOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_MAP_VALUE_ITERATOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_SET_VALUE_ITERATOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_MAP_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_SET_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_PROMISE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_WEAK_MAP_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_WEAK_SET_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ARGUMENTS_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ARRAY_ITERATOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_COLLATOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_DATE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_DATE_TIME_FORMAT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_DISPLAY_NAMES_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_DURATION_FORMAT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_ERROR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_EXTERNAL_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_FINALIZATION_REGISTRY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_LIST_FORMAT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_LOCALE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_MESSAGE_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_NUMBER_FORMAT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_PLURAL_RULES_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_RAW_JSON_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_REG_EXP_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_RELATIVE_TIME_FORMAT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_SEGMENT_ITERATOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_SEGMENTER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_SEGMENTS_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_SHADOW_REALM_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_STRING_ITERATOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_TEMPORAL_DURATION_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_TEMPORAL_INSTANT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_V8_BREAK_ITERATOR_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_WEAK_REF_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_EXCEPTION_PACKAGE_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_GLOBAL_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_INSTANCE_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_MEMORY_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_MODULE_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_SUSPENDING_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_TABLE_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_TAG_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WASM_VALUE_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::BIGINT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::JS_OBJECT_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FIXED_ARRAY_TYPE {
        return __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    Map::TryGetMapRootIdxFor(type_)
}

pub static kUniqueMapRangeOfInstanceTypeRangeList: rt::Const<__Cr_array_b7f31<pair_60e3, 8>> =
    rt::Const::new(__Cr_array_b7f31::<pair_60e3, 8> {
        __elems_: [
            pair_60e3 {
                first: pair::<InstanceType, InstanceType> {
                    first: instance_types::FIRST_STRING_TYPE,
                    second: LAST_STRING_TYPE,
                },
                second: pair::<u32, u32> { first: kStringMapLowerBound, second: kStringMapUpperBound },
            },
            pair_60e3 {
                first: pair::<InstanceType, InstanceType> {
                    first: instance_types::FIRST_NAME_TYPE,
                    second: instance_types::LAST_NAME_TYPE,
                },
                second: pair::<u32, u32> { first: kStringMapLowerBound, second: crate::static_roots::SymbolMap },
            },
            pair_60e3 {
                first: pair::<InstanceType, InstanceType> {
                    first: instance_types::ODDBALL_TYPE,
                    second: instance_types::ODDBALL_TYPE,
                },
                second: pair::<u32, u32> {
                    first: crate::static_roots::UndefinedMap,
                    second: crate::static_roots::BooleanMap,
                },
            },
            pair_60e3 {
                first: pair::<InstanceType, InstanceType> {
                    first: instance_types::HEAP_NUMBER_TYPE,
                    second: instance_types::ODDBALL_TYPE,
                },
                second: pair::<u32, u32> {
                    first: crate::static_roots::UndefinedMap,
                    second: crate::static_roots::HeapNumberMap,
                },
            },
            pair_60e3 {
                first: pair::<InstanceType, InstanceType> {
                    first: instance_types::BIGINT_TYPE,
                    second: instance_types::HEAP_NUMBER_TYPE,
                },
                second: pair::<u32, u32> {
                    first: crate::static_roots::HeapNumberMap,
                    second: crate::static_roots::BigIntMap,
                },
            },
            pair_60e3 {
                first: pair::<InstanceType, InstanceType> {
                    first: instance_types::FIRST_SMALL_ORDERED_HASH_TABLE_TYPE,
                    second: instance_types::LAST_SMALL_ORDERED_HASH_TABLE_TYPE,
                },
                second: pair::<u32, u32> {
                    first: crate::static_roots::SmallOrderedHashMapMap,
                    second: crate::static_roots::SmallOrderedNameDictionaryMap,
                },
            },
            pair_60e3 {
                first: pair::<InstanceType, InstanceType> {
                    first: instance_types::FIRST_TURBOFAN_TYPE_TYPE,
                    second: instance_types::LAST_TURBOFAN_TYPE_TYPE,
                },
                second: pair::<u32, u32> {
                    first: crate::static_roots::TurbofanBitsetTypeMap,
                    second: crate::static_roots::TurbofanOtherNumberConstantTypeMap,
                },
            },
            pair_60e3 {
                first: pair::<InstanceType, InstanceType> { first: 0, second: 0 },
                second: pair::<u32, u32> { first: 0, second: 0 },
            },
        ],
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct kUniqueMapRangeOfStringType {
    pub _empty: u8,
}

impl kUniqueMapRangeOfStringType {
    pub const kSeqString: pair<u32, u32> =
        pair::<u32, u32> { first: kStringMapLowerBound, second: crate::static_roots::InternalizedOneByteStringMap };

    pub const kInternalizedString: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::InternalizedTwoByteStringMap,
        second: crate::static_roots::UncachedExternalInternalizedOneByteStringMap,
    };

    pub const kExternalString: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::ExternalInternalizedTwoByteStringMap,
        second: crate::static_roots::ExternalOneByteStringMap,
    };

    pub const kUncachedExternalString: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::UncachedExternalInternalizedTwoByteStringMap,
        second: crate::static_roots::SharedUncachedExternalOneByteStringMap,
    };

    pub const kConsString: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::ConsTwoByteStringMap,
        second: crate::static_roots::ConsOneByteStringMap,
    };

    pub const kSlicedString: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::SlicedTwoByteStringMap,
        second: crate::static_roots::SlicedOneByteStringMap,
    };

    pub const kThinString: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::ThinTwoByteStringMap,
        second: crate::static_roots::ThinOneByteStringMap,
    };

    pub const kSharedSeqString: pair<u32, u32> =
        pair::<u32, u32> { first: kStringMapLowerBound, second: crate::static_roots::SharedSeqOneByteStringMap };

    pub const kSharedExternalString: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::SharedUncachedExternalTwoByteStringMap,
        second: crate::static_roots::SharedExternalOneByteStringMap,
    };

    pub const kDirectString: pair<u32, u32> =
        pair::<u32, u32> { first: kStringMapLowerBound, second: crate::static_roots::ExternalOneByteStringMap };

    pub const kIndirectString: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::ConsTwoByteStringMap,
        second: crate::static_roots::ThinOneByteStringMap,
    };
}

/// This one is very sneaky. String maps are laid out sequentially, and
/// alternate between two-byte and one-byte. Since they're sequential, each
/// address is one Map::kSize larger than the previous. This means that the LSB
/// of the map size alternates being set and unset for alternating string map
/// addresses, and therefore is on/off for all two-byte/one-byte strings. Which
/// of the two has the on-bit depends on the current RO heap layout, so just
/// sniff this by checking an arbitrary one-byte map's value.
pub const kStringMapEncodingMask: u32 = 8;

pub const kOneByteStringMapBit: u32 = crate::static_roots::SeqOneByteStringMap & kStringMapEncodingMask;

pub const kTwoByteStringMapBit: u32 = crate::static_roots::SeqTwoByteStringMap & kStringMapEncodingMask;

#[inline]
pub unsafe fn UniqueMapRangeOfInstanceTypeRange(first: InstanceType, last: InstanceType) -> optional_pair_u32_u32 {
    // Doesn't use range based for loop due to LLVM <11 bug re. constexpr
    // functions.
    for i in 0..8usize {
        if (*__Cr_array_b7f31::<pair_60e3, 8>::op_index_const(kUniqueMapRangeOfInstanceTypeRangeList.p(), i))
            .first
            .first
            == first
            && (*__Cr_array_b7f31::<pair_60e3, 8>::op_index_const(kUniqueMapRangeOfInstanceTypeRangeList.p(), i))
                .first
                .second
                == last
        {
            return optional_pair_u32_u32::__Cr_new_T_389_979e9(
                (*__Cr_array_b7f31::<pair_60e3, 8>::op_index_const(kUniqueMapRangeOfInstanceTypeRangeList.p(), i))
                    .second,
            );
        }
    }
    optional_pair_u32_u32::__Cr_new_9b70d()
}

#[inline]
pub unsafe fn CheckInstanceMap(expected: RootIndex, map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(map.base.base.ptr())
        == crate::static_roots::AddressOf(expected)
}

#[inline]
pub unsafe fn CheckInstanceMapRange(
    expected: pair<u32, u32>,
    map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) -> bool {
    let ptr = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(map.base.base.ptr());
    // Make the upper limit be the end of the map object, rather than the start;
    // this helps the C++ optimizer realize there are no "holes" between
    // neighbouring map ranges, such as string map ranges.
    base_IsInRange_T_T_T_20_3e54d(ptr, expected.first, expected.second.wrapping_add(Map::kSize as u32).wrapping_sub(1))
}

#[inline(always)]
pub unsafe fn IsAccessCheckInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ACCESS_CHECK_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsAccessorInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ACCESSOR_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsAccessorPair_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ACCESSOR_PAIR_TYPE
}

#[inline(always)]
pub unsafe fn IsAliasedArgumentsEntry_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE
}

#[inline(always)]
pub unsafe fn IsAllocationSite_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ALLOCATION_SITE_TYPE
}

#[inline(always)]
pub unsafe fn IsArrayBoilerplateDescription_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE
}

#[inline(always)]
pub unsafe fn IsArrayList_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ARRAY_LIST_TYPE
}

#[inline(always)]
pub unsafe fn IsAsyncGeneratorRequest_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ASYNC_GENERATOR_REQUEST_TYPE
}

#[inline(always)]
pub unsafe fn IsAsyncResumeTask_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ASYNC_RESUME_TASK_TYPE
}

#[inline(always)]
pub unsafe fn IsAtomRegExpData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ATOM_REG_EXP_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsAwaitContext_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::AWAIT_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn IsBigInt_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BIGINT_TYPE
}

#[inline(always)]
pub unsafe fn IsBigIntBase_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BIG_INT_BASE_TYPE
}

#[inline(always)]
pub unsafe fn IsBigint64TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsBiguint64TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsBlockContext_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BLOCK_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn IsBreakPoint_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BREAK_POINT_TYPE
}

#[inline(always)]
pub unsafe fn IsBreakPointInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BREAK_POINT_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsByteArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BYTE_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsBytecodeArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BYTECODE_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsBytecodeWrapper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BYTECODE_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn IsCallSiteInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CALL_SITE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsCallableTask_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CALLABLE_TASK_TYPE
}

#[inline(always)]
pub unsafe fn IsCallbackTask_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CALLBACK_TASK_TYPE
}

#[inline(always)]
pub unsafe fn IsCatchContext_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CATCH_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn IsCell_InstanceType(instance_type: InstanceType) -> bool { instance_type == instance_types::CELL_TYPE }

#[inline(always)]
pub unsafe fn IsClassBoilerplate_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CLASS_BOILERPLATE_TYPE
}

#[inline(always)]
pub unsafe fn IsClassPositions_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CLASS_POSITIONS_TYPE
}

#[inline(always)]
pub unsafe fn IsClosureFeedbackCellArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsCode_InstanceType(instance_type: InstanceType) -> bool { instance_type == instance_types::CODE_TYPE }

#[inline(always)]
pub unsafe fn IsCodeWrapper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CODE_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn IsContextCell_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CONTEXT_CELL_TYPE
}

#[inline(always)]
pub unsafe fn IsCoverageInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::COVERAGE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsCppGCManagedBase_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CPP_GCMANAGED_BASE_TYPE
}

#[inline(always)]
pub unsafe fn IsCppHeapExternalObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsDebugEvaluateContext_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::DEBUG_EVALUATE_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn IsDebugInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::DEBUG_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsDebugScriptScopeInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsDescriptorArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::DESCRIPTOR_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsDictionaryTemplateInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::DICTIONARY_TEMPLATE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsDoubleStringCache_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::DOUBLE_STRING_CACHE_TYPE
}

#[inline(always)]
pub unsafe fn IsEmbedderDataArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::EMBEDDER_DATA_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsEnumCache_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ENUM_CACHE_TYPE
}

#[inline(always)]
pub unsafe fn IsEphemeronHashTable_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::EPHEMERON_HASH_TABLE_TYPE
}

#[inline(always)]
pub unsafe fn IsErrorStackData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ERROR_STACK_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsEvalContext_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::EVAL_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn IsFeedbackCell_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FEEDBACK_CELL_TYPE
}

#[inline(always)]
pub unsafe fn IsFeedbackMetadata_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FEEDBACK_METADATA_TYPE
}

#[inline(always)]
pub unsafe fn IsFeedbackVector_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FEEDBACK_VECTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsFiller_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FILLER_TYPE
}

#[inline(always)]
pub unsafe fn IsFixedArrayExact_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsFixedDoubleArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FIXED_DOUBLE_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsFloat16TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsFloat32TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsFloat64TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsForInEnumeratorHolder_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE
}

#[inline(always)]
pub unsafe fn IsForeign_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FOREIGN_TYPE
}

#[inline(always)]
pub unsafe fn IsFreeSpace_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FREE_SPACE_TYPE
}

#[inline(always)]
pub unsafe fn IsFunctionContext_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FUNCTION_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn IsFunctionTemplateInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FUNCTION_TEMPLATE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsFunctionTemplateRareData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsGlobalDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::GLOBAL_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsHashSeedWrapper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::HASH_SEED_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn IsHeapNumber_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::HEAP_NUMBER_TYPE
}

#[inline(always)]
pub unsafe fn IsHole_InstanceType(instance_type: InstanceType) -> bool { instance_type == instance_types::HOLE_TYPE }

#[inline(always)]
pub unsafe fn IsInstructionStream_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::INSTRUCTION_STREAM_TYPE
}

#[inline(always)]
pub unsafe fn IsInt16TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsInt32TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsInt8TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsInterceptorInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::INTERCEPTOR_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsInterpreterData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::INTERPRETER_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsIrRegExpData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::IR_REG_EXP_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsJSArgumentsObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ARGUMENTS_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsJSArrayBuffer_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ARRAY_BUFFER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSArrayIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ARRAY_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSArrayIteratorPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSAsyncDisposableStack_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE
}

#[inline(always)]
pub unsafe fn IsJSAsyncFromSyncIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSAsyncFunctionObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSAsyncGeneratorObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSBoundFunction_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_BOUND_FUNCTION_TYPE
}

#[inline(always)]
pub unsafe fn IsJSClassConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_CLASS_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSCollator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_COLLATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSContextExtensionObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSDataView_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_DATA_VIEW_TYPE
}

#[inline(always)]
pub unsafe fn IsJSDate_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_DATE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSDateTimeFormat_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_DATE_TIME_FORMAT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSDeferredModuleNamespace_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSDetachedTypedArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsJSDisplayNames_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_DISPLAY_NAMES_TYPE
}

#[inline(always)]
pub unsafe fn IsJSDurationFormat_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_DURATION_FORMAT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSError_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ERROR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSExternalObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_EXTERNAL_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSFinalizationRegistry_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_FINALIZATION_REGISTRY_TYPE
}

#[inline(always)]
pub unsafe fn IsJSFunctionWithoutPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSGlobalObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_GLOBAL_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSGlobalProxy_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_GLOBAL_PROXY_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorConcatHelper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorDropHelper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_DROP_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorFilterHelper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_FILTER_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorFlatMapHelper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorMapHelper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_MAP_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorTakeHelper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_TAKE_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorZipKeyedHelper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSLastDummyApiObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSListFormat_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_LIST_FORMAT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSLocale_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_LOCALE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSMap_InstanceType(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_MAP_TYPE }

#[inline(always)]
pub unsafe fn IsJSMapIteratorPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSMapKeyIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_MAP_KEY_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSMapKeyValueIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSMapValueIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_MAP_VALUE_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSMessageObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_MESSAGE_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSNumberFormat_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_NUMBER_FORMAT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSObjectExact_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSObjectPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_OBJECT_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSPluralRules_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_PLURAL_RULES_TYPE
}

#[inline(always)]
pub unsafe fn IsJSPrimitiveWrapper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_PRIMITIVE_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSPromise_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_PROMISE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSPromiseConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_PROMISE_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSPromisePrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_PROMISE_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSProxy_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_PROXY_TYPE
}

#[inline(always)]
pub unsafe fn IsJSRabGsabDataView_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE
}

#[inline(always)]
pub unsafe fn IsJSRawJson_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_RAW_JSON_TYPE
}

#[inline(always)]
pub unsafe fn IsJSRegExp_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_REG_EXP_TYPE
}

#[inline(always)]
pub unsafe fn IsJSRegExpConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSRegExpPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_REG_EXP_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSRegExpStringIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSRelativeTimeFormat_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_RELATIVE_TIME_FORMAT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSegmentIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SEGMENT_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSegmenter_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SEGMENTER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSegments_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SEGMENTS_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSet_InstanceType(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_SET_TYPE }

#[inline(always)]
pub unsafe fn IsJSSetIteratorPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSetKeyValueIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSetPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SET_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSetValueIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SET_VALUE_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSShadowRealm_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SHADOW_REALM_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSpecialApiObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SPECIAL_API_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSStringIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_STRING_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSStringIteratorPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSyncDisposableStack_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalDuration_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_DURATION_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalInstant_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_INSTANT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainDate_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainDateTime_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainMonthDay_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainTime_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainYearMonth_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalZonedDateTime_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTypedArrayPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSV8BreakIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_V8_BREAK_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSValidIteratorWrapper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSWeakMap_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_WEAK_MAP_TYPE
}

#[inline(always)]
pub unsafe fn IsJSWeakRef_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_WEAK_REF_TYPE
}

#[inline(always)]
pub unsafe fn IsJSWeakSet_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_WEAK_SET_TYPE
}

#[inline(always)]
pub unsafe fn IsJSWrappedFunction_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_WRAPPED_FUNCTION_TYPE
}

#[inline(always)]
pub unsafe fn IsLoadHandler_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::LOAD_HANDLER_TYPE
}

#[inline(always)]
pub unsafe fn IsMegaDomHandler_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::MEGA_DOM_HANDLER_TYPE
}

#[inline(always)]
pub unsafe fn IsModuleContext_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::MODULE_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn IsModuleRequest_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::MODULE_REQUEST_TYPE
}

#[inline(always)]
pub unsafe fn IsNameDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::NAME_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsNameToIndexHashTable_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE
}

#[inline(always)]
pub unsafe fn IsNativeContext_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::NATIVE_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn IsNumberDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::NUMBER_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsObjectBoilerplateDescription_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE
}

#[inline(always)]
pub unsafe fn IsObjectTemplateInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::OBJECT_TEMPLATE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsOddball_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ODDBALL_TYPE
}

#[inline(always)]
pub unsafe fn IsOnHeapBasicBlockProfilerData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsOrderedHashMap_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ORDERED_HASH_MAP_TYPE
}

#[inline(always)]
pub unsafe fn IsOrderedHashSet_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ORDERED_HASH_SET_TYPE
}

#[inline(always)]
pub unsafe fn IsOrderedNameDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ORDERED_NAME_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsPreparseData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PREPARSE_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsPromiseCapability_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROMISE_CAPABILITY_TYPE
}

#[inline(always)]
pub unsafe fn IsPromiseFulfillReactionJobTask_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE
}

#[inline(always)]
pub unsafe fn IsPromiseReaction_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROMISE_REACTION_TYPE
}

#[inline(always)]
pub unsafe fn IsPromiseRejectReactionJobTask_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE
}

#[inline(always)]
pub unsafe fn IsPromiseResolveThenableJobTask_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE
}

#[inline(always)]
pub unsafe fn IsPropertyArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROPERTY_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsPropertyCell_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROPERTY_CELL_TYPE
}

#[inline(always)]
pub unsafe fn IsPropertyDescriptorObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsProtectedFixedArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROTECTED_FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsProtectedWeakFixedArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsPrototypeInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROTOTYPE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsPrototypeSharedClosureInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsRegExpBoilerplateDescription_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE
}

#[inline(always)]
pub unsafe fn IsRegExpDataWrapper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::REG_EXP_DATA_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn IsRegExpMatchInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::REG_EXP_MATCH_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsRegisteredSymbolTable_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::REGISTERED_SYMBOL_TABLE_TYPE
}

#[inline(always)]
pub unsafe fn IsScopeInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SCOPE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsScript_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SCRIPT_TYPE
}

#[inline(always)]
pub unsafe fn IsScriptContext_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SCRIPT_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn IsScriptContextTable_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SCRIPT_CONTEXT_TABLE_TYPE
}

#[inline(always)]
pub unsafe fn IsScriptOrModule_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SCRIPT_OR_MODULE_TYPE
}

#[inline(always)]
pub unsafe fn IsSharedFunctionInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SHARED_FUNCTION_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsSharedFunctionInfoWrapper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn IsSimpleNameDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SIMPLE_NAME_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsSimpleNumberDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsSloppyArgumentsElements_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE
}

#[inline(always)]
pub unsafe fn IsSmallOrderedHashMap_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SMALL_ORDERED_HASH_MAP_TYPE
}

#[inline(always)]
pub unsafe fn IsSmallOrderedHashSet_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SMALL_ORDERED_HASH_SET_TYPE
}

#[inline(always)]
pub unsafe fn IsSmallOrderedNameDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsSortState_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SORT_STATE_TYPE
}

#[inline(always)]
pub unsafe fn IsSourceTextModule_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SOURCE_TEXT_MODULE_TYPE
}

#[inline(always)]
pub unsafe fn IsSourceTextModuleInfoEntry_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE
}

#[inline(always)]
pub unsafe fn IsStackFrameInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::STACK_FRAME_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsStackTraceInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::STACK_TRACE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsStoreHandler_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::STORE_HANDLER_TYPE
}

#[inline(always)]
pub unsafe fn IsSwissNameDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SWISS_NAME_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsSymbol_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SYMBOL_TYPE
}

#[inline(always)]
pub unsafe fn IsSyntheticModule_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SYNTHETIC_MODULE_TYPE
}

#[inline(always)]
pub unsafe fn IsTemplateObjectDescription_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE
}

#[inline(always)]
pub unsafe fn IsTransitionArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TRANSITION_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsTrustedByteArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TRUSTED_BYTE_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsTrustedFixedArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TRUSTED_FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsTrustedForeign_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TRUSTED_FOREIGN_TYPE
}

#[inline(always)]
pub unsafe fn IsTrustedWeakFixedArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsTuple2_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TUPLE2_TYPE
}

#[inline(always)]
pub unsafe fn IsTurbofanBitsetType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOFAN_BITSET_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurbofanHeapConstantType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurbofanOtherNumberConstantType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurbofanRangeType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOFAN_RANGE_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurbofanUnionType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOFAN_UNION_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurboshaftFloat64RangeType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurboshaftFloat64SetType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord32RangeType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord32SetType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord64RangeType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord64SetType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsUint16TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsUint32TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsUint8ClampedTypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsUint8TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithPreparseDataAndJob_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithoutPreparseDataWithJob_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE
}

#[inline(always)]
pub unsafe fn IsUninitializedHeapNumber_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmCapiFunctionData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_CAPI_FUNCTION_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmContinuationObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_CONTINUATION_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmCustomMap_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_CUSTOM_MAP_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmCustomMapWrapper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmDispatchTable_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_DISPATCH_TABLE_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmDispatchTableForImports_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmExceptionPackage_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_EXCEPTION_PACKAGE_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmExceptionTag_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_EXCEPTION_TAG_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmExportedFunctionData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmFastApiCallData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_FAST_API_CALL_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmFuncRef_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_FUNC_REF_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmGlobalObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_GLOBAL_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmImportData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_IMPORT_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmInstanceObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_INSTANCE_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmInternalFunction_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_INTERNAL_FUNCTION_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmMemoryObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_MEMORY_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmModuleObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_MODULE_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmResumeData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_RESUME_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmStackObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_STACK_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmStringViewIter_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_STRING_VIEW_ITER_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmStruct_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_STRUCT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmSuspenderObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_SUSPENDER_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmSuspendingObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_SUSPENDING_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmTableObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_TABLE_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmTagObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_TAG_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmTrustedInstanceData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmTypeInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_TYPE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmValueObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_VALUE_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWeakArrayList_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WEAK_ARRAY_LIST_TYPE
}

#[inline(always)]
pub unsafe fn IsWeakCell_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WEAK_CELL_TYPE
}

#[inline(always)]
pub unsafe fn IsWeakHomomorphicFixedArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsWithContext_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WITH_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn IsAccessCheckInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsAccessCheckInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsAccessorInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kAccessorInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsAccessorPair(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kAccessorPairMap, map_object)
}

#[inline(always)]
pub unsafe fn IsAliasedArgumentsEntry(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsAliasedArgumentsEntry_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsAllocationSite(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kAllocationSiteMap, map_object)
}

#[inline(always)]
pub unsafe fn IsArrayBoilerplateDescription(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kArrayBoilerplateDescriptionMap, map_object)
}

#[inline(always)]
pub unsafe fn IsArrayList(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsArrayList_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsAsyncGeneratorRequest(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsAsyncGeneratorRequest_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsAsyncResumeTask(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsAsyncResumeTask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsAtomRegExpData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsAtomRegExpData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsAwaitContext(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsAwaitContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsBigInt(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsBigInt_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsBigIntBase(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsBigIntBase_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsBigint64TypedArrayConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsBigint64TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsBiguint64TypedArrayConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsBiguint64TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsBlockContext(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsBlockContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsBreakPoint(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kBreakPointMap, map_object)
}

#[inline(always)]
pub unsafe fn IsBreakPointInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kBreakPointInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsByteArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kByteArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn IsBytecodeArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(120, map_object)
}

#[inline(always)]
pub unsafe fn IsBytecodeWrapper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsBytecodeWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsCallSiteInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsCallSiteInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsCallableTask(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsCallableTask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsCallbackTask(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsCallbackTask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsCatchContext(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsCatchContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsCell(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kCellMap, map_object)
}

#[inline(always)]
pub unsafe fn IsClassBoilerplate(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsClassBoilerplate_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsClassPositions(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsClassPositions_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsClosureFeedbackCellArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsClosureFeedbackCellArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsCode(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kCodeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsCodeWrapper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsCodeWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsContextCell(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kContextCellMap, map_object)
}

#[inline(always)]
pub unsafe fn IsCoverageInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kCoverageInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsCppGCManagedBase(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsCppGCManagedBase_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsCppHeapExternalObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsCppHeapExternalObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsDebugEvaluateContext(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsDebugEvaluateContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsDebugInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kDebugInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsDebugScriptScopeInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsDebugScriptScopeInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsDescriptorArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kDescriptorArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn IsDictionaryTemplateInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kDictionaryTemplateInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsDoubleStringCache(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsDoubleStringCache_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsEmbedderDataArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsEmbedderDataArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsEnumCache(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsEnumCache_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsEphemeronHashTable(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsEphemeronHashTable_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsErrorStackData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsErrorStackData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsEvalContext(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsEvalContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFeedbackCell(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsFeedbackCell_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFeedbackMetadata(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsFeedbackMetadata_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFeedbackVector(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kFeedbackVectorMap, map_object)
}

#[inline(always)]
pub unsafe fn IsFiller(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsFiller_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFixedArrayExact(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsFixedArrayExact_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFixedDoubleArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(12, map_object)
}

#[inline(always)]
pub unsafe fn IsFloat16TypedArrayConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsFloat16TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFloat32TypedArrayConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsFloat32TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFloat64TypedArrayConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsFloat64TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsForInEnumeratorHolder(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsForInEnumeratorHolder_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsForeign(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsForeign_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFreeSpace(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kFreeSpaceMap, map_object)
}

#[inline(always)]
pub unsafe fn IsFunctionContext(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsFunctionContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFunctionTemplateInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kFunctionTemplateInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsFunctionTemplateRareData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsFunctionTemplateRareData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsGlobalDictionary(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kGlobalDictionaryMap, map_object)
}

#[inline(always)]
pub unsafe fn IsHashSeedWrapper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsHashSeedWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsHeapNumber(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kHeapNumberMap, map_object)
}

#[inline(always)]
pub unsafe fn IsHole(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsHole_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsInstructionStream(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kInstructionStreamMap, map_object)
}

#[inline(always)]
pub unsafe fn IsInt16TypedArrayConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsInt16TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsInt32TypedArrayConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsInt32TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsInt8TypedArrayConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsInt8TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsInterceptorInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsInterceptorInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsInterpreterData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kInterpreterDataMap, map_object)
}

#[inline(always)]
pub unsafe fn IsIrRegExpData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsIrRegExpData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSArgumentsObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSArgumentsObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSArrayBuffer(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSArrayBuffer_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSArrayConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSArrayIterator(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSArrayIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSArrayIteratorPrototype(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSArrayIteratorPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSAsyncDisposableStack(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSAsyncDisposableStack_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSAsyncFromSyncIterator(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSAsyncFromSyncIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSAsyncFunctionObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSAsyncFunctionObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSAsyncGeneratorObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSAsyncGeneratorObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSBoundFunction(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSBoundFunction_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSClassConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSClassConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSCollator(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSCollator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSContextExtensionObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSContextExtensionObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDataView(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSDataView_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDate(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSDate_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDateTimeFormat(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSDateTimeFormat_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDeferredModuleNamespace(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSDeferredModuleNamespace_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDetachedTypedArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSDetachedTypedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDisplayNames(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSDisplayNames_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDurationFormat(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSDurationFormat_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSError(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSError_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSExternalObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSExternalObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSFinalizationRegistry(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSFinalizationRegistry_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSFunctionWithoutPrototype(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSFunctionWithoutPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSGlobalObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSGlobalObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSGlobalProxy(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSGlobalProxy_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorConcatHelper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSIteratorConcatHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorDropHelper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSIteratorDropHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorFilterHelper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSIteratorFilterHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorFlatMapHelper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSIteratorFlatMapHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorMapHelper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSIteratorMapHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorPrototype(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSIteratorPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorTakeHelper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSIteratorTakeHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorZipKeyedHelper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSIteratorZipKeyedHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSLastDummyApiObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSLastDummyApiObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSListFormat(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSListFormat_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSLocale(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSLocale_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSMap(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSMap_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSMapIteratorPrototype(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSMapIteratorPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSMapKeyIterator(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSMapKeyIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSMapKeyValueIterator(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSMapKeyValueIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSMapValueIterator(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSMapValueIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSMessageObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSMessageObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSNumberFormat(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSNumberFormat_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSObjectExact(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSObjectExact_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSObjectPrototype(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSObjectPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSPluralRules(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSPluralRules_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSPrimitiveWrapper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSPrimitiveWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSPromise(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSPromise_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSPromiseConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSPromiseConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSPromisePrototype(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSPromisePrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSProxy(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSProxy_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSRabGsabDataView(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSRabGsabDataView_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSRawJson(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSRawJson_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSRegExp(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSRegExp_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSRegExpConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSRegExpConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSRegExpPrototype(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSRegExpPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSRegExpStringIterator(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSRegExpStringIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSRelativeTimeFormat(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSRelativeTimeFormat_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSegmentIterator(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSSegmentIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSegmenter(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSSegmenter_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSegments(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSSegments_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSet(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSSet_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSetIteratorPrototype(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSSetIteratorPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSetKeyValueIterator(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSSetKeyValueIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSetPrototype(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSSetPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSetValueIterator(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSSetValueIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSShadowRealm(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSShadowRealm_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSpecialApiObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSSpecialApiObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSStringIterator(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSStringIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSStringIteratorPrototype(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSStringIteratorPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSyncDisposableStack(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSSyncDisposableStack_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalDuration(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSTemporalDuration_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalInstant(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSTemporalInstant_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainDate(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSTemporalPlainDate_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainDateTime(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSTemporalPlainDateTime_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainMonthDay(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSTemporalPlainMonthDay_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainTime(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSTemporalPlainTime_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainYearMonth(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSTemporalPlainYearMonth_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalZonedDateTime(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSTemporalZonedDateTime_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTypedArrayPrototype(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSTypedArrayPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSV8BreakIterator(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSV8BreakIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSValidIteratorWrapper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSValidIteratorWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSWeakMap(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSWeakMap_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSWeakRef(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSWeakRef_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSWeakSet(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSWeakSet_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSWrappedFunction(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSWrappedFunction_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsLoadHandler(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsLoadHandler_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsMegaDomHandler(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kMegaDomHandlerMap, map_object)
}

#[inline(always)]
pub unsafe fn IsModuleContext(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsModuleContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsModuleRequest(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsModuleRequest_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsNameDictionary(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kNameDictionaryMap, map_object)
}

#[inline(always)]
pub unsafe fn IsNameToIndexHashTable(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsNameToIndexHashTable_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsNativeContext(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsNativeContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsNumberDictionary(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsNumberDictionary_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsObjectBoilerplateDescription(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsObjectBoilerplateDescription_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsObjectTemplateInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kObjectTemplateInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsOddball(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMapRange(
        pair::<u32, u32> { first: crate::static_roots::UndefinedMap, second: crate::static_roots::BooleanMap },
        map_object,
    )
}

#[inline(always)]
pub unsafe fn IsOnHeapBasicBlockProfilerData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kOnHeapBasicBlockProfilerDataMap, map_object)
}

#[inline(always)]
pub unsafe fn IsOrderedHashMap(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsOrderedHashMap_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsOrderedHashSet(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsOrderedHashSet_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsOrderedNameDictionary(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kOrderedNameDictionaryMap, map_object)
}

#[inline(always)]
pub unsafe fn IsPreparseData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kPreparseDataMap, map_object)
}

#[inline(always)]
pub unsafe fn IsPromiseCapability(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsPromiseCapability_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPromiseFulfillReactionJobTask(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsPromiseFulfillReactionJobTask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPromiseReaction(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsPromiseReaction_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPromiseRejectReactionJobTask(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsPromiseRejectReactionJobTask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPromiseResolveThenableJobTask(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsPromiseResolveThenableJobTask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPropertyArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kPropertyArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn IsPropertyCell(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kGlobalPropertyCellMap, map_object)
}

#[inline(always)]
pub unsafe fn IsPropertyDescriptorObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsPropertyDescriptorObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsProtectedFixedArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsProtectedFixedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsProtectedWeakFixedArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsProtectedWeakFixedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPrototypeInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kPrototypeInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsPrototypeSharedClosureInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsPrototypeSharedClosureInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsRegExpBoilerplateDescription(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsRegExpBoilerplateDescription_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsRegExpDataWrapper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsRegExpDataWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsRegExpMatchInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsRegExpMatchInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsRegisteredSymbolTable(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsRegisteredSymbolTable_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsScopeInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kScopeInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsScript(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsScript_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsScriptContext(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsScriptContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsScriptContextTable(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsScriptContextTable_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsScriptOrModule(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsScriptOrModule_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsSharedFunctionInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kSharedFunctionInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsSharedFunctionInfoWrapper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsSharedFunctionInfoWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsSimpleNameDictionary(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsSimpleNameDictionary_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsSimpleNumberDictionary(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsSimpleNumberDictionary_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsSloppyArgumentsElements(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kSloppyArgumentsElementsMap, map_object)
}

#[inline(always)]
pub unsafe fn IsSmallOrderedHashMap(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kSmallOrderedHashMapMap, map_object)
}

#[inline(always)]
pub unsafe fn IsSmallOrderedHashSet(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kSmallOrderedHashSetMap, map_object)
}

#[inline(always)]
pub unsafe fn IsSmallOrderedNameDictionary(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kSmallOrderedNameDictionaryMap, map_object)
}

#[inline(always)]
pub unsafe fn IsSortState(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kSortStateMap, map_object)
}

#[inline(always)]
pub unsafe fn IsSourceTextModule(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsSourceTextModule_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsSourceTextModuleInfoEntry(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsSourceTextModuleInfoEntry_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsStackFrameInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsStackFrameInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsStackTraceInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsStackTraceInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsStoreHandler(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsStoreHandler_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsSwissNameDictionary(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kSwissNameDictionaryMap, map_object)
}

#[inline(always)]
pub unsafe fn IsSymbol(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kSymbolMap, map_object)
}

#[inline(always)]
pub unsafe fn IsSyntheticModule(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsSyntheticModule_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTemplateObjectDescription(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsTemplateObjectDescription_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTransitionArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kTransitionArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTrustedByteArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsTrustedByteArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTrustedFixedArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsTrustedFixedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTrustedForeign(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsTrustedForeign_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTrustedWeakFixedArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsTrustedWeakFixedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTuple2(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kTuple2Map, map_object)
}

#[inline(always)]
pub unsafe fn IsTurbofanBitsetType(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kTurbofanBitsetTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurbofanHeapConstantType(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kTurbofanHeapConstantTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurbofanOtherNumberConstantType(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kTurbofanOtherNumberConstantTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurbofanRangeType(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kTurbofanRangeTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurbofanUnionType(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kTurbofanUnionTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurboshaftFloat64RangeType(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kTurboshaftFloat64RangeTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurboshaftFloat64SetType(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kTurboshaftFloat64SetTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord32RangeType(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kTurboshaftWord32RangeTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord32SetType(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kTurboshaftWord32SetTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord64RangeType(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kTurboshaftWord64RangeTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord64SetType(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kTurboshaftWord64SetTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsUint16TypedArrayConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsUint16TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUint32TypedArrayConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsUint32TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUint8ClampedTypedArrayConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsUint8ClampedTypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUint8TypedArrayConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsUint8TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithPreparseDataAndJob(
    map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) -> bool {
    IsUncompiledDataWithPreparseDataAndJob_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithoutPreparseDataWithJob(
    map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) -> bool {
    IsUncompiledDataWithoutPreparseDataWithJob_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUninitializedHeapNumber(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kUninitializedHeapNumberMap, map_object)
}

#[inline(always)]
pub unsafe fn IsWasmArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmCapiFunctionData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmCapiFunctionData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmContinuationObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmContinuationObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmCustomMap(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmCustomMap_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmCustomMapWrapper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmCustomMapWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmDispatchTable(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmDispatchTable_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmDispatchTableForImports(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmDispatchTableForImports_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmExceptionPackage(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmExceptionPackage_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmExceptionTag(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmExceptionTag_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmExportedFunctionData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmExportedFunctionData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmFastApiCallData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kWasmFastApiCallDataMap, map_object)
}

#[inline(always)]
pub unsafe fn IsWasmFuncRef(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmFuncRef_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmGlobalObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmGlobalObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmImportData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmImportData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmInstanceObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmInstanceObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmInternalFunction(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmInternalFunction_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmMemoryObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmMemoryObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmModuleObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmModuleObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmResumeData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmResumeData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmStackObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmStackObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmStringViewIter(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kWasmStringViewIterMap, map_object)
}

#[inline(always)]
pub unsafe fn IsWasmStruct(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmStruct_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmSuspenderObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmSuspenderObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmSuspendingObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmSuspendingObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmTableObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmTableObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmTagObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmTagObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmTrustedInstanceData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmTrustedInstanceData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmTypeInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmTypeInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmValueObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmValueObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWeakArrayList(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kWeakArrayListMap, map_object)
}

#[inline(always)]
pub unsafe fn IsWeakCell(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kWeakCellMap, map_object)
}

#[inline(always)]
pub unsafe fn IsWeakHomomorphicFixedArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMap(root_index::kWeakHomomorphicFixedArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn IsWithContext(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWithContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

/// Checks if value is in range [lower_limit, higher_limit] using a single
/// branch. Assumes that the input instance type is valid.
#[inline(always)]
pub unsafe fn IsInstanceTypeInRange(value: InstanceType, lower_limit: InstanceType, upper_limit: InstanceType) -> bool {
    if lower_limit == instance_types::FIRST_TYPE {
        return value <= upper_limit;
    }
    if upper_limit == instance_types::LAST_TYPE {
        return value >= lower_limit;
    }
    base_IsInRange_T_T_T_20_87e67(value, lower_limit, upper_limit)
}

#[inline(always)]
pub unsafe fn IsCallableJSFunction_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_CALLABLE_JS_FUNCTION_TYPE,
        instance_types::LAST_CALLABLE_JS_FUNCTION_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsContext_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(instance_type, instance_types::FIRST_CONTEXT_TYPE, instance_types::LAST_CONTEXT_TYPE)
}

#[inline(always)]
pub unsafe fn IsDataHandler_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_DATA_HANDLER_TYPE,
        instance_types::LAST_DATA_HANDLER_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsExposedTrustedObject_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_EXPOSED_TRUSTED_OBJECT_TYPE,
        instance_types::LAST_EXPOSED_TRUSTED_OBJECT_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsFixedArray_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(instance_type, instance_types::FIRST_FIXED_ARRAY_TYPE, instance_types::LAST_FIXED_ARRAY_TYPE)
}

#[inline(always)]
pub unsafe fn IsFixedArrayBase_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_FIXED_ARRAY_BASE_TYPE,
        instance_types::LAST_FIXED_ARRAY_BASE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsHashTable_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(instance_type, instance_types::FIRST_HASH_TABLE_TYPE, instance_types::LAST_HASH_TABLE_TYPE)
}

#[inline(always)]
pub unsafe fn IsJSAPIObjectWithEmbedderSlots_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_APIOBJECT_WITH_EMBEDDER_SLOTS_TYPE,
        instance_types::LAST_JS_APIOBJECT_WITH_EMBEDDER_SLOTS_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSApiObject_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_API_OBJECT_TYPE,
        instance_types::LAST_JS_API_OBJECT_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSArrayBufferView_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_ARRAY_BUFFER_VIEW_TYPE,
        instance_types::LAST_JS_ARRAY_BUFFER_VIEW_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSCollection_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_COLLECTION_TYPE,
        instance_types::LAST_JS_COLLECTION_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSCollectionIterator_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_COLLECTION_ITERATOR_TYPE,
        instance_types::LAST_JS_COLLECTION_ITERATOR_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSCustomElementsObject_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_CUSTOM_ELEMENTS_OBJECT_TYPE,
        instance_types::LAST_JS_CUSTOM_ELEMENTS_OBJECT_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSDataViewOrRabGsabDataView_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_TYPE,
        instance_types::LAST_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSDisposableStackBase_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_DISPOSABLE_STACK_BASE_TYPE,
        instance_types::LAST_JS_DISPOSABLE_STACK_BASE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSFunction_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(instance_type, instance_types::FIRST_JS_FUNCTION_TYPE, instance_types::LAST_JS_FUNCTION_TYPE)
}

#[inline(always)]
pub unsafe fn IsJSFunctionOrBoundFunctionOrWrappedFunction_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_TYPE,
        instance_types::LAST_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSFunctionWithPrototype_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_FUNCTION_WITH_PROTOTYPE_TYPE,
        instance_types::LAST_JS_FUNCTION_WITH_PROTOTYPE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSGeneratorObject_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_GENERATOR_OBJECT_TYPE,
        instance_types::LAST_JS_GENERATOR_OBJECT_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSInternalPrototypeBase_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_INTERNAL_PROTOTYPE_BASE_TYPE,
        instance_types::LAST_JS_INTERNAL_PROTOTYPE_BASE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSIteratorHelper_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_ITERATOR_HELPER_TYPE,
        instance_types::LAST_JS_ITERATOR_HELPER_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSIteratorHelperSimple_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_ITERATOR_HELPER_SIMPLE_TYPE,
        instance_types::LAST_JS_ITERATOR_HELPER_SIMPLE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSIteratorZipHelper_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_ITERATOR_ZIP_HELPER_TYPE,
        instance_types::LAST_JS_ITERATOR_ZIP_HELPER_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSMapIterator_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_MAP_ITERATOR_TYPE,
        instance_types::LAST_JS_MAP_ITERATOR_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSModuleNamespace_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_MODULE_NAMESPACE_TYPE,
        instance_types::LAST_JS_MODULE_NAMESPACE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSObject_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(instance_type, instance_types::FIRST_JS_OBJECT_TYPE, instance_types::LAST_JS_OBJECT_TYPE)
}

#[inline(always)]
pub unsafe fn IsJSObjectWithEmbedderSlots_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE,
        instance_types::LAST_JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSReceiver_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(instance_type, instance_types::FIRST_JS_RECEIVER_TYPE, instance_types::LAST_JS_RECEIVER_TYPE)
}

#[inline(always)]
pub unsafe fn IsJSSetIterator_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_SET_ITERATOR_TYPE,
        instance_types::LAST_JS_SET_ITERATOR_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSSpecialObject_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_SPECIAL_OBJECT_TYPE,
        instance_types::LAST_JS_SPECIAL_OBJECT_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSTypedArray_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_TYPED_ARRAY_TYPE,
        instance_types::LAST_JS_TYPED_ARRAY_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsJSWeakCollection_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_JS_WEAK_COLLECTION_TYPE,
        instance_types::LAST_JS_WEAK_COLLECTION_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsMap_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(instance_type, instance_types::FIRST_MAP_TYPE, instance_types::LAST_MAP_TYPE)
}

#[inline(always)]
pub unsafe fn IsMicrotask_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(instance_type, instance_types::FIRST_MICROTASK_TYPE, instance_types::LAST_MICROTASK_TYPE)
}

#[inline(always)]
pub unsafe fn IsModule_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(instance_type, instance_types::FIRST_MODULE_TYPE, instance_types::LAST_MODULE_TYPE)
}

#[inline(always)]
pub unsafe fn IsName_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(instance_type, instance_types::FIRST_NAME_TYPE, instance_types::LAST_NAME_TYPE)
}

#[inline(always)]
pub unsafe fn IsPrimitiveHeapObject_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_PRIMITIVE_HEAP_OBJECT_TYPE,
        instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsPromiseReactionJobTask_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_PROMISE_REACTION_JOB_TASK_TYPE,
        instance_types::LAST_PROMISE_REACTION_JOB_TASK_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsRegExpData_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_REG_EXP_DATA_TYPE,
        instance_types::LAST_REG_EXP_DATA_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsSmallOrderedHashTable_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_SMALL_ORDERED_HASH_TABLE_TYPE,
        instance_types::LAST_SMALL_ORDERED_HASH_TABLE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsString_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(instance_type, instance_types::FIRST_STRING_TYPE, LAST_STRING_TYPE)
}

#[inline(always)]
pub unsafe fn IsStruct_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(instance_type, instance_types::FIRST_STRUCT_TYPE, instance_types::LAST_STRUCT_TYPE)
}

#[inline(always)]
pub unsafe fn IsTemplateInfo_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_TEMPLATE_INFO_TYPE,
        instance_types::LAST_TEMPLATE_INFO_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsTemplateInfoWithProperties_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_TEMPLATE_INFO_WITH_PROPERTIES_TYPE,
        instance_types::LAST_TEMPLATE_INFO_WITH_PROPERTIES_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsTrustedFixedArrayBase_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_TRUSTED_FIXED_ARRAY_BASE_TYPE,
        instance_types::LAST_TRUSTED_FIXED_ARRAY_BASE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsTrustedObject_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_TRUSTED_OBJECT_TYPE,
        instance_types::LAST_TRUSTED_OBJECT_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsTurbofanType_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_TURBOFAN_TYPE_TYPE,
        instance_types::LAST_TURBOFAN_TYPE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsTurboshaftFloat64Type_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_TURBOSHAFT_FLOAT64_TYPE_TYPE,
        instance_types::LAST_TURBOSHAFT_FLOAT64_TYPE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsTurboshaftType_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_TURBOSHAFT_TYPE_TYPE,
        instance_types::LAST_TURBOSHAFT_TYPE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord32Type_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_TURBOSHAFT_WORD32_TYPE_TYPE,
        instance_types::LAST_TURBOSHAFT_WORD32_TYPE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord64Type_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_TURBOSHAFT_WORD64_TYPE_TYPE,
        instance_types::LAST_TURBOSHAFT_WORD64_TYPE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsTypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_TYPED_ARRAY_CONSTRUCTOR_TYPE,
        instance_types::LAST_TYPED_ARRAY_CONSTRUCTOR_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsUncompiledData_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_UNCOMPILED_DATA_TYPE,
        instance_types::LAST_UNCOMPILED_DATA_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithPreparseData_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE,
        instance_types::LAST_UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithoutPreparseData_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE,
        instance_types::LAST_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsWasmFunctionData_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_WASM_FUNCTION_DATA_TYPE,
        instance_types::LAST_WASM_FUNCTION_DATA_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsWasmObject_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(instance_type, instance_types::FIRST_WASM_OBJECT_TYPE, instance_types::LAST_WASM_OBJECT_TYPE)
}

#[inline(always)]
pub unsafe fn IsWeakFixedArray_InstanceType(instance_type: InstanceType) -> bool {
    IsInstanceTypeInRange(
        instance_type,
        instance_types::FIRST_WEAK_FIXED_ARRAY_TYPE,
        instance_types::LAST_WEAK_FIXED_ARRAY_TYPE,
    )
}

#[inline(always)]
pub unsafe fn IsCallableJSFunction(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsCallableJSFunction_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsContext(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsDataHandler(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsDataHandler_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsExposedTrustedObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsExposedTrustedObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFixedArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsFixedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFixedArrayBase(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsFixedArrayBase_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsHashTable(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsHashTable_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSAPIObjectWithEmbedderSlots(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSAPIObjectWithEmbedderSlots_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSApiObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSApiObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSArrayBufferView(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSArrayBufferView_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSCollection(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSCollection_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSCollectionIterator(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSCollectionIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSCustomElementsObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSCustomElementsObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDataViewOrRabGsabDataView(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSDataViewOrRabGsabDataView_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDisposableStackBase(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSDisposableStackBase_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSFunction(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSFunction_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSFunctionOrBoundFunctionOrWrappedFunction(
    map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) -> bool {
    IsJSFunctionOrBoundFunctionOrWrappedFunction_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSFunctionWithPrototype(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSFunctionWithPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSGeneratorObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSGeneratorObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSInternalPrototypeBase(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSInternalPrototypeBase_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorHelper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSIteratorHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorHelperSimple(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSIteratorHelperSimple_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorZipHelper(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSIteratorZipHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSMapIterator(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSMapIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSModuleNamespace(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSModuleNamespace_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSObjectWithEmbedderSlots(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSObjectWithEmbedderSlots_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSReceiver(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSReceiver_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSetIterator(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSSetIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSpecialObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSSpecialObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTypedArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSTypedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSWeakCollection(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSWeakCollection_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsMap(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsMap_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsMicrotask(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsMicrotask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsModule(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsModule_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsName(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMapRange(
        pair::<u32, u32> { first: kStringMapLowerBound, second: crate::static_roots::SymbolMap },
        map_object,
    )
}

#[inline(always)]
pub unsafe fn IsPrimitiveHeapObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsPrimitiveHeapObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPromiseReactionJobTask(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsPromiseReactionJobTask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsRegExpData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsRegExpData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsSmallOrderedHashTable(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMapRange(
        pair::<u32, u32> {
            first: crate::static_roots::SmallOrderedHashMapMap,
            second: crate::static_roots::SmallOrderedNameDictionaryMap,
        },
        map_object,
    )
}

#[inline(always)]
pub unsafe fn IsString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMapRange(pair::<u32, u32> { first: kStringMapLowerBound, second: kStringMapUpperBound }, map_object)
}

#[inline(always)]
pub unsafe fn IsStruct(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsStruct_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTemplateInfo(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsTemplateInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTemplateInfoWithProperties(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsTemplateInfoWithProperties_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTrustedFixedArrayBase(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsTrustedFixedArrayBase_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTrustedObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsTrustedObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTurbofanType(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMapRange(
        pair::<u32, u32> {
            first: crate::static_roots::TurbofanBitsetTypeMap,
            second: crate::static_roots::TurbofanOtherNumberConstantTypeMap,
        },
        map_object,
    )
}

#[inline(always)]
pub unsafe fn IsTurboshaftFloat64Type(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsTurboshaftFloat64Type_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTurboshaftType(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsTurboshaftType_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord32Type(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsTurboshaftWord32Type_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord64Type(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsTurboshaftWord64Type_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTypedArrayConstructor(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsTypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUncompiledData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsUncompiledData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithPreparseData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsUncompiledDataWithPreparseData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithoutPreparseData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsUncompiledDataWithoutPreparseData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmFunctionData(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmFunctionData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWasmObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWeakFixedArray(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsWeakFixedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsHeapObject(instance_type: InstanceType) -> bool { true }

#[inline(always)]
pub unsafe fn IsInternalizedString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (kIsNotStringMask | kIsNotInternalizedMask)) == (kStringTag | kInternalizedTag)
}

#[inline(always)]
pub unsafe fn IsInternalizedString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kInternalizedString, map_object)
}

#[inline(always)]
pub unsafe fn IsSeqString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (kIsNotStringMask | kStringRepresentationMask)) == kSeqStringTag
}

#[inline(always)]
pub unsafe fn IsSeqString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kSeqString, map_object)
}

#[inline(always)]
pub unsafe fn IsSeqOneByteString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsSeqString(map_object) && IsOneByteString(map_object)
}

#[inline(always)]
pub unsafe fn IsSeqTwoByteString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsSeqString(map_object) && IsTwoByteString(map_object)
}

#[inline(always)]
pub unsafe fn IsExternalString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (kIsNotStringMask | kStringRepresentationMask)) == kExternalStringTag
}

#[inline(always)]
pub unsafe fn IsExternalString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kExternalString, map_object)
}

#[inline(always)]
pub unsafe fn IsExternalOneByteString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsExternalString(map_object) && IsOneByteString(map_object)
}

#[inline(always)]
pub unsafe fn IsExternalTwoByteString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsExternalString(map_object) && IsTwoByteString(map_object)
}

#[inline(always)]
pub unsafe fn IsUncachedExternalString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (kIsNotStringMask | kUncachedExternalStringMask | kStringRepresentationMask))
        == (kExternalStringTag | kUncachedExternalStringTag)
}

#[inline(always)]
pub unsafe fn IsUncachedExternalString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kUncachedExternalString, map_object)
}

#[inline(always)]
pub unsafe fn IsConsString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (kIsNotStringMask | kStringRepresentationMask)) == kConsStringTag
}

#[inline(always)]
pub unsafe fn IsConsString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kConsString, map_object)
}

#[inline(always)]
pub unsafe fn IsSlicedString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (kIsNotStringMask | kStringRepresentationMask)) == kSlicedStringTag
}

#[inline(always)]
pub unsafe fn IsSlicedString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kSlicedString, map_object)
}

#[inline(always)]
pub unsafe fn IsThinString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (kIsNotStringMask | kStringRepresentationMask)) == kThinStringTag
}

#[inline(always)]
pub unsafe fn IsThinString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kThinString, map_object)
}

#[inline(always)]
pub unsafe fn IsOneByteString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & kStringEncodingMask) == kOneByteStringTag
}

#[inline(always)]
pub unsafe fn IsOneByteString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    let ptr = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(map_object.base.base.ptr());
    (ptr & kStringMapEncodingMask) == kOneByteStringMapBit
}

#[inline(always)]
pub unsafe fn IsTwoByteString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & kStringEncodingMask) == kTwoByteStringTag
}

#[inline(always)]
pub unsafe fn IsTwoByteString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    let ptr = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(map_object.base.base.ptr());
    (ptr & kStringMapEncodingMask) == kTwoByteStringMapBit
}

#[inline(always)]
pub unsafe fn IsSharedString_InstanceType(instance_type: InstanceType) -> bool {
    // TODO(v8:12007): Set is_shared to true on internalized string when
    // v8_flags.shared_string_table is removed.
    (instance_type as u32 & kSharedStringMask) == kSharedStringTag
        || (FlagValues::shared_string_table.to_bool() && IsInternalizedString_InstanceType(instance_type))
}

#[inline(always)]
pub unsafe fn IsSharedString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    // TODO(v8:12007): Set is_shared to true on internalized string when
    // v8_flags.shared_string_table is removed.
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kSharedSeqString, map_object)
        || CheckInstanceMapRange(kUniqueMapRangeOfStringType::kSharedExternalString, map_object)
        || (FlagValues::shared_string_table.to_bool() && IsInternalizedString(map_object))
}

#[inline(always)]
pub unsafe fn IsIndirectString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kIndirectString, map_object)
}

#[inline(always)]
pub unsafe fn IsDirectString(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kDirectString, map_object)
}

#[inline(always)]
pub unsafe fn IsReferenceComparable(instance_type: InstanceType) -> bool {
    !IsString_InstanceType(instance_type)
        && !IsBigInt_InstanceType(instance_type)
        && instance_type != instance_types::HEAP_NUMBER_TYPE
}

#[inline(always)]
pub unsafe fn IsGcSafeCode(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool { IsCode(map_object) }

#[inline(always)]
pub unsafe fn IsAbstractCode_InstanceType(instance_type: InstanceType) -> bool {
    IsBytecodeArray_InstanceType(instance_type) || IsCode_InstanceType(instance_type)
}

#[inline(always)]
pub unsafe fn IsAbstractCode(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsAbstractCode_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFreeSpaceOrFiller(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    // Make sure that we can use fast immediate constants on arm64.
    CheckInstanceMapRange(
        pair::<u32, u32>::__Cr_new_T_T_141_d5787(
            crate::static_roots::FreeSpaceMap,
            crate::static_roots::TwoPointerFillerMap,
        ),
        map,
    )
}

/// These JSObject types are wrappers around a set of primitive values
/// and exist only for the purpose of passing the data across V8 Api.
/// They are not supposed to be ever leaked to user JS code and their maps
/// are not supposed to be ever extended or changed.
#[inline(always)]
pub unsafe fn IsMaybeReadOnlyJSObject_InstanceType(instance_type: InstanceType) -> bool {
    IsJSExternalObject_InstanceType(instance_type) || IsJSMessageObject_InstanceType(instance_type)
}

#[inline(always)]
pub unsafe fn IsMaybeReadOnlyJSObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsMaybeReadOnlyJSObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPropertyDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == PROPERTY_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsPropertyDictionary(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsPropertyDictionary_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSApiWrapperObject_InstanceType(instance_type: InstanceType) -> bool {
    IsJSAPIObjectWithEmbedderSlots_InstanceType(instance_type) || IsJSSpecialObject_InstanceType(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSApiWrapperObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSApiWrapperObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsCppHeapPointerWrapperObject_InstanceType(instance_type: InstanceType) -> bool {
    IsJSApiWrapperObject_InstanceType(instance_type)
        || IsCppHeapExternalObject_InstanceType(instance_type)
        || IsCppGCManagedBase_InstanceType(instance_type)
        || IsEmbedderDataArray_InstanceType(instance_type)
        || IsExternalString_InstanceType(instance_type)
}

#[inline(always)]
pub unsafe fn IsCppHeapPointerWrapperObject(map_object: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsCppHeapPointerWrapperObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline]
pub unsafe fn IsContextMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool { IsContext(map) }

#[inline]
pub unsafe fn IsFreeSpaceOrFillerMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsFreeSpaceOrFiller(map)
}

#[inline]
pub unsafe fn IsHeapNumberMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool { IsHeapNumber(map) }

#[inline]
pub unsafe fn IsJSApiWrapperObjectMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSApiWrapperObject(map)
}

#[inline]
pub unsafe fn IsJSArgumentsObjectMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSArgumentsObject(map)
}

#[inline]
pub unsafe fn IsJSArrayMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool { IsJSArray(map) }

#[inline]
pub unsafe fn IsJSErrorMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool { IsJSError(map) }

#[inline]
pub unsafe fn IsJSFunctionWithoutPrototypeMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSFunctionWithoutPrototype(map)
}

#[inline]
pub unsafe fn IsJSGlobalObjectMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool { IsJSGlobalObject(map) }

#[inline]
pub unsafe fn IsJSGlobalProxyMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool { IsJSGlobalProxy(map) }

#[inline]
pub unsafe fn IsJSModuleNamespaceMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsJSModuleNamespace(map)
}

#[inline]
pub unsafe fn IsJSObjectMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool { IsJSObject(map) }

#[inline]
pub unsafe fn IsJSProxyMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool { IsJSProxy(map) }

#[inline]
pub unsafe fn IsJSReceiverMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool { IsJSReceiver(map) }

#[inline]
pub unsafe fn IsJSTypedArrayMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool { IsJSTypedArray(map) }

#[inline]
pub unsafe fn IsMaybeReadOnlyJSObjectMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    IsMaybeReadOnlyJSObject(map)
}

#[inline]
pub unsafe fn IsStringMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool { IsString(map) }

#[inline]
pub unsafe fn IsWasmCustomMapMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool { IsWasmCustomMap(map) }

#[inline]
pub unsafe fn IsWasmObjectMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool { IsWasmObject(map) }

#[inline]
pub unsafe fn IsAnyWasmObjectMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
    // Most Wasm object types form a contiguous range and can be covered by a
    // single generated range-based check, but WASM_CUSTOM_MAP_TYPE is separate.
    IsWasmObjectMap(map) || IsWasmCustomMapMap(map)
}

/// We use the full 16 bits of the instance_type field to encode heap object
/// instance types. All the high-order bits (bits 7-15) are cleared if the object
/// is a string, and contain set bits if it is not a string.
pub const kIsNotStringMask: u32 = !((1i32 << 7) - 1) as u32;

pub const kStringTag: u32 = 0;

/// For strings, bits 0-2 indicate the representation of the string. In
/// particular, bit 0 indicates whether the string is direct or indirect.
pub const kStringRepresentationMask: u32 = (1 << 3) - 1;

pub type StringRepresentationTag = u32;
pub const kSeqStringTag: StringRepresentationTag = 0;
pub const kConsStringTag: StringRepresentationTag = 1;
pub const kExternalStringTag: StringRepresentationTag = 2;
pub const kSlicedStringTag: StringRepresentationTag = 3;
pub const kThinStringTag: StringRepresentationTag = 5;

pub const kIsIndirectStringMask: u32 = 1 << 0;

pub const kThinStringTagBit: u32 = 1 << 2;

/// For strings, bit 3 indicates whether the string consists of two-byte
/// characters or one-byte characters.
pub const kStringEncodingMask: u32 = 1 << 3;

pub const kTwoByteStringTag: u32 = 0;

pub const kOneByteStringTag: u32 = 1 << 3;

/// Combined tags for convenience (add more if needed).
pub const kStringRepresentationAndEncodingMask: u32 = kStringRepresentationMask | kStringEncodingMask;

pub const kSeqOneByteStringTag: u32 = kSeqStringTag | kOneByteStringTag;

pub const kSeqTwoByteStringTag: u32 = kSeqStringTag | kTwoByteStringTag;

/// For strings, bit 4 indicates whether the data pointer of an external string
/// is cached. Note that the string representation is expected to be
/// kExternalStringTag.
pub const kUncachedExternalStringMask: u32 = 1 << 4;

pub const kUncachedExternalStringTag: u32 = 1 << 4;

/// For strings, bit 5 indicates that the string is accessible by more than one
/// thread. Note that a string that is allocated in the shared heap is not
/// accessible by more than one thread until it is explicitly shared (e.g. by
/// postMessage).
///
/// Runtime code that shares strings with other threads directly need to manually
/// set this bit.
///
/// TODO(v8:12007): External strings cannot be shared yet.
///
/// TODO(v8:12007): This bit is currently ignored on internalized strings, which
/// are either always shared or always not shared depending on
/// v8_flags.shared_string_table. This will be hardcoded once
/// v8_flags.shared_string_table is removed.
pub const kSharedStringMask: u32 = 1 << 5;

pub const kSharedStringTag: u32 = 1 << 5;

/// For strings, bit 6 indicates that the string is internalized (if not set) or
/// isn't (if set). It is the highest string bit so that it forms a contiguous
/// run with kIsNotStringMask: the combined "is not an internalized string" mask
/// is then a logical immediate on arm64.
pub const kIsNotInternalizedMask: u32 = 1 << 6;

pub const kNotInternalizedTag: u32 = 1 << 6;

pub const kInternalizedTag: u32 = 0;

/// A ConsString with an empty string as the right side is a candidate
/// for being shortcut by the garbage collector. We don't allocate any
/// non-flat internalized strings, so we do not shortcut them thereby
/// avoiding turning internalized strings into strings. The bit-masks
/// below contain the internalized bit as additional safety.
/// See heap.cc, mark-compact.cc and heap-visitor.cc.
pub const kShortcutTypeMask: u32 = kIsNotStringMask | kIsNotInternalizedMask | kStringRepresentationMask;

pub const kShortcutTypeTag: u32 = kConsStringTag | kNotInternalizedTag;

#[inline]
pub unsafe fn IsShortcutCandidate(type_: i32) -> bool { (type_ as u32 & kShortcutTypeMask) == kShortcutTypeTag }

pub type InstanceType = u16;

// See the comment on the matching guard inside the enum above. Same
// rationale: file-scope references to symbols the harvest hasn't
// emitted yet are skipped during metagen's bootstrap parse.

/// This constant is defined outside of the InstanceType enum because the
/// string instance types are sparse and there's no such string instance type.
/// But it's still useful for range checks to have such a value.
pub const LAST_STRING_TYPE: InstanceType = (instance_types::FIRST_NONSTRING_TYPE as i32 - 1) as InstanceType;

pub const PROPERTY_DICTIONARY_TYPE: InstanceType = instance_types::NAME_DICTIONARY_TYPE;
