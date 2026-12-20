// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/instance-type-inl.h, src/objects/instance-type.h

use crate::src::base::bounds::{IsInRange_InstanceType_InstanceType, IsInRange_u32_u32};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::copies::lib::__optional::optional::{
    __optional_copy_assign_base_RootIndex_1, __optional_copy_base_RootIndex_1, __optional_destruct_base_RootIndex_1,
    __optional_move_assign_base_RootIndex_1, __optional_move_base_RootIndex_1, __optional_storage_base_RootIndex,
    optional_RootIndex, optional_pair_u32_u32,
};
use crate::src::copies::lib::__utility::pair::{pair_60e3, pair_InstanceType_InstanceType, pair_u32_u32};
use crate::src::copies::lib::array::{array_426c, array_u32_1032};
use crate::src::flags::flags::FlagValues;
use crate::src::gen_::intl_wasm::static_roots::{StaticReadOnlyRoot, StaticReadOnlyRootsPointerTable};
use crate::src::objects::map::Map;
use crate::src::objects::tagged::Tagged_Map;
use crate::src::roots::roots::{RootIndex, root_index};

impl Map {
    #[inline]
    pub unsafe fn TryGetMapRootIdxFor(type_: InstanceType) -> optional_RootIndex {
        match type_ {
            PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kPromiseFulfillReactionJobTaskMap);
            }
            PROMISE_REJECT_REACTION_JOB_TASK_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kPromiseRejectReactionJobTaskMap);
            }
            ASYNC_RESUME_TASK_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kAsyncResumeTaskMap),
            CALLABLE_TASK_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kCallableTaskMap),
            CALLBACK_TASK_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kCallbackTaskMap),
            PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kPromiseResolveThenableJobTaskMap);
            }
            ACCESS_CHECK_INFO_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kAccessCheckInfoMap),
            ACCESSOR_PAIR_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kAccessorPairMap),
            ALIASED_ARGUMENTS_ENTRY_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kAliasedArgumentsEntryMap);
            }
            ARRAY_BOILERPLATE_DESCRIPTION_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kArrayBoilerplateDescriptionMap);
            }
            ASYNC_GENERATOR_REQUEST_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kAsyncGeneratorRequestMap);
            }
            BREAK_POINT_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kBreakPointMap),
            BREAK_POINT_INFO_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kBreakPointInfoMap),
            BYTECODE_WRAPPER_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kBytecodeWrapperMap),
            CALL_SITE_INFO_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kCallSiteInfoMap),
            CLASS_BOILERPLATE_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kClassBoilerplateMap),
            CLASS_POSITIONS_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kClassPositionsMap),
            CODE_WRAPPER_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kCodeWrapperMap),
            DEBUG_SCRIPT_SCOPE_INFO_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kDebugScriptScopeInfoMap);
            }
            ENUM_CACHE_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kEnumCacheMap),
            ERROR_STACK_DATA_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kErrorStackDataMap),
            FOR_IN_ENUMERATOR_HOLDER_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kForInEnumeratorHolderMap);
            }
            FUNCTION_TEMPLATE_RARE_DATA_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kFunctionTemplateRareDataMap);
            }
            MODULE_REQUEST_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kModuleRequestMap),
            PROMISE_CAPABILITY_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kPromiseCapabilityMap),
            PROMISE_REACTION_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kPromiseReactionMap),
            PROPERTY_DESCRIPTOR_OBJECT_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kPropertyDescriptorObjectMap);
            }
            PROTOTYPE_INFO_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kPrototypeInfoMap),
            PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kPrototypeSharedClosureInfoMap);
            }
            REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kRegExpBoilerplateDescriptionMap);
            }
            REG_EXP_DATA_WRAPPER_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kRegExpDataWrapperMap),
            SCRIPT_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kScriptMap),
            SCRIPT_OR_MODULE_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kScriptOrModuleMap),
            SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kSourceTextModuleInfoEntryMap);
            }
            STACK_FRAME_INFO_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kStackFrameInfoMap),
            STACK_TRACE_INFO_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kStackTraceInfoMap),
            TEMPLATE_OBJECT_DESCRIPTION_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kTemplateObjectDescriptionMap);
            }
            TUPLE2_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kTuple2Map),
            WASM_EXCEPTION_TAG_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kWasmExceptionTagMap),
            ALLOCATION_SITE_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kAllocationSiteMap),
            DESCRIPTOR_ARRAY_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kDescriptorArrayMap),
            ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kOnHeapBasicBlockProfilerDataMap);
            }
            TURBOFAN_BITSET_TYPE_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kTurbofanBitsetTypeMap);
            }
            TURBOFAN_UNION_TYPE_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kTurbofanUnionTypeMap),
            TURBOFAN_RANGE_TYPE_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kTurbofanRangeTypeMap),
            TURBOFAN_HEAP_CONSTANT_TYPE_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kTurbofanHeapConstantTypeMap);
            }
            TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kTurbofanOtherNumberConstantTypeMap);
            }
            TURBOSHAFT_WORD32_RANGE_TYPE_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kTurboshaftWord32RangeTypeMap);
            }
            TURBOSHAFT_WORD32_SET_TYPE_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kTurboshaftWord32SetTypeMap);
            }
            TURBOSHAFT_WORD64_RANGE_TYPE_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kTurboshaftWord64RangeTypeMap);
            }
            TURBOSHAFT_WORD64_SET_TYPE_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kTurboshaftWord64SetTypeMap);
            }
            TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kTurboshaftFloat64RangeTypeMap);
            }
            TURBOSHAFT_FLOAT64_SET_TYPE_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kTurboshaftFloat64SetTypeMap);
            }
            SORT_STATE_TYPE => return optional_RootIndex::new_RootIndex_0(root_index::kSortStateMap),
            WASM_FAST_API_CALL_DATA_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kWasmFastApiCallDataMap);
            }
            WASM_STRING_VIEW_ITER_TYPE => {
                return optional_RootIndex::new_RootIndex_0(root_index::kWasmStringViewIterMap);
            }
            _ => {}
        }
        optional_RootIndex::new()
    }
}

#[inline(always)]
pub unsafe fn UniqueMapOfInstanceType(type_: InstanceType) -> optional_RootIndex {
    if type_ == SYMBOL_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kSymbolMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == BIG_INT_BASE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == HEAP_NUMBER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kHeapNumberMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ODDBALL_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == PROMISE_FULFILL_REACTION_JOB_TASK_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == PROMISE_REJECT_REACTION_JOB_TASK_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ASYNC_RESUME_TASK_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == CALLABLE_TASK_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == CALLBACK_TASK_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == LOAD_HANDLER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == STORE_HANDLER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ACCESS_CHECK_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ACCESSOR_PAIR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kAccessorPairMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ALIASED_ARGUMENTS_ENTRY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ARRAY_BOILERPLATE_DESCRIPTION_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kArrayBoilerplateDescriptionMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ASYNC_GENERATOR_REQUEST_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == BREAK_POINT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kBreakPointMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == BREAK_POINT_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kBreakPointInfoMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == BYTECODE_WRAPPER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == CALL_SITE_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == CLASS_BOILERPLATE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == CLASS_POSITIONS_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == CODE_WRAPPER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == DEBUG_SCRIPT_SCOPE_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ENUM_CACHE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ERROR_STACK_DATA_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == FEEDBACK_CELL_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == FOR_IN_ENUMERATOR_HOLDER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == FUNCTION_TEMPLATE_RARE_DATA_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == MODULE_REQUEST_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == PROMISE_CAPABILITY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == PROMISE_REACTION_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == PROPERTY_DESCRIPTOR_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == PROTOTYPE_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kPrototypeInfoMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == PROTOTYPE_SHARED_CLOSURE_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == REG_EXP_BOILERPLATE_DESCRIPTION_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == REG_EXP_DATA_WRAPPER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SCRIPT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SCRIPT_OR_MODULE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == STACK_FRAME_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == STACK_TRACE_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TEMPLATE_OBJECT_DESCRIPTION_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TUPLE2_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kTuple2Map,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_EXCEPTION_TAG_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ATOM_REG_EXP_DATA_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == IR_REG_EXP_DATA_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_CAPI_FUNCTION_DATA_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_EXPORTED_FUNCTION_DATA_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == BYTECODE_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 120, __engaged_: true },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == CODE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kCodeMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == DEBUG_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kDebugInfoMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == INTERPRETER_DATA_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kInterpreterDataMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_DISPATCH_TABLE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_INTERNAL_FUNCTION_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_SUSPENDER_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_TRUSTED_INSTANCE_DATA_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == PROTECTED_FIXED_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == PROTECTED_WEAK_FIXED_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TRUSTED_BYTE_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TRUSTED_FIXED_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TRUSTED_WEAK_FIXED_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == INSTRUCTION_STREAM_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kInstructionStreamMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SHARED_FUNCTION_INFO_WRAPPER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TRUSTED_FOREIGN_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_IMPORT_DATA_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_CUSTOM_MAP_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == FOREIGN_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == EPHEMERON_HASH_TABLE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == GLOBAL_DICTIONARY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kGlobalDictionaryMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == NAME_DICTIONARY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kNameDictionaryMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == NAME_TO_INDEX_HASH_TABLE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == NUMBER_DICTIONARY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == REGISTERED_SYMBOL_TABLE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SIMPLE_NAME_DICTIONARY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SIMPLE_NUMBER_DICTIONARY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ORDERED_HASH_MAP_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ORDERED_HASH_SET_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ORDERED_NAME_DICTIONARY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kOrderedNameDictionaryMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TRANSITION_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kTransitionArrayMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == BYTE_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kByteArrayMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == CLOSURE_FEEDBACK_CELL_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == FIXED_DOUBLE_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 12, __engaged_: true },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == OBJECT_BOILERPLATE_DESCRIPTION_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == REG_EXP_MATCH_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SLOPPY_ARGUMENTS_ELEMENTS_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kSloppyArgumentsElementsMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kWeakHomomorphicFixedArrayMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == AWAIT_CONTEXT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == BLOCK_CONTEXT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == CATCH_CONTEXT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == DEBUG_EVALUATE_CONTEXT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == EVAL_CONTEXT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == FUNCTION_CONTEXT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == MODULE_CONTEXT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == NATIVE_CONTEXT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SCRIPT_CONTEXT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WITH_CONTEXT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kTurboshaftFloat64RangeTypeMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TURBOSHAFT_FLOAT64_SET_TYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kTurboshaftFloat64SetTypeMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TURBOSHAFT_WORD32_RANGE_TYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kTurboshaftWord32RangeTypeMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TURBOSHAFT_WORD32_SET_TYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kTurboshaftWord32SetTypeMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TURBOSHAFT_WORD64_RANGE_TYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kTurboshaftWord64RangeTypeMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TURBOSHAFT_WORD64_SET_TYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kTurboshaftWord64SetTypeMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TURBOFAN_BITSET_TYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kTurbofanBitsetTypeMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TURBOFAN_HEAP_CONSTANT_TYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kTurbofanHeapConstantTypeMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kTurbofanOtherNumberConstantTypeMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TURBOFAN_RANGE_TYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kTurbofanRangeTypeMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == TURBOFAN_UNION_TYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kTurbofanUnionTypeMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SMALL_ORDERED_HASH_MAP_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kSmallOrderedHashMapMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SMALL_ORDERED_HASH_SET_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kSmallOrderedHashSetMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SMALL_ORDERED_NAME_DICTIONARY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kSmallOrderedNameDictionaryMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == FUNCTION_TEMPLATE_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kFunctionTemplateInfoMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == OBJECT_TEMPLATE_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kObjectTemplateInfoMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == DICTIONARY_TEMPLATE_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kDictionaryTemplateInfoMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SOURCE_TEXT_MODULE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SYNTHETIC_MODULE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ACCESSOR_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kAccessorInfoMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ALLOCATION_SITE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kAllocationSiteMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ARRAY_LIST_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == CELL_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kCellMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == CONTEXT_CELL_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kContextCellMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == COVERAGE_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kCoverageInfoMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == CPP_GCMANAGED_BASE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == CPP_HEAP_EXTERNAL_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == DESCRIPTOR_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kDescriptorArrayMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == DOUBLE_STRING_CACHE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == EMBEDDER_DATA_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == FEEDBACK_METADATA_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == FEEDBACK_VECTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kFeedbackVectorMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == FILLER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == FREE_SPACE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kFreeSpaceMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == HASH_SEED_WRAPPER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == HOLE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == INTERCEPTOR_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == MEGA_DOM_HANDLER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kMegaDomHandlerMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kOnHeapBasicBlockProfilerDataMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == PREPARSE_DATA_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kPreparseDataMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == PROPERTY_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kPropertyArrayMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == PROPERTY_CELL_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kGlobalPropertyCellMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SCOPE_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kScopeInfoMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SCRIPT_CONTEXT_TABLE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SHARED_FUNCTION_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kSharedFunctionInfoMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SORT_STATE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kSortStateMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == SWISS_NAME_DICTIONARY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kSwissNameDictionaryMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == UNINITIALIZED_HEAP_NUMBER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kUninitializedHeapNumberMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_CONTINUATION_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_FAST_API_CALL_DATA_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kWasmFastApiCallDataMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_FUNC_REF_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_RESUME_DATA_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_STACK_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_STRING_VIEW_ITER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kWasmStringViewIterMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_TYPE_INFO_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WEAK_ARRAY_LIST_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kWeakArrayListMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WEAK_CELL_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 {
                                    __val_: root_index::kWeakCellMap,
                                    __engaged_: true,
                                },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_STRUCT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_PROXY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_DEFERRED_MODULE_NAMESPACE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_GLOBAL_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_GLOBAL_PROXY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_SPECIAL_API_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_PRIMITIVE_WRAPPER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_LAST_DUMMY_API_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_DATA_VIEW_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_RAB_GSAB_DATA_VIEW_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_DETACHED_TYPED_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ARRAY_BUFFER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ARRAY_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_PROMISE_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_REG_EXP_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_CLASS_CONSTRUCTOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_BOUND_FUNCTION_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_WRAPPED_FUNCTION_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ARRAY_ITERATOR_PROTOTYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ITERATOR_PROTOTYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_MAP_ITERATOR_PROTOTYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_OBJECT_PROTOTYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_PROMISE_PROTOTYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_REG_EXP_PROTOTYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_SET_ITERATOR_PROTOTYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_SET_PROTOTYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_STRING_ITERATOR_PROTOTYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_TYPED_ARRAY_PROTOTYPE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ITERATOR_CONCAT_HELPER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ITERATOR_DROP_HELPER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ITERATOR_FILTER_HELPER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ITERATOR_FLAT_MAP_HELPER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ITERATOR_MAP_HELPER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ITERATOR_TAKE_HELPER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ITERATOR_ZIP_KEYED_HELPER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_MAP_KEY_ITERATOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_MAP_KEY_VALUE_ITERATOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_MAP_VALUE_ITERATOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_SET_KEY_VALUE_ITERATOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_SET_VALUE_ITERATOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ASYNC_DISPOSABLE_STACK_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_SYNC_DISPOSABLE_STACK_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ASYNC_FUNCTION_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ASYNC_GENERATOR_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_MAP_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_SET_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_PROMISE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_WEAK_MAP_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_WEAK_SET_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ARGUMENTS_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ARRAY_ITERATOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ASYNC_FROM_SYNC_ITERATOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_COLLATOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_CONTEXT_EXTENSION_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_DATE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_DATE_TIME_FORMAT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_DISPLAY_NAMES_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_DURATION_FORMAT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_ERROR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_EXTERNAL_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_FINALIZATION_REGISTRY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_LIST_FORMAT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_LOCALE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_MESSAGE_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_NUMBER_FORMAT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_PLURAL_RULES_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_RAW_JSON_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_REG_EXP_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_REG_EXP_STRING_ITERATOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_RELATIVE_TIME_FORMAT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_SEGMENT_ITERATOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_SEGMENTER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_SEGMENTS_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_SHADOW_REALM_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_STRING_ITERATOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_TEMPORAL_DURATION_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_TEMPORAL_INSTANT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_TEMPORAL_PLAIN_DATE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_TEMPORAL_PLAIN_DATE_TIME_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_TEMPORAL_PLAIN_TIME_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_TEMPORAL_ZONED_DATE_TIME_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_V8_BREAK_ITERATOR_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_VALID_ITERATOR_WRAPPER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_WEAK_REF_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_CUSTOM_MAP_WRAPPER_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_EXCEPTION_PACKAGE_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_GLOBAL_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_INSTANCE_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_MEMORY_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_MODULE_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_SUSPENDING_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_TABLE_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_TAG_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == WASM_VALUE_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == BIGINT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == JS_OBJECT_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    if type_ == FIXED_ARRAY_TYPE {
        return optional_RootIndex {
            base: __optional_move_assign_base_RootIndex_1 {
                base: __optional_copy_assign_base_RootIndex_1 {
                    base: __optional_move_base_RootIndex_1 {
                        base: __optional_copy_base_RootIndex_1 {
                            base: __optional_storage_base_RootIndex {
                                base: __optional_destruct_base_RootIndex_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        };
    }
    Map::TryGetMapRootIdxFor(type_)
}

pub static kUniqueMapRangeOfInstanceTypeRangeList: rt::Const<array_426c> = rt::Const::new(array_426c {
    __elems_: [
        pair_60e3 {
            first: pair_InstanceType_InstanceType { first: 0, second: 127 },
            second: pair_u32_u32 { first: 0, second: 1061 },
        },
        pair_60e3 {
            first: pair_InstanceType_InstanceType { first: 0, second: 128 },
            second: pair_u32_u32 { first: 0, second: 1101 },
        },
        pair_60e3 {
            first: pair_InstanceType_InstanceType { first: 131, second: 131 },
            second: pair_u32_u32 { first: 1181, second: 1261 },
        },
        pair_60e3 {
            first: pair_InstanceType_InstanceType { first: 130, second: 131 },
            second: pair_u32_u32 { first: 1181, second: 1301 },
        },
        pair_60e3 {
            first: pair_InstanceType_InstanceType { first: 129, second: 130 },
            second: pair_u32_u32 { first: 1301, second: 1341 },
        },
        pair_60e3 {
            first: pair_InstanceType_InstanceType { first: 248, second: 250 },
            second: pair_u32_u32 { first: 2637, second: 2717 },
        },
        pair_60e3 {
            first: pair_InstanceType_InstanceType { first: 243, second: 247 },
            second: pair_u32_u32 { first: 6153, second: 6313 },
        },
        pair_60e3 {
            first: pair_InstanceType_InstanceType { first: 0, second: 0 },
            second: pair_u32_u32 { first: 0, second: 0 },
        },
    ],
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct kUniqueMapRangeOfStringType {
    pub _empty: u8,
}

impl kUniqueMapRangeOfStringType {
    pub const kSeqString: pair_u32_u32 = pair_u32_u32 { first: 0, second: 341 };

    pub const kInternalizedString: pair_u32_u32 = pair_u32_u32 { first: 301, second: 501 };

    pub const kExternalString: pair_u32_u32 = pair_u32_u32 { first: 381, second: 821 };

    pub const kUncachedExternalString: pair_u32_u32 = pair_u32_u32 { first: 461, second: 661 };

    pub const kConsString: pair_u32_u32 = pair_u32_u32 { first: 861, second: 901 };

    pub const kSlicedString: pair_u32_u32 = pair_u32_u32 { first: 941, second: 981 };

    pub const kThinString: pair_u32_u32 = pair_u32_u32 { first: 1021, second: 1061 };

    pub const kSharedSeqString: pair_u32_u32 = pair_u32_u32 { first: 0, second: 181 };

    pub const kSharedExternalString: pair_u32_u32 = pair_u32_u32 { first: 621, second: 741 };

    pub const kDirectString: pair_u32_u32 = pair_u32_u32 { first: 0, second: 821 };

    pub const kIndirectString: pair_u32_u32 = pair_u32_u32 { first: 861, second: 1061 };
}

// This one is very sneaky. String maps are laid out sequentially, and
// alternate between two-byte and one-byte. Since they're sequential, each
// address is one Map::kSize larger than the previous. This means that the LSB
// of the map size alternates being set and unset for alternating string map
// addresses, and therefore is on/off for all two-byte/one-byte strings. Which
// of the two has the on-bit depends on the current RO heap layout, so just
// sniff this by checking an arbitrary one-byte map's value.
pub const kStringMapEncodingMask: u32 = 8;

pub const kOneByteStringMapBit: u32 = StaticReadOnlyRoot::kSeqOneByteStringMap & kStringMapEncodingMask;

pub const kTwoByteStringMapBit: u32 = StaticReadOnlyRoot::kSeqTwoByteStringMap & kStringMapEncodingMask;

#[inline]
pub unsafe fn UniqueMapRangeOfInstanceTypeRange(first: InstanceType, last: InstanceType) -> optional_pair_u32_u32 {
    // Doesn't use range based for loop due to LLVM <11 bug re. constexpr
    // functions.
    for i in 0..8usize {
        if (*array_426c::op_index(kUniqueMapRangeOfInstanceTypeRangeList.p(), i)).first.first == first
            && (*array_426c::op_index(kUniqueMapRangeOfInstanceTypeRangeList.p(), i)).first.second == last
        {
            return optional_pair_u32_u32::new_pair_u32_u32_ref_0(
                (*array_426c::op_index(kUniqueMapRangeOfInstanceTypeRangeList.p(), i)).second,
            );
        }
    }
    optional_pair_u32_u32::new()
}

#[inline]
pub unsafe fn CheckInstanceMap(expected: RootIndex, map: Tagged_Map) -> bool {
    V8HeapCompressionScheme::CompressObject(map.base.base.ptr())
        == *array_u32_1032::op_index(StaticReadOnlyRootsPointerTable.p(), expected as usize)
}

#[inline]
pub unsafe fn CheckInstanceMapRange(expected: pair_u32_u32, map: Tagged_Map) -> bool {
    let ptr = V8HeapCompressionScheme::CompressObject(map.base.base.ptr());
    // Make the upper limit be the end of the map object, rather than the start;
    // this helps the C++ optimizer realize there are no "holes" between
    // neighbouring map ranges, such as string map ranges.
    IsInRange_u32_u32(ptr, expected.first, expected.second.wrapping_add(Map::kSize as u32).wrapping_sub(1))
}

#[inline(always)]
pub unsafe fn IsAccessCheckInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == ACCESS_CHECK_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsAccessorInfo_InstanceType(instance_type: InstanceType) -> bool { instance_type == ACCESSOR_INFO_TYPE }

#[inline(always)]
pub unsafe fn IsAccessorPair_InstanceType(instance_type: InstanceType) -> bool { instance_type == ACCESSOR_PAIR_TYPE }

#[inline(always)]
pub unsafe fn IsAliasedArgumentsEntry_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == ALIASED_ARGUMENTS_ENTRY_TYPE
}

#[inline(always)]
pub unsafe fn IsAllocationSite_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == ALLOCATION_SITE_TYPE
}

#[inline(always)]
pub unsafe fn IsArrayBoilerplateDescription_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == ARRAY_BOILERPLATE_DESCRIPTION_TYPE
}

#[inline(always)]
pub unsafe fn IsArrayList_InstanceType(instance_type: InstanceType) -> bool { instance_type == ARRAY_LIST_TYPE }

#[inline(always)]
pub unsafe fn IsAsyncGeneratorRequest_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == ASYNC_GENERATOR_REQUEST_TYPE
}

#[inline(always)]
pub unsafe fn IsAsyncResumeTask_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == ASYNC_RESUME_TASK_TYPE
}

#[inline(always)]
pub unsafe fn IsAtomRegExpData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == ATOM_REG_EXP_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsAwaitContext_InstanceType(instance_type: InstanceType) -> bool { instance_type == AWAIT_CONTEXT_TYPE }

#[inline(always)]
pub unsafe fn IsBigInt_InstanceType(instance_type: InstanceType) -> bool { instance_type == BIGINT_TYPE }

#[inline(always)]
pub unsafe fn IsBigIntBase_InstanceType(instance_type: InstanceType) -> bool { instance_type == BIG_INT_BASE_TYPE }

#[inline(always)]
pub unsafe fn IsBigint64TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsBiguint64TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsBlockContext_InstanceType(instance_type: InstanceType) -> bool { instance_type == BLOCK_CONTEXT_TYPE }

#[inline(always)]
pub unsafe fn IsBreakPoint_InstanceType(instance_type: InstanceType) -> bool { instance_type == BREAK_POINT_TYPE }

#[inline(always)]
pub unsafe fn IsBreakPointInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == BREAK_POINT_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsByteArray_InstanceType(instance_type: InstanceType) -> bool { instance_type == BYTE_ARRAY_TYPE }

#[inline(always)]
pub unsafe fn IsBytecodeArray_InstanceType(instance_type: InstanceType) -> bool { instance_type == BYTECODE_ARRAY_TYPE }

#[inline(always)]
pub unsafe fn IsBytecodeWrapper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == BYTECODE_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn IsCallSiteInfo_InstanceType(instance_type: InstanceType) -> bool { instance_type == CALL_SITE_INFO_TYPE }

#[inline(always)]
pub unsafe fn IsCallableTask_InstanceType(instance_type: InstanceType) -> bool { instance_type == CALLABLE_TASK_TYPE }

#[inline(always)]
pub unsafe fn IsCallbackTask_InstanceType(instance_type: InstanceType) -> bool { instance_type == CALLBACK_TASK_TYPE }

#[inline(always)]
pub unsafe fn IsCatchContext_InstanceType(instance_type: InstanceType) -> bool { instance_type == CATCH_CONTEXT_TYPE }

#[inline(always)]
pub unsafe fn IsCell_InstanceType(instance_type: InstanceType) -> bool { instance_type == CELL_TYPE }

#[inline(always)]
pub unsafe fn IsClassBoilerplate_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == CLASS_BOILERPLATE_TYPE
}

#[inline(always)]
pub unsafe fn IsClassPositions_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == CLASS_POSITIONS_TYPE
}

#[inline(always)]
pub unsafe fn IsClosureFeedbackCellArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == CLOSURE_FEEDBACK_CELL_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsCode_InstanceType(instance_type: InstanceType) -> bool { instance_type == CODE_TYPE }

#[inline(always)]
pub unsafe fn IsCodeWrapper_InstanceType(instance_type: InstanceType) -> bool { instance_type == CODE_WRAPPER_TYPE }

#[inline(always)]
pub unsafe fn IsContextCell_InstanceType(instance_type: InstanceType) -> bool { instance_type == CONTEXT_CELL_TYPE }

#[inline(always)]
pub unsafe fn IsCoverageInfo_InstanceType(instance_type: InstanceType) -> bool { instance_type == COVERAGE_INFO_TYPE }

#[inline(always)]
pub unsafe fn IsCppGCManagedBase_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == CPP_GCMANAGED_BASE_TYPE
}

#[inline(always)]
pub unsafe fn IsCppHeapExternalObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == CPP_HEAP_EXTERNAL_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsDebugEvaluateContext_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == DEBUG_EVALUATE_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn IsDebugInfo_InstanceType(instance_type: InstanceType) -> bool { instance_type == DEBUG_INFO_TYPE }

#[inline(always)]
pub unsafe fn IsDebugScriptScopeInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == DEBUG_SCRIPT_SCOPE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsDescriptorArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == DESCRIPTOR_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsDictionaryTemplateInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == DICTIONARY_TEMPLATE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsDoubleStringCache_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == DOUBLE_STRING_CACHE_TYPE
}

#[inline(always)]
pub unsafe fn IsEmbedderDataArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == EMBEDDER_DATA_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsEnumCache_InstanceType(instance_type: InstanceType) -> bool { instance_type == ENUM_CACHE_TYPE }

#[inline(always)]
pub unsafe fn IsEphemeronHashTable_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == EPHEMERON_HASH_TABLE_TYPE
}

#[inline(always)]
pub unsafe fn IsErrorStackData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == ERROR_STACK_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsEvalContext_InstanceType(instance_type: InstanceType) -> bool { instance_type == EVAL_CONTEXT_TYPE }

#[inline(always)]
pub unsafe fn IsFeedbackCell_InstanceType(instance_type: InstanceType) -> bool { instance_type == FEEDBACK_CELL_TYPE }

#[inline(always)]
pub unsafe fn IsFeedbackMetadata_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == FEEDBACK_METADATA_TYPE
}

#[inline(always)]
pub unsafe fn IsFeedbackVector_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == FEEDBACK_VECTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsFiller_InstanceType(instance_type: InstanceType) -> bool { instance_type == FILLER_TYPE }

#[inline(always)]
pub unsafe fn IsFixedArrayExact_InstanceType(instance_type: InstanceType) -> bool { instance_type == FIXED_ARRAY_TYPE }

#[inline(always)]
pub unsafe fn IsFixedDoubleArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == FIXED_DOUBLE_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsFloat16TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsFloat32TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsFloat64TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsForInEnumeratorHolder_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == FOR_IN_ENUMERATOR_HOLDER_TYPE
}

#[inline(always)]
pub unsafe fn IsForeign_InstanceType(instance_type: InstanceType) -> bool { instance_type == FOREIGN_TYPE }

#[inline(always)]
pub unsafe fn IsFreeSpace_InstanceType(instance_type: InstanceType) -> bool { instance_type == FREE_SPACE_TYPE }

#[inline(always)]
pub unsafe fn IsFunctionContext_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == FUNCTION_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn IsFunctionTemplateInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == FUNCTION_TEMPLATE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsFunctionTemplateRareData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == FUNCTION_TEMPLATE_RARE_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsGlobalDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == GLOBAL_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsHashSeedWrapper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == HASH_SEED_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn IsHeapNumber_InstanceType(instance_type: InstanceType) -> bool { instance_type == HEAP_NUMBER_TYPE }

#[inline(always)]
pub unsafe fn IsHole_InstanceType(instance_type: InstanceType) -> bool { instance_type == HOLE_TYPE }

#[inline(always)]
pub unsafe fn IsInstructionStream_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == INSTRUCTION_STREAM_TYPE
}

#[inline(always)]
pub unsafe fn IsInt16TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsInt32TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsInt8TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsInterceptorInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == INTERCEPTOR_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsInterpreterData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == INTERPRETER_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsIrRegExpData_InstanceType(instance_type: InstanceType) -> bool { instance_type == IR_REG_EXP_DATA_TYPE }

#[inline(always)]
pub unsafe fn IsJSArgumentsObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ARGUMENTS_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSArray_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_ARRAY_TYPE }

#[inline(always)]
pub unsafe fn IsJSArrayBuffer_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ARRAY_BUFFER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSArrayIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ARRAY_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSArrayIteratorPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ARRAY_ITERATOR_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSAsyncDisposableStack_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ASYNC_DISPOSABLE_STACK_TYPE
}

#[inline(always)]
pub unsafe fn IsJSAsyncFromSyncIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ASYNC_FROM_SYNC_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSAsyncFunctionObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ASYNC_FUNCTION_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSAsyncGeneratorObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ASYNC_GENERATOR_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSBoundFunction_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_BOUND_FUNCTION_TYPE
}

#[inline(always)]
pub unsafe fn IsJSClassConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_CLASS_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSCollator_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_COLLATOR_TYPE }

#[inline(always)]
pub unsafe fn IsJSContextExtensionObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_CONTEXT_EXTENSION_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSDataView_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_DATA_VIEW_TYPE }

#[inline(always)]
pub unsafe fn IsJSDate_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_DATE_TYPE }

#[inline(always)]
pub unsafe fn IsJSDateTimeFormat_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_DATE_TIME_FORMAT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSDeferredModuleNamespace_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_DEFERRED_MODULE_NAMESPACE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSDetachedTypedArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_DETACHED_TYPED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsJSDisplayNames_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_DISPLAY_NAMES_TYPE
}

#[inline(always)]
pub unsafe fn IsJSDurationFormat_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_DURATION_FORMAT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSError_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_ERROR_TYPE }

#[inline(always)]
pub unsafe fn IsJSExternalObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_EXTERNAL_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSFinalizationRegistry_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_FINALIZATION_REGISTRY_TYPE
}

#[inline(always)]
pub unsafe fn IsJSFunctionWithoutPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSGlobalObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_GLOBAL_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSGlobalProxy_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_GLOBAL_PROXY_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorConcatHelper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ITERATOR_CONCAT_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorDropHelper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ITERATOR_DROP_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorFilterHelper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ITERATOR_FILTER_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorFlatMapHelper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ITERATOR_FLAT_MAP_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorMapHelper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ITERATOR_MAP_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ITERATOR_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorTakeHelper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ITERATOR_TAKE_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSIteratorZipKeyedHelper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_ITERATOR_ZIP_KEYED_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSLastDummyApiObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_LAST_DUMMY_API_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSListFormat_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_LIST_FORMAT_TYPE }

#[inline(always)]
pub unsafe fn IsJSLocale_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_LOCALE_TYPE }

#[inline(always)]
pub unsafe fn IsJSMap_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_MAP_TYPE }

#[inline(always)]
pub unsafe fn IsJSMapIteratorPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_MAP_ITERATOR_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSMapKeyIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_MAP_KEY_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSMapKeyValueIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_MAP_KEY_VALUE_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSMapValueIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_MAP_VALUE_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSMessageObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_MESSAGE_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSNumberFormat_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_NUMBER_FORMAT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSObjectExact_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_OBJECT_TYPE }

#[inline(always)]
pub unsafe fn IsJSObjectPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_OBJECT_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSPluralRules_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_PLURAL_RULES_TYPE
}

#[inline(always)]
pub unsafe fn IsJSPrimitiveWrapper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_PRIMITIVE_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSPromise_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_PROMISE_TYPE }

#[inline(always)]
pub unsafe fn IsJSPromiseConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_PROMISE_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSPromisePrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_PROMISE_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSProxy_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_PROXY_TYPE }

#[inline(always)]
pub unsafe fn IsJSRabGsabDataView_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_RAB_GSAB_DATA_VIEW_TYPE
}

#[inline(always)]
pub unsafe fn IsJSRawJson_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_RAW_JSON_TYPE }

#[inline(always)]
pub unsafe fn IsJSRegExp_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_REG_EXP_TYPE }

#[inline(always)]
pub unsafe fn IsJSRegExpConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_REG_EXP_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSRegExpPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_REG_EXP_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSRegExpStringIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_REG_EXP_STRING_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSRelativeTimeFormat_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_RELATIVE_TIME_FORMAT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSegmentIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_SEGMENT_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSegmenter_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_SEGMENTER_TYPE }

#[inline(always)]
pub unsafe fn IsJSSegments_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_SEGMENTS_TYPE }

#[inline(always)]
pub unsafe fn IsJSSet_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_SET_TYPE }

#[inline(always)]
pub unsafe fn IsJSSetIteratorPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_SET_ITERATOR_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSetKeyValueIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_SET_KEY_VALUE_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSetPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_SET_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSetValueIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_SET_VALUE_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSShadowRealm_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_SHADOW_REALM_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSpecialApiObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_SPECIAL_API_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSStringIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_STRING_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSStringIteratorPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_STRING_ITERATOR_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSSyncDisposableStack_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_SYNC_DISPOSABLE_STACK_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalDuration_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_TEMPORAL_DURATION_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalInstant_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_TEMPORAL_INSTANT_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainDate_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_TEMPORAL_PLAIN_DATE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainDateTime_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_TEMPORAL_PLAIN_DATE_TIME_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainMonthDay_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainTime_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_TEMPORAL_PLAIN_TIME_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainYearMonth_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTemporalZonedDateTime_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_TEMPORAL_ZONED_DATE_TIME_TYPE
}

#[inline(always)]
pub unsafe fn IsJSTypedArrayPrototype_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_TYPED_ARRAY_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsJSV8BreakIterator_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_V8_BREAK_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn IsJSValidIteratorWrapper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_VALID_ITERATOR_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn IsJSWeakMap_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_WEAK_MAP_TYPE }

#[inline(always)]
pub unsafe fn IsJSWeakRef_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_WEAK_REF_TYPE }

#[inline(always)]
pub unsafe fn IsJSWeakSet_InstanceType(instance_type: InstanceType) -> bool { instance_type == JS_WEAK_SET_TYPE }

#[inline(always)]
pub unsafe fn IsJSWrappedFunction_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == JS_WRAPPED_FUNCTION_TYPE
}

#[inline(always)]
pub unsafe fn IsLoadHandler_InstanceType(instance_type: InstanceType) -> bool { instance_type == LOAD_HANDLER_TYPE }

#[inline(always)]
pub unsafe fn IsMegaDomHandler_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == MEGA_DOM_HANDLER_TYPE
}

#[inline(always)]
pub unsafe fn IsModuleContext_InstanceType(instance_type: InstanceType) -> bool { instance_type == MODULE_CONTEXT_TYPE }

#[inline(always)]
pub unsafe fn IsModuleRequest_InstanceType(instance_type: InstanceType) -> bool { instance_type == MODULE_REQUEST_TYPE }

#[inline(always)]
pub unsafe fn IsNameDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == NAME_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsNameToIndexHashTable_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == NAME_TO_INDEX_HASH_TABLE_TYPE
}

#[inline(always)]
pub unsafe fn IsNativeContext_InstanceType(instance_type: InstanceType) -> bool { instance_type == NATIVE_CONTEXT_TYPE }

#[inline(always)]
pub unsafe fn IsNumberDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == NUMBER_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsObjectBoilerplateDescription_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == OBJECT_BOILERPLATE_DESCRIPTION_TYPE
}

#[inline(always)]
pub unsafe fn IsObjectTemplateInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == OBJECT_TEMPLATE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsOddball_InstanceType(instance_type: InstanceType) -> bool { instance_type == ODDBALL_TYPE }

#[inline(always)]
pub unsafe fn IsOnHeapBasicBlockProfilerData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsOrderedHashMap_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == ORDERED_HASH_MAP_TYPE
}

#[inline(always)]
pub unsafe fn IsOrderedHashSet_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == ORDERED_HASH_SET_TYPE
}

#[inline(always)]
pub unsafe fn IsOrderedNameDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == ORDERED_NAME_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsPreparseData_InstanceType(instance_type: InstanceType) -> bool { instance_type == PREPARSE_DATA_TYPE }

#[inline(always)]
pub unsafe fn IsPromiseCapability_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == PROMISE_CAPABILITY_TYPE
}

#[inline(always)]
pub unsafe fn IsPromiseFulfillReactionJobTask_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == PROMISE_FULFILL_REACTION_JOB_TASK_TYPE
}

#[inline(always)]
pub unsafe fn IsPromiseReaction_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == PROMISE_REACTION_TYPE
}

#[inline(always)]
pub unsafe fn IsPromiseRejectReactionJobTask_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == PROMISE_REJECT_REACTION_JOB_TASK_TYPE
}

#[inline(always)]
pub unsafe fn IsPromiseResolveThenableJobTask_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE
}

#[inline(always)]
pub unsafe fn IsPropertyArray_InstanceType(instance_type: InstanceType) -> bool { instance_type == PROPERTY_ARRAY_TYPE }

#[inline(always)]
pub unsafe fn IsPropertyCell_InstanceType(instance_type: InstanceType) -> bool { instance_type == PROPERTY_CELL_TYPE }

#[inline(always)]
pub unsafe fn IsPropertyDescriptorObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == PROPERTY_DESCRIPTOR_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsProtectedFixedArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == PROTECTED_FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsProtectedWeakFixedArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == PROTECTED_WEAK_FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsPrototypeInfo_InstanceType(instance_type: InstanceType) -> bool { instance_type == PROTOTYPE_INFO_TYPE }

#[inline(always)]
pub unsafe fn IsPrototypeSharedClosureInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == PROTOTYPE_SHARED_CLOSURE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsRegExpBoilerplateDescription_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == REG_EXP_BOILERPLATE_DESCRIPTION_TYPE
}

#[inline(always)]
pub unsafe fn IsRegExpDataWrapper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == REG_EXP_DATA_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn IsRegExpMatchInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == REG_EXP_MATCH_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsRegisteredSymbolTable_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == REGISTERED_SYMBOL_TABLE_TYPE
}

#[inline(always)]
pub unsafe fn IsScopeInfo_InstanceType(instance_type: InstanceType) -> bool { instance_type == SCOPE_INFO_TYPE }

#[inline(always)]
pub unsafe fn IsScript_InstanceType(instance_type: InstanceType) -> bool { instance_type == SCRIPT_TYPE }

#[inline(always)]
pub unsafe fn IsScriptContext_InstanceType(instance_type: InstanceType) -> bool { instance_type == SCRIPT_CONTEXT_TYPE }

#[inline(always)]
pub unsafe fn IsScriptContextTable_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == SCRIPT_CONTEXT_TABLE_TYPE
}

#[inline(always)]
pub unsafe fn IsScriptOrModule_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == SCRIPT_OR_MODULE_TYPE
}

#[inline(always)]
pub unsafe fn IsSharedFunctionInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == SHARED_FUNCTION_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsSharedFunctionInfoWrapper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == SHARED_FUNCTION_INFO_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn IsSimpleNameDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == SIMPLE_NAME_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsSimpleNumberDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == SIMPLE_NUMBER_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsSloppyArgumentsElements_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == SLOPPY_ARGUMENTS_ELEMENTS_TYPE
}

#[inline(always)]
pub unsafe fn IsSmallOrderedHashMap_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == SMALL_ORDERED_HASH_MAP_TYPE
}

#[inline(always)]
pub unsafe fn IsSmallOrderedHashSet_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == SMALL_ORDERED_HASH_SET_TYPE
}

#[inline(always)]
pub unsafe fn IsSmallOrderedNameDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == SMALL_ORDERED_NAME_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsSortState_InstanceType(instance_type: InstanceType) -> bool { instance_type == SORT_STATE_TYPE }

#[inline(always)]
pub unsafe fn IsSourceTextModule_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == SOURCE_TEXT_MODULE_TYPE
}

#[inline(always)]
pub unsafe fn IsSourceTextModuleInfoEntry_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE
}

#[inline(always)]
pub unsafe fn IsStackFrameInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == STACK_FRAME_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsStackTraceInfo_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == STACK_TRACE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn IsStoreHandler_InstanceType(instance_type: InstanceType) -> bool { instance_type == STORE_HANDLER_TYPE }

#[inline(always)]
pub unsafe fn IsSwissNameDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == SWISS_NAME_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsSymbol_InstanceType(instance_type: InstanceType) -> bool { instance_type == SYMBOL_TYPE }

#[inline(always)]
pub unsafe fn IsSyntheticModule_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == SYNTHETIC_MODULE_TYPE
}

#[inline(always)]
pub unsafe fn IsTemplateObjectDescription_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TEMPLATE_OBJECT_DESCRIPTION_TYPE
}

#[inline(always)]
pub unsafe fn IsTransitionArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TRANSITION_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsTrustedByteArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TRUSTED_BYTE_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsTrustedFixedArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TRUSTED_FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsTrustedForeign_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TRUSTED_FOREIGN_TYPE
}

#[inline(always)]
pub unsafe fn IsTrustedWeakFixedArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TRUSTED_WEAK_FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsTuple2_InstanceType(instance_type: InstanceType) -> bool { instance_type == TUPLE2_TYPE }

#[inline(always)]
pub unsafe fn IsTurbofanBitsetType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TURBOFAN_BITSET_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurbofanHeapConstantType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TURBOFAN_HEAP_CONSTANT_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurbofanOtherNumberConstantType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurbofanRangeType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TURBOFAN_RANGE_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurbofanUnionType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TURBOFAN_UNION_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurboshaftFloat64RangeType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurboshaftFloat64SetType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TURBOSHAFT_FLOAT64_SET_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord32RangeType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TURBOSHAFT_WORD32_RANGE_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord32SetType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TURBOSHAFT_WORD32_SET_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord64RangeType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TURBOSHAFT_WORD64_RANGE_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord64SetType_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == TURBOSHAFT_WORD64_SET_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn IsUint16TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsUint32TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsUint8ClampedTypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsUint8TypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithPreparseDataAndJob_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithoutPreparseDataWithJob_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE
}

#[inline(always)]
pub unsafe fn IsUninitializedHeapNumber_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == UNINITIALIZED_HEAP_NUMBER_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmArray_InstanceType(instance_type: InstanceType) -> bool { instance_type == WASM_ARRAY_TYPE }

#[inline(always)]
pub unsafe fn IsWasmCapiFunctionData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_CAPI_FUNCTION_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmContinuationObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_CONTINUATION_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmCustomMap_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_CUSTOM_MAP_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmCustomMapWrapper_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_CUSTOM_MAP_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmDispatchTable_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_DISPATCH_TABLE_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmDispatchTableForImports_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmExceptionPackage_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_EXCEPTION_PACKAGE_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmExceptionTag_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_EXCEPTION_TAG_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmExportedFunctionData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_EXPORTED_FUNCTION_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmFastApiCallData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_FAST_API_CALL_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmFuncRef_InstanceType(instance_type: InstanceType) -> bool { instance_type == WASM_FUNC_REF_TYPE }

#[inline(always)]
pub unsafe fn IsWasmGlobalObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_GLOBAL_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmImportData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_IMPORT_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmInstanceObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_INSTANCE_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmInternalFunction_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_INTERNAL_FUNCTION_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmMemoryObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_MEMORY_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmModuleObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_MODULE_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmResumeData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_RESUME_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmStackObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_STACK_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmStringViewIter_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_STRING_VIEW_ITER_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmStruct_InstanceType(instance_type: InstanceType) -> bool { instance_type == WASM_STRUCT_TYPE }

#[inline(always)]
pub unsafe fn IsWasmSuspenderObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_SUSPENDER_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmSuspendingObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_SUSPENDING_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmTableObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_TABLE_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmTagObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_TAG_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmTrustedInstanceData_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_TRUSTED_INSTANCE_DATA_TYPE
}

#[inline(always)]
pub unsafe fn IsWasmTypeInfo_InstanceType(instance_type: InstanceType) -> bool { instance_type == WASM_TYPE_INFO_TYPE }

#[inline(always)]
pub unsafe fn IsWasmValueObject_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WASM_VALUE_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsWeakArrayList_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WEAK_ARRAY_LIST_TYPE
}

#[inline(always)]
pub unsafe fn IsWeakCell_InstanceType(instance_type: InstanceType) -> bool { instance_type == WEAK_CELL_TYPE }

#[inline(always)]
pub unsafe fn IsWeakHomomorphicFixedArray_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn IsWithContext_InstanceType(instance_type: InstanceType) -> bool { instance_type == WITH_CONTEXT_TYPE }

#[inline(always)]
pub unsafe fn IsAccessCheckInfo(map_object: Tagged_Map) -> bool {
    IsAccessCheckInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsAccessorInfo(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kAccessorInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsAccessorPair(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kAccessorPairMap, map_object)
}

#[inline(always)]
pub unsafe fn IsAliasedArgumentsEntry(map_object: Tagged_Map) -> bool {
    IsAliasedArgumentsEntry_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsAllocationSite(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kAllocationSiteMap, map_object)
}

#[inline(always)]
pub unsafe fn IsArrayBoilerplateDescription(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kArrayBoilerplateDescriptionMap, map_object)
}

#[inline(always)]
pub unsafe fn IsArrayList(map_object: Tagged_Map) -> bool {
    IsArrayList_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsAsyncGeneratorRequest(map_object: Tagged_Map) -> bool {
    IsAsyncGeneratorRequest_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsAsyncResumeTask(map_object: Tagged_Map) -> bool {
    IsAsyncResumeTask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsAtomRegExpData(map_object: Tagged_Map) -> bool {
    IsAtomRegExpData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsAwaitContext(map_object: Tagged_Map) -> bool {
    IsAwaitContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsBigInt(map_object: Tagged_Map) -> bool {
    IsBigInt_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsBigIntBase(map_object: Tagged_Map) -> bool {
    IsBigIntBase_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsBigint64TypedArrayConstructor(map_object: Tagged_Map) -> bool {
    IsBigint64TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsBiguint64TypedArrayConstructor(map_object: Tagged_Map) -> bool {
    IsBiguint64TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsBlockContext(map_object: Tagged_Map) -> bool {
    IsBlockContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsBreakPoint(map_object: Tagged_Map) -> bool { CheckInstanceMap(root_index::kBreakPointMap, map_object) }

#[inline(always)]
pub unsafe fn IsBreakPointInfo(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kBreakPointInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsByteArray(map_object: Tagged_Map) -> bool { CheckInstanceMap(root_index::kByteArrayMap, map_object) }

#[inline(always)]
pub unsafe fn IsBytecodeArray(map_object: Tagged_Map) -> bool { CheckInstanceMap(120, map_object) }

#[inline(always)]
pub unsafe fn IsBytecodeWrapper(map_object: Tagged_Map) -> bool {
    IsBytecodeWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsCallSiteInfo(map_object: Tagged_Map) -> bool {
    IsCallSiteInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsCallableTask(map_object: Tagged_Map) -> bool {
    IsCallableTask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsCallbackTask(map_object: Tagged_Map) -> bool {
    IsCallbackTask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsCatchContext(map_object: Tagged_Map) -> bool {
    IsCatchContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsCell(map_object: Tagged_Map) -> bool { CheckInstanceMap(root_index::kCellMap, map_object) }

#[inline(always)]
pub unsafe fn IsClassBoilerplate(map_object: Tagged_Map) -> bool {
    IsClassBoilerplate_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsClassPositions(map_object: Tagged_Map) -> bool {
    IsClassPositions_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsClosureFeedbackCellArray(map_object: Tagged_Map) -> bool {
    IsClosureFeedbackCellArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsCode(map_object: Tagged_Map) -> bool { CheckInstanceMap(root_index::kCodeMap, map_object) }

#[inline(always)]
pub unsafe fn IsCodeWrapper(map_object: Tagged_Map) -> bool {
    IsCodeWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsContextCell(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kContextCellMap, map_object)
}

#[inline(always)]
pub unsafe fn IsCoverageInfo(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kCoverageInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsCppGCManagedBase(map_object: Tagged_Map) -> bool {
    IsCppGCManagedBase_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsCppHeapExternalObject(map_object: Tagged_Map) -> bool {
    IsCppHeapExternalObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsDebugEvaluateContext(map_object: Tagged_Map) -> bool {
    IsDebugEvaluateContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsDebugInfo(map_object: Tagged_Map) -> bool { CheckInstanceMap(root_index::kDebugInfoMap, map_object) }

#[inline(always)]
pub unsafe fn IsDebugScriptScopeInfo(map_object: Tagged_Map) -> bool {
    IsDebugScriptScopeInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsDescriptorArray(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kDescriptorArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn IsDictionaryTemplateInfo(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kDictionaryTemplateInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsDoubleStringCache(map_object: Tagged_Map) -> bool {
    IsDoubleStringCache_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsEmbedderDataArray(map_object: Tagged_Map) -> bool {
    IsEmbedderDataArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsEnumCache(map_object: Tagged_Map) -> bool {
    IsEnumCache_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsEphemeronHashTable(map_object: Tagged_Map) -> bool {
    IsEphemeronHashTable_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsErrorStackData(map_object: Tagged_Map) -> bool {
    IsErrorStackData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsEvalContext(map_object: Tagged_Map) -> bool {
    IsEvalContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFeedbackCell(map_object: Tagged_Map) -> bool {
    IsFeedbackCell_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFeedbackMetadata(map_object: Tagged_Map) -> bool {
    IsFeedbackMetadata_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFeedbackVector(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kFeedbackVectorMap, map_object)
}

#[inline(always)]
pub unsafe fn IsFiller(map_object: Tagged_Map) -> bool {
    IsFiller_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFixedArrayExact(map_object: Tagged_Map) -> bool {
    IsFixedArrayExact_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFixedDoubleArray(map_object: Tagged_Map) -> bool { CheckInstanceMap(12, map_object) }

#[inline(always)]
pub unsafe fn IsFloat16TypedArrayConstructor(map_object: Tagged_Map) -> bool {
    IsFloat16TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFloat32TypedArrayConstructor(map_object: Tagged_Map) -> bool {
    IsFloat32TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFloat64TypedArrayConstructor(map_object: Tagged_Map) -> bool {
    IsFloat64TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsForInEnumeratorHolder(map_object: Tagged_Map) -> bool {
    IsForInEnumeratorHolder_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsForeign(map_object: Tagged_Map) -> bool {
    IsForeign_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFreeSpace(map_object: Tagged_Map) -> bool { CheckInstanceMap(root_index::kFreeSpaceMap, map_object) }

#[inline(always)]
pub unsafe fn IsFunctionContext(map_object: Tagged_Map) -> bool {
    IsFunctionContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFunctionTemplateInfo(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kFunctionTemplateInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsFunctionTemplateRareData(map_object: Tagged_Map) -> bool {
    IsFunctionTemplateRareData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsGlobalDictionary(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kGlobalDictionaryMap, map_object)
}

#[inline(always)]
pub unsafe fn IsHashSeedWrapper(map_object: Tagged_Map) -> bool {
    IsHashSeedWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsHeapNumber(map_object: Tagged_Map) -> bool { CheckInstanceMap(root_index::kHeapNumberMap, map_object) }

#[inline(always)]
pub unsafe fn IsHole(map_object: Tagged_Map) -> bool { IsHole_InstanceType(Map::instance_type(map_object.op_arrow())) }

#[inline(always)]
pub unsafe fn IsInstructionStream(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kInstructionStreamMap, map_object)
}

#[inline(always)]
pub unsafe fn IsInt16TypedArrayConstructor(map_object: Tagged_Map) -> bool {
    IsInt16TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsInt32TypedArrayConstructor(map_object: Tagged_Map) -> bool {
    IsInt32TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsInt8TypedArrayConstructor(map_object: Tagged_Map) -> bool {
    IsInt8TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsInterceptorInfo(map_object: Tagged_Map) -> bool {
    IsInterceptorInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsInterpreterData(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kInterpreterDataMap, map_object)
}

#[inline(always)]
pub unsafe fn IsIrRegExpData(map_object: Tagged_Map) -> bool {
    IsIrRegExpData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSArgumentsObject(map_object: Tagged_Map) -> bool {
    IsJSArgumentsObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSArray(map_object: Tagged_Map) -> bool {
    IsJSArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSArrayBuffer(map_object: Tagged_Map) -> bool {
    IsJSArrayBuffer_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSArrayConstructor(map_object: Tagged_Map) -> bool {
    IsJSArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSArrayIterator(map_object: Tagged_Map) -> bool {
    IsJSArrayIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSArrayIteratorPrototype(map_object: Tagged_Map) -> bool {
    IsJSArrayIteratorPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSAsyncDisposableStack(map_object: Tagged_Map) -> bool {
    IsJSAsyncDisposableStack_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSAsyncFromSyncIterator(map_object: Tagged_Map) -> bool {
    IsJSAsyncFromSyncIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSAsyncFunctionObject(map_object: Tagged_Map) -> bool {
    IsJSAsyncFunctionObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSAsyncGeneratorObject(map_object: Tagged_Map) -> bool {
    IsJSAsyncGeneratorObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSBoundFunction(map_object: Tagged_Map) -> bool {
    IsJSBoundFunction_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSClassConstructor(map_object: Tagged_Map) -> bool {
    IsJSClassConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSCollator(map_object: Tagged_Map) -> bool {
    IsJSCollator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSContextExtensionObject(map_object: Tagged_Map) -> bool {
    IsJSContextExtensionObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDataView(map_object: Tagged_Map) -> bool {
    IsJSDataView_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDate(map_object: Tagged_Map) -> bool {
    IsJSDate_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDateTimeFormat(map_object: Tagged_Map) -> bool {
    IsJSDateTimeFormat_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDeferredModuleNamespace(map_object: Tagged_Map) -> bool {
    IsJSDeferredModuleNamespace_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDetachedTypedArray(map_object: Tagged_Map) -> bool {
    IsJSDetachedTypedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDisplayNames(map_object: Tagged_Map) -> bool {
    IsJSDisplayNames_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDurationFormat(map_object: Tagged_Map) -> bool {
    IsJSDurationFormat_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSError(map_object: Tagged_Map) -> bool {
    IsJSError_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSExternalObject(map_object: Tagged_Map) -> bool {
    IsJSExternalObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSFinalizationRegistry(map_object: Tagged_Map) -> bool {
    IsJSFinalizationRegistry_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSFunctionWithoutPrototype(map_object: Tagged_Map) -> bool {
    IsJSFunctionWithoutPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSGlobalObject(map_object: Tagged_Map) -> bool {
    IsJSGlobalObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSGlobalProxy(map_object: Tagged_Map) -> bool {
    IsJSGlobalProxy_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorConcatHelper(map_object: Tagged_Map) -> bool {
    IsJSIteratorConcatHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorDropHelper(map_object: Tagged_Map) -> bool {
    IsJSIteratorDropHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorFilterHelper(map_object: Tagged_Map) -> bool {
    IsJSIteratorFilterHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorFlatMapHelper(map_object: Tagged_Map) -> bool {
    IsJSIteratorFlatMapHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorMapHelper(map_object: Tagged_Map) -> bool {
    IsJSIteratorMapHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorPrototype(map_object: Tagged_Map) -> bool {
    IsJSIteratorPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorTakeHelper(map_object: Tagged_Map) -> bool {
    IsJSIteratorTakeHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorZipKeyedHelper(map_object: Tagged_Map) -> bool {
    IsJSIteratorZipKeyedHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSLastDummyApiObject(map_object: Tagged_Map) -> bool {
    IsJSLastDummyApiObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSListFormat(map_object: Tagged_Map) -> bool {
    IsJSListFormat_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSLocale(map_object: Tagged_Map) -> bool {
    IsJSLocale_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSMap(map_object: Tagged_Map) -> bool {
    IsJSMap_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSMapIteratorPrototype(map_object: Tagged_Map) -> bool {
    IsJSMapIteratorPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSMapKeyIterator(map_object: Tagged_Map) -> bool {
    IsJSMapKeyIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSMapKeyValueIterator(map_object: Tagged_Map) -> bool {
    IsJSMapKeyValueIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSMapValueIterator(map_object: Tagged_Map) -> bool {
    IsJSMapValueIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSMessageObject(map_object: Tagged_Map) -> bool {
    IsJSMessageObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSNumberFormat(map_object: Tagged_Map) -> bool {
    IsJSNumberFormat_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSObjectExact(map_object: Tagged_Map) -> bool {
    IsJSObjectExact_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSObjectPrototype(map_object: Tagged_Map) -> bool {
    IsJSObjectPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSPluralRules(map_object: Tagged_Map) -> bool {
    IsJSPluralRules_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSPrimitiveWrapper(map_object: Tagged_Map) -> bool {
    IsJSPrimitiveWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSPromise(map_object: Tagged_Map) -> bool {
    IsJSPromise_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSPromiseConstructor(map_object: Tagged_Map) -> bool {
    IsJSPromiseConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSPromisePrototype(map_object: Tagged_Map) -> bool {
    IsJSPromisePrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSProxy(map_object: Tagged_Map) -> bool {
    IsJSProxy_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSRabGsabDataView(map_object: Tagged_Map) -> bool {
    IsJSRabGsabDataView_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSRawJson(map_object: Tagged_Map) -> bool {
    IsJSRawJson_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSRegExp(map_object: Tagged_Map) -> bool {
    IsJSRegExp_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSRegExpConstructor(map_object: Tagged_Map) -> bool {
    IsJSRegExpConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSRegExpPrototype(map_object: Tagged_Map) -> bool {
    IsJSRegExpPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSRegExpStringIterator(map_object: Tagged_Map) -> bool {
    IsJSRegExpStringIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSRelativeTimeFormat(map_object: Tagged_Map) -> bool {
    IsJSRelativeTimeFormat_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSegmentIterator(map_object: Tagged_Map) -> bool {
    IsJSSegmentIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSegmenter(map_object: Tagged_Map) -> bool {
    IsJSSegmenter_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSegments(map_object: Tagged_Map) -> bool {
    IsJSSegments_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSet(map_object: Tagged_Map) -> bool {
    IsJSSet_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSetIteratorPrototype(map_object: Tagged_Map) -> bool {
    IsJSSetIteratorPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSetKeyValueIterator(map_object: Tagged_Map) -> bool {
    IsJSSetKeyValueIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSetPrototype(map_object: Tagged_Map) -> bool {
    IsJSSetPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSetValueIterator(map_object: Tagged_Map) -> bool {
    IsJSSetValueIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSShadowRealm(map_object: Tagged_Map) -> bool {
    IsJSShadowRealm_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSpecialApiObject(map_object: Tagged_Map) -> bool {
    IsJSSpecialApiObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSStringIterator(map_object: Tagged_Map) -> bool {
    IsJSStringIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSStringIteratorPrototype(map_object: Tagged_Map) -> bool {
    IsJSStringIteratorPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSyncDisposableStack(map_object: Tagged_Map) -> bool {
    IsJSSyncDisposableStack_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalDuration(map_object: Tagged_Map) -> bool {
    IsJSTemporalDuration_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalInstant(map_object: Tagged_Map) -> bool {
    IsJSTemporalInstant_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainDate(map_object: Tagged_Map) -> bool {
    IsJSTemporalPlainDate_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainDateTime(map_object: Tagged_Map) -> bool {
    IsJSTemporalPlainDateTime_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainMonthDay(map_object: Tagged_Map) -> bool {
    IsJSTemporalPlainMonthDay_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainTime(map_object: Tagged_Map) -> bool {
    IsJSTemporalPlainTime_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainYearMonth(map_object: Tagged_Map) -> bool {
    IsJSTemporalPlainYearMonth_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTemporalZonedDateTime(map_object: Tagged_Map) -> bool {
    IsJSTemporalZonedDateTime_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTypedArrayPrototype(map_object: Tagged_Map) -> bool {
    IsJSTypedArrayPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSV8BreakIterator(map_object: Tagged_Map) -> bool {
    IsJSV8BreakIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSValidIteratorWrapper(map_object: Tagged_Map) -> bool {
    IsJSValidIteratorWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSWeakMap(map_object: Tagged_Map) -> bool {
    IsJSWeakMap_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSWeakRef(map_object: Tagged_Map) -> bool {
    IsJSWeakRef_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSWeakSet(map_object: Tagged_Map) -> bool {
    IsJSWeakSet_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSWrappedFunction(map_object: Tagged_Map) -> bool {
    IsJSWrappedFunction_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsLoadHandler(map_object: Tagged_Map) -> bool {
    IsLoadHandler_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsMegaDomHandler(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kMegaDomHandlerMap, map_object)
}

#[inline(always)]
pub unsafe fn IsModuleContext(map_object: Tagged_Map) -> bool {
    IsModuleContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsModuleRequest(map_object: Tagged_Map) -> bool {
    IsModuleRequest_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsNameDictionary(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kNameDictionaryMap, map_object)
}

#[inline(always)]
pub unsafe fn IsNameToIndexHashTable(map_object: Tagged_Map) -> bool {
    IsNameToIndexHashTable_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsNativeContext(map_object: Tagged_Map) -> bool {
    IsNativeContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsNumberDictionary(map_object: Tagged_Map) -> bool {
    IsNumberDictionary_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsObjectBoilerplateDescription(map_object: Tagged_Map) -> bool {
    IsObjectBoilerplateDescription_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsObjectTemplateInfo(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kObjectTemplateInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsOddball(map_object: Tagged_Map) -> bool {
    CheckInstanceMapRange(pair_u32_u32 { first: 1181, second: 1261 }, map_object)
}

#[inline(always)]
pub unsafe fn IsOnHeapBasicBlockProfilerData(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kOnHeapBasicBlockProfilerDataMap, map_object)
}

#[inline(always)]
pub unsafe fn IsOrderedHashMap(map_object: Tagged_Map) -> bool {
    IsOrderedHashMap_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsOrderedHashSet(map_object: Tagged_Map) -> bool {
    IsOrderedHashSet_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsOrderedNameDictionary(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kOrderedNameDictionaryMap, map_object)
}

#[inline(always)]
pub unsafe fn IsPreparseData(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kPreparseDataMap, map_object)
}

#[inline(always)]
pub unsafe fn IsPromiseCapability(map_object: Tagged_Map) -> bool {
    IsPromiseCapability_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPromiseFulfillReactionJobTask(map_object: Tagged_Map) -> bool {
    IsPromiseFulfillReactionJobTask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPromiseReaction(map_object: Tagged_Map) -> bool {
    IsPromiseReaction_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPromiseRejectReactionJobTask(map_object: Tagged_Map) -> bool {
    IsPromiseRejectReactionJobTask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPromiseResolveThenableJobTask(map_object: Tagged_Map) -> bool {
    IsPromiseResolveThenableJobTask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPropertyArray(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kPropertyArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn IsPropertyCell(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kGlobalPropertyCellMap, map_object)
}

#[inline(always)]
pub unsafe fn IsPropertyDescriptorObject(map_object: Tagged_Map) -> bool {
    IsPropertyDescriptorObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsProtectedFixedArray(map_object: Tagged_Map) -> bool {
    IsProtectedFixedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsProtectedWeakFixedArray(map_object: Tagged_Map) -> bool {
    IsProtectedWeakFixedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPrototypeInfo(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kPrototypeInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsPrototypeSharedClosureInfo(map_object: Tagged_Map) -> bool {
    IsPrototypeSharedClosureInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsRegExpBoilerplateDescription(map_object: Tagged_Map) -> bool {
    IsRegExpBoilerplateDescription_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsRegExpDataWrapper(map_object: Tagged_Map) -> bool {
    IsRegExpDataWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsRegExpMatchInfo(map_object: Tagged_Map) -> bool {
    IsRegExpMatchInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsRegisteredSymbolTable(map_object: Tagged_Map) -> bool {
    IsRegisteredSymbolTable_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsScopeInfo(map_object: Tagged_Map) -> bool { CheckInstanceMap(root_index::kScopeInfoMap, map_object) }

#[inline(always)]
pub unsafe fn IsScript(map_object: Tagged_Map) -> bool {
    IsScript_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsScriptContext(map_object: Tagged_Map) -> bool {
    IsScriptContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsScriptContextTable(map_object: Tagged_Map) -> bool {
    IsScriptContextTable_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsScriptOrModule(map_object: Tagged_Map) -> bool {
    IsScriptOrModule_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsSharedFunctionInfo(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kSharedFunctionInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn IsSharedFunctionInfoWrapper(map_object: Tagged_Map) -> bool {
    IsSharedFunctionInfoWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsSimpleNameDictionary(map_object: Tagged_Map) -> bool {
    IsSimpleNameDictionary_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsSimpleNumberDictionary(map_object: Tagged_Map) -> bool {
    IsSimpleNumberDictionary_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsSloppyArgumentsElements(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kSloppyArgumentsElementsMap, map_object)
}

#[inline(always)]
pub unsafe fn IsSmallOrderedHashMap(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kSmallOrderedHashMapMap, map_object)
}

#[inline(always)]
pub unsafe fn IsSmallOrderedHashSet(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kSmallOrderedHashSetMap, map_object)
}

#[inline(always)]
pub unsafe fn IsSmallOrderedNameDictionary(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kSmallOrderedNameDictionaryMap, map_object)
}

#[inline(always)]
pub unsafe fn IsSortState(map_object: Tagged_Map) -> bool { CheckInstanceMap(root_index::kSortStateMap, map_object) }

#[inline(always)]
pub unsafe fn IsSourceTextModule(map_object: Tagged_Map) -> bool {
    IsSourceTextModule_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsSourceTextModuleInfoEntry(map_object: Tagged_Map) -> bool {
    IsSourceTextModuleInfoEntry_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsStackFrameInfo(map_object: Tagged_Map) -> bool {
    IsStackFrameInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsStackTraceInfo(map_object: Tagged_Map) -> bool {
    IsStackTraceInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsStoreHandler(map_object: Tagged_Map) -> bool {
    IsStoreHandler_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsSwissNameDictionary(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kSwissNameDictionaryMap, map_object)
}

#[inline(always)]
pub unsafe fn IsSymbol(map_object: Tagged_Map) -> bool { CheckInstanceMap(root_index::kSymbolMap, map_object) }

#[inline(always)]
pub unsafe fn IsSyntheticModule(map_object: Tagged_Map) -> bool {
    IsSyntheticModule_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTemplateObjectDescription(map_object: Tagged_Map) -> bool {
    IsTemplateObjectDescription_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTransitionArray(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kTransitionArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTrustedByteArray(map_object: Tagged_Map) -> bool {
    IsTrustedByteArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTrustedFixedArray(map_object: Tagged_Map) -> bool {
    IsTrustedFixedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTrustedForeign(map_object: Tagged_Map) -> bool {
    IsTrustedForeign_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTrustedWeakFixedArray(map_object: Tagged_Map) -> bool {
    IsTrustedWeakFixedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTuple2(map_object: Tagged_Map) -> bool { CheckInstanceMap(root_index::kTuple2Map, map_object) }

#[inline(always)]
pub unsafe fn IsTurbofanBitsetType(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kTurbofanBitsetTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurbofanHeapConstantType(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kTurbofanHeapConstantTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurbofanOtherNumberConstantType(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kTurbofanOtherNumberConstantTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurbofanRangeType(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kTurbofanRangeTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurbofanUnionType(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kTurbofanUnionTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurboshaftFloat64RangeType(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kTurboshaftFloat64RangeTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurboshaftFloat64SetType(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kTurboshaftFloat64SetTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord32RangeType(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kTurboshaftWord32RangeTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord32SetType(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kTurboshaftWord32SetTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord64RangeType(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kTurboshaftWord64RangeTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord64SetType(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kTurboshaftWord64SetTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn IsUint16TypedArrayConstructor(map_object: Tagged_Map) -> bool {
    IsUint16TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUint32TypedArrayConstructor(map_object: Tagged_Map) -> bool {
    IsUint32TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUint8ClampedTypedArrayConstructor(map_object: Tagged_Map) -> bool {
    IsUint8ClampedTypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUint8TypedArrayConstructor(map_object: Tagged_Map) -> bool {
    IsUint8TypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithPreparseDataAndJob(map_object: Tagged_Map) -> bool {
    IsUncompiledDataWithPreparseDataAndJob_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithoutPreparseDataWithJob(map_object: Tagged_Map) -> bool {
    IsUncompiledDataWithoutPreparseDataWithJob_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUninitializedHeapNumber(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kUninitializedHeapNumberMap, map_object)
}

#[inline(always)]
pub unsafe fn IsWasmArray(map_object: Tagged_Map) -> bool {
    IsWasmArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmCapiFunctionData(map_object: Tagged_Map) -> bool {
    IsWasmCapiFunctionData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmContinuationObject(map_object: Tagged_Map) -> bool {
    IsWasmContinuationObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmCustomMap(map_object: Tagged_Map) -> bool {
    IsWasmCustomMap_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmCustomMapWrapper(map_object: Tagged_Map) -> bool {
    IsWasmCustomMapWrapper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmDispatchTable(map_object: Tagged_Map) -> bool {
    IsWasmDispatchTable_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmDispatchTableForImports(map_object: Tagged_Map) -> bool {
    IsWasmDispatchTableForImports_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmExceptionPackage(map_object: Tagged_Map) -> bool {
    IsWasmExceptionPackage_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmExceptionTag(map_object: Tagged_Map) -> bool {
    IsWasmExceptionTag_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmExportedFunctionData(map_object: Tagged_Map) -> bool {
    IsWasmExportedFunctionData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmFastApiCallData(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kWasmFastApiCallDataMap, map_object)
}

#[inline(always)]
pub unsafe fn IsWasmFuncRef(map_object: Tagged_Map) -> bool {
    IsWasmFuncRef_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmGlobalObject(map_object: Tagged_Map) -> bool {
    IsWasmGlobalObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmImportData(map_object: Tagged_Map) -> bool {
    IsWasmImportData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmInstanceObject(map_object: Tagged_Map) -> bool {
    IsWasmInstanceObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmInternalFunction(map_object: Tagged_Map) -> bool {
    IsWasmInternalFunction_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmMemoryObject(map_object: Tagged_Map) -> bool {
    IsWasmMemoryObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmModuleObject(map_object: Tagged_Map) -> bool {
    IsWasmModuleObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmResumeData(map_object: Tagged_Map) -> bool {
    IsWasmResumeData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmStackObject(map_object: Tagged_Map) -> bool {
    IsWasmStackObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmStringViewIter(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kWasmStringViewIterMap, map_object)
}

#[inline(always)]
pub unsafe fn IsWasmStruct(map_object: Tagged_Map) -> bool {
    IsWasmStruct_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmSuspenderObject(map_object: Tagged_Map) -> bool {
    IsWasmSuspenderObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmSuspendingObject(map_object: Tagged_Map) -> bool {
    IsWasmSuspendingObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmTableObject(map_object: Tagged_Map) -> bool {
    IsWasmTableObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmTagObject(map_object: Tagged_Map) -> bool {
    IsWasmTagObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmTrustedInstanceData(map_object: Tagged_Map) -> bool {
    IsWasmTrustedInstanceData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmTypeInfo(map_object: Tagged_Map) -> bool {
    IsWasmTypeInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmValueObject(map_object: Tagged_Map) -> bool {
    IsWasmValueObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWeakArrayList(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kWeakArrayListMap, map_object)
}

#[inline(always)]
pub unsafe fn IsWeakCell(map_object: Tagged_Map) -> bool { CheckInstanceMap(root_index::kWeakCellMap, map_object) }

#[inline(always)]
pub unsafe fn IsWeakHomomorphicFixedArray(map_object: Tagged_Map) -> bool {
    CheckInstanceMap(root_index::kWeakHomomorphicFixedArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn IsWithContext(map_object: Tagged_Map) -> bool {
    IsWithContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

// Checks if value is in range [lower_limit, higher_limit] using a single
// branch. Assumes that the input instance type is valid.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_227_236 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_138_139 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_205_217 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_205_226 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_206_214 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_1058_2063 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_1058_2058 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2059_2062 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2059_2060 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2102_2104 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2102_2106 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2113_2114 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2107_2109 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2064_2081 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2064_2080 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2064_2083 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2065_2081 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2110_2112 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2084_2093 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2094_2099 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2094_2101 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2100_2101 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_298_299 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_298_1041 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_298_1040 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2115_2116 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_295_296 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2105_2106 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2061_2062 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2117_2118 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_202_203 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_254_255 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_178_180 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_248_250 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_132_133 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_132_137 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_132_173 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_251_253 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_251_252 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_192_196 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_174_177 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_174_175 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_174_201 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_174_191 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_243_247 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_237_238 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_237_242 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_239_240 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_241_242 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_2066_2077 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_176_177 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_181_183 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_218_219 {
    pub _empty: u8,
}

impl InstanceRangeChecker_227_236 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 227, 236) }
}

impl InstanceRangeChecker_138_139 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 138, 139) }
}

impl InstanceRangeChecker_205_217 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 205, 217) }
}

impl InstanceRangeChecker_205_226 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 205, 226) }
}

impl InstanceRangeChecker_206_214 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 206, 214) }
}

impl InstanceRangeChecker_1058_2063 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 1058, 2063) }
}

impl InstanceRangeChecker_1058_2058 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 1058, 2058) }
}

impl InstanceRangeChecker_2059_2062 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2059, 2062) }
}

impl InstanceRangeChecker_2059_2060 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2059, 2060) }
}

impl InstanceRangeChecker_2102_2104 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2102, 2104) }
}

impl InstanceRangeChecker_2102_2106 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2102, 2106) }
}

impl InstanceRangeChecker_2113_2114 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2113, 2114) }
}

impl InstanceRangeChecker_2107_2109 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2107, 2109) }
}

impl InstanceRangeChecker_2064_2081 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2064, 2081) }
}

impl InstanceRangeChecker_2064_2080 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2064, 2080) }
}

impl InstanceRangeChecker_2064_2083 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2064, 2083) }
}

impl InstanceRangeChecker_2065_2081 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2065, 2081) }
}

impl InstanceRangeChecker_2110_2112 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2110, 2112) }
}

impl InstanceRangeChecker_2084_2093 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2084, 2093) }
}

impl InstanceRangeChecker_2094_2099 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2094, 2099) }
}

impl InstanceRangeChecker_2094_2101 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2094, 2101) }
}

impl InstanceRangeChecker_2100_2101 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2100, 2101) }
}

impl InstanceRangeChecker_298_299 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 298, 299) }
}

impl InstanceRangeChecker_298_1041 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 298, 1041) }
}

impl InstanceRangeChecker_298_1040 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 298, 1040) }
}

impl InstanceRangeChecker_2115_2116 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2115, 2116) }
}

impl InstanceRangeChecker_295_296 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 295, 296) }
}

impl InstanceRangeChecker_2105_2106 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2105, 2106) }
}

impl InstanceRangeChecker_2061_2062 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2061, 2062) }
}

impl InstanceRangeChecker_2117_2118 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2117, 2118) }
}

impl InstanceRangeChecker_202_203 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 202, 203) }
}

impl InstanceRangeChecker_254_255 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 254, 255) }
}

impl InstanceRangeChecker_178_180 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 178, 180) }
}

impl InstanceRangeChecker_248_250 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 248, 250) }
}

impl InstanceRangeChecker_132_133 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 132, 133) }
}

impl InstanceRangeChecker_132_137 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 132, 137) }
}

impl InstanceRangeChecker_132_173 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 132, 173) }
}

impl InstanceRangeChecker_251_253 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 251, 253) }
}

impl InstanceRangeChecker_251_252 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 251, 252) }
}

impl InstanceRangeChecker_192_196 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 192, 196) }
}

impl InstanceRangeChecker_174_177 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 174, 177) }
}

impl InstanceRangeChecker_174_175 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 174, 175) }
}

impl InstanceRangeChecker_174_201 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 174, 201) }
}

impl InstanceRangeChecker_174_191 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 174, 191) }
}

impl InstanceRangeChecker_243_247 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 243, 247) }
}

impl InstanceRangeChecker_237_238 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 237, 238) }
}

impl InstanceRangeChecker_237_242 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 237, 242) }
}

impl InstanceRangeChecker_239_240 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 239, 240) }
}

impl InstanceRangeChecker_241_242 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 241, 242) }
}

impl InstanceRangeChecker_2066_2077 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 2066, 2077) }
}

impl InstanceRangeChecker_176_177 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 176, 177) }
}

impl InstanceRangeChecker_181_183 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 181, 183) }
}

impl InstanceRangeChecker_218_219 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { IsInRange_InstanceType_InstanceType(value, 218, 219) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_0_127 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_0_131 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_0_128 {
    pub _empty: u8,
}

impl InstanceRangeChecker_0_127 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { value <= 127 }
}

impl InstanceRangeChecker_0_131 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { value <= 131 }
}

impl InstanceRangeChecker_0_128 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { value <= 128 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_298_2166 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceRangeChecker_295_2166 {
    pub _empty: u8,
}

impl InstanceRangeChecker_298_2166 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { value >= 298 }
}

impl InstanceRangeChecker_295_2166 {
    #[inline]
    pub unsafe fn Check(value: InstanceType) -> bool { value >= 295 }
}

#[inline(always)]
pub unsafe fn IsCallableJSFunction_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2064_2080::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsContext_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_227_236::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsDataHandler_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_138_139::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsExposedTrustedObject_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_174_191::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsFixedArray_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_205_217::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsFixedArrayBase_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_205_226::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsHashTable_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_206_214::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSAPIObjectWithEmbedderSlots_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_1058_2063::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSApiObject_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_1058_2058::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSArrayBufferView_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2059_2062::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSCollection_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2113_2114::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSCollectionIterator_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2102_2106::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSCustomElementsObject_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_298_1041::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSDataViewOrRabGsabDataView_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2059_2060::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSDisposableStackBase_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2107_2109::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSFunction_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2064_2081::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSFunctionOrBoundFunctionOrWrappedFunction_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2064_2083::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSFunctionWithPrototype_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2065_2081::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSGeneratorObject_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2110_2112::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSInternalPrototypeBase_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2084_2093::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSIteratorHelper_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2094_2101::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSIteratorHelperSimple_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2094_2099::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSIteratorZipHelper_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2100_2101::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSMapIterator_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2102_2104::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSModuleNamespace_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_298_299::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSObject_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_298_2166::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSObjectWithEmbedderSlots_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2115_2116::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSReceiver_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_295_2166::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSSetIterator_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2105_2106::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSSpecialObject_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_298_1040::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSTypedArray_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2061_2062::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSWeakCollection_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2117_2118::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsMap_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_202_203::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsMicrotask_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_132_137::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsModule_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_254_255::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsName_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_0_128::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsPrimitiveHeapObject_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_0_131::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsPromiseReactionJobTask_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_132_133::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsRegExpData_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_178_180::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsSmallOrderedHashTable_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_248_250::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsString_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_0_127::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsStruct_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_132_173::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsTemplateInfo_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_251_253::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsTemplateInfoWithProperties_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_251_252::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsTrustedFixedArrayBase_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_192_196::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsTrustedObject_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_174_201::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsTurbofanType_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_243_247::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsTurboshaftFloat64Type_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_237_238::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsTurboshaftType_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_237_242::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord32Type_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_239_240::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord64Type_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_241_242::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsTypedArrayConstructor_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_2066_2077::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsUncompiledData_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_174_177::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithPreparseData_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_174_175::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithoutPreparseData_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_176_177::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsWasmFunctionData_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_181_183::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsWasmObject_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_295_296::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsWeakFixedArray_InstanceType(instance_type: InstanceType) -> bool {
    InstanceRangeChecker_218_219::Check(instance_type)
}

#[inline(always)]
pub unsafe fn IsCallableJSFunction(map_object: Tagged_Map) -> bool {
    IsCallableJSFunction_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsContext(map_object: Tagged_Map) -> bool {
    IsContext_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsDataHandler(map_object: Tagged_Map) -> bool {
    IsDataHandler_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsExposedTrustedObject(map_object: Tagged_Map) -> bool {
    IsExposedTrustedObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFixedArray(map_object: Tagged_Map) -> bool {
    IsFixedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFixedArrayBase(map_object: Tagged_Map) -> bool {
    IsFixedArrayBase_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsHashTable(map_object: Tagged_Map) -> bool {
    IsHashTable_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSAPIObjectWithEmbedderSlots(map_object: Tagged_Map) -> bool {
    IsJSAPIObjectWithEmbedderSlots_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSApiObject(map_object: Tagged_Map) -> bool {
    IsJSApiObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSArrayBufferView(map_object: Tagged_Map) -> bool {
    IsJSArrayBufferView_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSCollection(map_object: Tagged_Map) -> bool {
    IsJSCollection_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSCollectionIterator(map_object: Tagged_Map) -> bool {
    IsJSCollectionIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSCustomElementsObject(map_object: Tagged_Map) -> bool {
    IsJSCustomElementsObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDataViewOrRabGsabDataView(map_object: Tagged_Map) -> bool {
    IsJSDataViewOrRabGsabDataView_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSDisposableStackBase(map_object: Tagged_Map) -> bool {
    IsJSDisposableStackBase_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSFunction(map_object: Tagged_Map) -> bool {
    IsJSFunction_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSFunctionOrBoundFunctionOrWrappedFunction(map_object: Tagged_Map) -> bool {
    IsJSFunctionOrBoundFunctionOrWrappedFunction_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSFunctionWithPrototype(map_object: Tagged_Map) -> bool {
    IsJSFunctionWithPrototype_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSGeneratorObject(map_object: Tagged_Map) -> bool {
    IsJSGeneratorObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSInternalPrototypeBase(map_object: Tagged_Map) -> bool {
    IsJSInternalPrototypeBase_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorHelper(map_object: Tagged_Map) -> bool {
    IsJSIteratorHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorHelperSimple(map_object: Tagged_Map) -> bool {
    IsJSIteratorHelperSimple_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSIteratorZipHelper(map_object: Tagged_Map) -> bool {
    IsJSIteratorZipHelper_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSMapIterator(map_object: Tagged_Map) -> bool {
    IsJSMapIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSModuleNamespace(map_object: Tagged_Map) -> bool {
    IsJSModuleNamespace_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSObject(map_object: Tagged_Map) -> bool {
    IsJSObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSObjectWithEmbedderSlots(map_object: Tagged_Map) -> bool {
    IsJSObjectWithEmbedderSlots_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSReceiver(map_object: Tagged_Map) -> bool {
    IsJSReceiver_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSetIterator(map_object: Tagged_Map) -> bool {
    IsJSSetIterator_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSSpecialObject(map_object: Tagged_Map) -> bool {
    IsJSSpecialObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSTypedArray(map_object: Tagged_Map) -> bool {
    IsJSTypedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSWeakCollection(map_object: Tagged_Map) -> bool {
    IsJSWeakCollection_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsMap(map_object: Tagged_Map) -> bool { IsMap_InstanceType(Map::instance_type(map_object.op_arrow())) }

#[inline(always)]
pub unsafe fn IsMicrotask(map_object: Tagged_Map) -> bool {
    IsMicrotask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsModule(map_object: Tagged_Map) -> bool {
    IsModule_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsName(map_object: Tagged_Map) -> bool {
    CheckInstanceMapRange(pair_u32_u32 { first: 0, second: 1101 }, map_object)
}

#[inline(always)]
pub unsafe fn IsPrimitiveHeapObject(map_object: Tagged_Map) -> bool {
    IsPrimitiveHeapObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPromiseReactionJobTask(map_object: Tagged_Map) -> bool {
    IsPromiseReactionJobTask_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsRegExpData(map_object: Tagged_Map) -> bool {
    IsRegExpData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsSmallOrderedHashTable(map_object: Tagged_Map) -> bool {
    CheckInstanceMapRange(pair_u32_u32 { first: 2637, second: 2717 }, map_object)
}

#[inline(always)]
pub unsafe fn IsString(map_object: Tagged_Map) -> bool {
    CheckInstanceMapRange(pair_u32_u32 { first: 0, second: 1061 }, map_object)
}

#[inline(always)]
pub unsafe fn IsStruct(map_object: Tagged_Map) -> bool {
    IsStruct_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTemplateInfo(map_object: Tagged_Map) -> bool {
    IsTemplateInfo_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTemplateInfoWithProperties(map_object: Tagged_Map) -> bool {
    IsTemplateInfoWithProperties_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTrustedFixedArrayBase(map_object: Tagged_Map) -> bool {
    IsTrustedFixedArrayBase_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTrustedObject(map_object: Tagged_Map) -> bool {
    IsTrustedObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTurbofanType(map_object: Tagged_Map) -> bool {
    CheckInstanceMapRange(pair_u32_u32 { first: 6153, second: 6313 }, map_object)
}

#[inline(always)]
pub unsafe fn IsTurboshaftFloat64Type(map_object: Tagged_Map) -> bool {
    IsTurboshaftFloat64Type_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTurboshaftType(map_object: Tagged_Map) -> bool {
    IsTurboshaftType_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord32Type(map_object: Tagged_Map) -> bool {
    IsTurboshaftWord32Type_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTurboshaftWord64Type(map_object: Tagged_Map) -> bool {
    IsTurboshaftWord64Type_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsTypedArrayConstructor(map_object: Tagged_Map) -> bool {
    IsTypedArrayConstructor_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUncompiledData(map_object: Tagged_Map) -> bool {
    IsUncompiledData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithPreparseData(map_object: Tagged_Map) -> bool {
    IsUncompiledDataWithPreparseData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithoutPreparseData(map_object: Tagged_Map) -> bool {
    IsUncompiledDataWithoutPreparseData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmFunctionData(map_object: Tagged_Map) -> bool {
    IsWasmFunctionData_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWasmObject(map_object: Tagged_Map) -> bool {
    IsWasmObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsWeakFixedArray(map_object: Tagged_Map) -> bool {
    IsWeakFixedArray_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsHeapObject(instance_type: InstanceType) -> bool { true }

#[inline(always)]
pub unsafe fn IsInternalizedString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (kIsNotStringMask | kIsNotInternalizedMask)) == (kStringTag | kInternalizedTag)
}

#[inline(always)]
pub unsafe fn IsInternalizedString(map_object: Tagged_Map) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kInternalizedString, map_object)
}

#[inline(always)]
pub unsafe fn IsSeqString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (kIsNotStringMask | kStringRepresentationMask)) == kSeqStringTag
}

#[inline(always)]
pub unsafe fn IsSeqString(map_object: Tagged_Map) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kSeqString, map_object)
}

#[inline(always)]
pub unsafe fn IsSeqOneByteString(map_object: Tagged_Map) -> bool {
    IsSeqString(map_object) && IsOneByteString(map_object)
}

#[inline(always)]
pub unsafe fn IsSeqTwoByteString(map_object: Tagged_Map) -> bool {
    IsSeqString(map_object) && IsTwoByteString(map_object)
}

#[inline(always)]
pub unsafe fn IsExternalString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (kIsNotStringMask | kStringRepresentationMask)) == kExternalStringTag
}

#[inline(always)]
pub unsafe fn IsExternalString(map_object: Tagged_Map) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kExternalString, map_object)
}

#[inline(always)]
pub unsafe fn IsExternalOneByteString(map_object: Tagged_Map) -> bool {
    IsExternalString(map_object) && IsOneByteString(map_object)
}

#[inline(always)]
pub unsafe fn IsExternalTwoByteString(map_object: Tagged_Map) -> bool {
    IsExternalString(map_object) && IsTwoByteString(map_object)
}

#[inline(always)]
pub unsafe fn IsUncachedExternalString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (kIsNotStringMask | kUncachedExternalStringMask | kStringRepresentationMask))
        == (kExternalStringTag | kUncachedExternalStringTag)
}

#[inline(always)]
pub unsafe fn IsUncachedExternalString(map_object: Tagged_Map) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kUncachedExternalString, map_object)
}

#[inline(always)]
pub unsafe fn IsConsString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (kIsNotStringMask | kStringRepresentationMask)) == kConsStringTag
}

#[inline(always)]
pub unsafe fn IsConsString(map_object: Tagged_Map) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kConsString, map_object)
}

#[inline(always)]
pub unsafe fn IsSlicedString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (kIsNotStringMask | kStringRepresentationMask)) == kSlicedStringTag
}

#[inline(always)]
pub unsafe fn IsSlicedString(map_object: Tagged_Map) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kSlicedString, map_object)
}

#[inline(always)]
pub unsafe fn IsThinString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (kIsNotStringMask | kStringRepresentationMask)) == kThinStringTag
}

#[inline(always)]
pub unsafe fn IsThinString(map_object: Tagged_Map) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kThinString, map_object)
}

#[inline(always)]
pub unsafe fn IsOneByteString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & kStringEncodingMask) == kOneByteStringTag
}

#[inline(always)]
pub unsafe fn IsOneByteString(map_object: Tagged_Map) -> bool {
    let ptr = V8HeapCompressionScheme::CompressObject(map_object.base.base.ptr());
    (ptr & kStringMapEncodingMask) == kOneByteStringMapBit
}

#[inline(always)]
pub unsafe fn IsTwoByteString_InstanceType(instance_type: InstanceType) -> bool {
    (instance_type as u32 & kStringEncodingMask) == kTwoByteStringTag
}

#[inline(always)]
pub unsafe fn IsTwoByteString(map_object: Tagged_Map) -> bool {
    let ptr = V8HeapCompressionScheme::CompressObject(map_object.base.base.ptr());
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
pub unsafe fn IsSharedString(map_object: Tagged_Map) -> bool {
    // TODO(v8:12007): Set is_shared to true on internalized string when
    // v8_flags.shared_string_table is removed.
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kSharedSeqString, map_object)
        || CheckInstanceMapRange(kUniqueMapRangeOfStringType::kSharedExternalString, map_object)
        || (FlagValues::shared_string_table.to_bool() && IsInternalizedString(map_object))
}

#[inline(always)]
pub unsafe fn IsIndirectString(map_object: Tagged_Map) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kIndirectString, map_object)
}

#[inline(always)]
pub unsafe fn IsDirectString(map_object: Tagged_Map) -> bool {
    CheckInstanceMapRange(kUniqueMapRangeOfStringType::kDirectString, map_object)
}

#[inline(always)]
pub unsafe fn IsReferenceComparable(instance_type: InstanceType) -> bool {
    !IsString_InstanceType(instance_type) && !IsBigInt_InstanceType(instance_type) && instance_type != HEAP_NUMBER_TYPE
}

#[inline(always)]
pub unsafe fn IsGcSafeCode(map_object: Tagged_Map) -> bool { IsCode(map_object) }

#[inline(always)]
pub unsafe fn IsAbstractCode_InstanceType(instance_type: InstanceType) -> bool {
    IsBytecodeArray_InstanceType(instance_type) || IsCode_InstanceType(instance_type)
}

#[inline(always)]
pub unsafe fn IsAbstractCode(map_object: Tagged_Map) -> bool {
    IsAbstractCode_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsFreeSpaceOrFiller(map: Tagged_Map) -> bool {
    // Make sure that we can use fast immediate constants on arm64.
    CheckInstanceMapRange(
        pair_u32_u32::new_9df7(StaticReadOnlyRoot::kFreeSpaceMap, StaticReadOnlyRoot::kTwoPointerFillerMap),
        map,
    )
}

#[inline(always)]
pub unsafe fn IsMaybeReadOnlyJSObject_InstanceType(instance_type: InstanceType) -> bool {
    IsJSExternalObject_InstanceType(instance_type) || IsJSMessageObject_InstanceType(instance_type)
}

#[inline(always)]
pub unsafe fn IsMaybeReadOnlyJSObject(map_object: Tagged_Map) -> bool {
    IsMaybeReadOnlyJSObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsPropertyDictionary_InstanceType(instance_type: InstanceType) -> bool {
    instance_type == PROPERTY_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn IsPropertyDictionary(map_object: Tagged_Map) -> bool {
    IsPropertyDictionary_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline(always)]
pub unsafe fn IsJSApiWrapperObject_InstanceType(instance_type: InstanceType) -> bool {
    IsJSAPIObjectWithEmbedderSlots_InstanceType(instance_type) || IsJSSpecialObject_InstanceType(instance_type)
}

#[inline(always)]
pub unsafe fn IsJSApiWrapperObject(map_object: Tagged_Map) -> bool {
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
pub unsafe fn IsCppHeapPointerWrapperObject(map_object: Tagged_Map) -> bool {
    IsCppHeapPointerWrapperObject_InstanceType(Map::instance_type(map_object.op_arrow()))
}

#[inline]
pub unsafe fn IsContextMap(map: Tagged_Map) -> bool { IsContext(map) }

#[inline]
pub unsafe fn IsFreeSpaceOrFillerMap(map: Tagged_Map) -> bool { IsFreeSpaceOrFiller(map) }

#[inline]
pub unsafe fn IsHeapNumberMap(map: Tagged_Map) -> bool { IsHeapNumber(map) }

#[inline]
pub unsafe fn IsJSApiWrapperObjectMap(map: Tagged_Map) -> bool { IsJSApiWrapperObject(map) }

#[inline]
pub unsafe fn IsJSArgumentsObjectMap(map: Tagged_Map) -> bool { IsJSArgumentsObject(map) }

#[inline]
pub unsafe fn IsJSArrayMap(map: Tagged_Map) -> bool { IsJSArray(map) }

#[inline]
pub unsafe fn IsJSErrorMap(map: Tagged_Map) -> bool { IsJSError(map) }

#[inline]
pub unsafe fn IsJSFunctionWithoutPrototypeMap(map: Tagged_Map) -> bool { IsJSFunctionWithoutPrototype(map) }

#[inline]
pub unsafe fn IsJSGlobalObjectMap(map: Tagged_Map) -> bool { IsJSGlobalObject(map) }

#[inline]
pub unsafe fn IsJSGlobalProxyMap(map: Tagged_Map) -> bool { IsJSGlobalProxy(map) }

#[inline]
pub unsafe fn IsJSModuleNamespaceMap(map: Tagged_Map) -> bool { IsJSModuleNamespace(map) }

#[inline]
pub unsafe fn IsJSObjectMap(map: Tagged_Map) -> bool { IsJSObject(map) }

#[inline]
pub unsafe fn IsJSProxyMap(map: Tagged_Map) -> bool { IsJSProxy(map) }

#[inline]
pub unsafe fn IsJSReceiverMap(map: Tagged_Map) -> bool { IsJSReceiver(map) }

#[inline]
pub unsafe fn IsJSTypedArrayMap(map: Tagged_Map) -> bool { IsJSTypedArray(map) }

#[inline]
pub unsafe fn IsMaybeReadOnlyJSObjectMap(map: Tagged_Map) -> bool { IsMaybeReadOnlyJSObject(map) }

#[inline]
pub unsafe fn IsStringMap(map: Tagged_Map) -> bool { IsString(map) }

#[inline]
pub unsafe fn IsWasmCustomMapMap(map: Tagged_Map) -> bool { IsWasmCustomMap(map) }

#[inline]
pub unsafe fn IsWasmObjectMap(map: Tagged_Map) -> bool { IsWasmObject(map) }

#[inline]
pub unsafe fn IsAnyWasmObjectMap(map: Tagged_Map) -> bool {
    // Most Wasm object types form a contiguous range and can be covered by a
    // single generated range-based check, but WASM_CUSTOM_MAP_TYPE is separate.
    IsWasmObjectMap(map) || IsWasmCustomMapMap(map)
}

// We use the full 16 bits of the instance_type field to encode heap object
// instance types. All the high-order bits (bits 7-15) are cleared if the object
// is a string, and contain set bits if it is not a string.
pub const kIsNotStringMask: u32 = !((1i32 << 7) - 1) as u32;

pub const kStringTag: u32 = 0;

// For strings, bits 0-2 indicate the representation of the string. In
// particular, bit 0 indicates whether the string is direct or indirect.
pub const kStringRepresentationMask: u32 = (1 << 3) - 1;

pub type StringRepresentationTag = u32;
pub const kSeqStringTag: StringRepresentationTag = 0;
pub const kConsStringTag: StringRepresentationTag = 1;
pub const kExternalStringTag: StringRepresentationTag = 2;
pub const kSlicedStringTag: StringRepresentationTag = 3;
pub const kThinStringTag: StringRepresentationTag = 5;

pub const kIsIndirectStringMask: u32 = 1 << 0;

pub const kThinStringTagBit: u32 = 1 << 2;

// For strings, bit 3 indicates whether the string consists of two-byte
// characters or one-byte characters.
pub const kStringEncodingMask: u32 = 1 << 3;

pub const kTwoByteStringTag: u32 = 0;

pub const kOneByteStringTag: u32 = 1 << 3;

// Combined tags for convenience (add more if needed).
pub const kStringRepresentationAndEncodingMask: u32 = kStringRepresentationMask | kStringEncodingMask;

pub const kSeqOneByteStringTag: u32 = kSeqStringTag | kOneByteStringTag;

pub const kSeqTwoByteStringTag: u32 = kSeqStringTag | kTwoByteStringTag;

// For strings, bit 4 indicates whether the data pointer of an external string
// is cached. Note that the string representation is expected to be
// kExternalStringTag.
pub const kUncachedExternalStringMask: u32 = 1 << 4;

pub const kUncachedExternalStringTag: u32 = 1 << 4;

// For strings, bit 5 indicates that the string is accessible by more than one
// thread. Note that a string that is allocated in the shared heap is not
// accessible by more than one thread until it is explicitly shared (e.g. by
// postMessage).
//
// Runtime code that shares strings with other threads directly need to manually
// set this bit.
//
// TODO(v8:12007): External strings cannot be shared yet.
//
// TODO(v8:12007): This bit is currently ignored on internalized strings, which
// are either always shared or always not shared depending on
// v8_flags.shared_string_table. This will be hardcoded once
// v8_flags.shared_string_table is removed.
pub const kSharedStringMask: u32 = 1 << 5;

pub const kSharedStringTag: u32 = 1 << 5;

// For strings, bit 6 indicates that the string is internalized (if not set) or
// isn't (if set). It is the highest string bit so that it forms a contiguous
// run with kIsNotStringMask: the combined "is not an internalized string" mask
// is then a logical immediate on arm64.
pub const kIsNotInternalizedMask: u32 = 1 << 6;

pub const kNotInternalizedTag: u32 = 1 << 6;

pub const kInternalizedTag: u32 = 0;

// A ConsString with an empty string as the right side is a candidate
// for being shortcut by the garbage collector. We don't allocate any
// non-flat internalized strings, so we do not shortcut them thereby
// avoiding turning internalized strings into strings. The bit-masks
// below contain the internalized bit as additional safety.
// See heap.cc, mark-compact.cc and heap-visitor.cc.
pub const kShortcutTypeMask: u32 = kIsNotStringMask | kIsNotInternalizedMask | kStringRepresentationMask;

pub const kShortcutTypeTag: u32 = kConsStringTag | kNotInternalizedTag;

#[inline]
pub unsafe fn IsShortcutCandidate(type_: i32) -> bool { (type_ as u32 & kShortcutTypeMask) == kShortcutTypeTag }

pub type InstanceType = u16;
pub const INTERNALIZED_TWO_BYTE_STRING_TYPE: InstanceType =
    (kTwoByteStringTag | kSeqStringTag | kInternalizedTag) as u16;
pub const INTERNALIZED_ONE_BYTE_STRING_TYPE: InstanceType =
    (kOneByteStringTag | kSeqStringTag | kInternalizedTag) as u16;
pub const EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE: InstanceType =
    (kTwoByteStringTag | kExternalStringTag | kInternalizedTag) as u16;
pub const EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE: InstanceType =
    (kOneByteStringTag | kExternalStringTag | kInternalizedTag) as u16;
pub const UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE: InstanceType =
    (EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as u32 | kUncachedExternalStringTag | kInternalizedTag) as u16;
pub const UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE: InstanceType =
    (EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as u32 | kUncachedExternalStringTag | kInternalizedTag) as u16;
pub const SEQ_TWO_BYTE_STRING_TYPE: InstanceType = INTERNALIZED_TWO_BYTE_STRING_TYPE | kNotInternalizedTag as u16;
pub const SEQ_ONE_BYTE_STRING_TYPE: InstanceType = INTERNALIZED_ONE_BYTE_STRING_TYPE | kNotInternalizedTag as u16;
pub const CONS_TWO_BYTE_STRING_TYPE: InstanceType = (kTwoByteStringTag | kConsStringTag | kNotInternalizedTag) as u16;
pub const CONS_ONE_BYTE_STRING_TYPE: InstanceType = (kOneByteStringTag | kConsStringTag | kNotInternalizedTag) as u16;
pub const SLICED_TWO_BYTE_STRING_TYPE: InstanceType =
    (kTwoByteStringTag | kSlicedStringTag | kNotInternalizedTag) as u16;
pub const SLICED_ONE_BYTE_STRING_TYPE: InstanceType =
    (kOneByteStringTag | kSlicedStringTag | kNotInternalizedTag) as u16;
pub const EXTERNAL_TWO_BYTE_STRING_TYPE: InstanceType =
    EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE | kNotInternalizedTag as u16;
pub const EXTERNAL_ONE_BYTE_STRING_TYPE: InstanceType =
    EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE | kNotInternalizedTag as u16;
pub const UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE: InstanceType =
    UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE | kNotInternalizedTag as u16;
pub const UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE: InstanceType =
    UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE | kNotInternalizedTag as u16;
pub const THIN_TWO_BYTE_STRING_TYPE: InstanceType = (kTwoByteStringTag | kThinStringTag | kNotInternalizedTag) as u16;
pub const THIN_ONE_BYTE_STRING_TYPE: InstanceType = (kOneByteStringTag | kThinStringTag | kNotInternalizedTag) as u16;
pub const SHARED_SEQ_TWO_BYTE_STRING_TYPE: InstanceType = SEQ_TWO_BYTE_STRING_TYPE | kSharedStringTag as u16;
pub const SHARED_SEQ_ONE_BYTE_STRING_TYPE: InstanceType = SEQ_ONE_BYTE_STRING_TYPE | kSharedStringTag as u16;
pub const SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE: InstanceType = EXTERNAL_TWO_BYTE_STRING_TYPE | kSharedStringTag as u16;
pub const SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE: InstanceType = EXTERNAL_ONE_BYTE_STRING_TYPE | kSharedStringTag as u16;
pub const SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE: InstanceType =
    UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE | kSharedStringTag as u16;
pub const SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE: InstanceType =
    UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE | kSharedStringTag as u16;
pub const FIRST_HEAP_OBJECT_TYPE: InstanceType = 0;
pub const FIRST_PRIMITIVE_HEAP_OBJECT_TYPE: InstanceType = 0;
pub const FIRST_NAME_TYPE: InstanceType = 0;
pub const FIRST_STRING_TYPE: InstanceType = 0;
pub const FIRST_SYMBOL_TYPE: InstanceType = 128;
pub const SYMBOL_TYPE: InstanceType = 128;
pub const LAST_SYMBOL_TYPE: InstanceType = 128;
pub const LAST_NAME_TYPE: InstanceType = 128;
pub const FIRST_BIG_INT_BASE_TYPE: InstanceType = 129;
pub const BIG_INT_BASE_TYPE: InstanceType = 129;
pub const LAST_BIG_INT_BASE_TYPE: InstanceType = 129;
pub const FIRST_HEAP_NUMBER_TYPE: InstanceType = 130;
pub const HEAP_NUMBER_TYPE: InstanceType = 130;
pub const LAST_HEAP_NUMBER_TYPE: InstanceType = 130;
pub const FIRST_ODDBALL_TYPE: InstanceType = 131;
pub const ODDBALL_TYPE: InstanceType = 131;
pub const LAST_ODDBALL_TYPE: InstanceType = 131;
pub const LAST_PRIMITIVE_HEAP_OBJECT_TYPE: InstanceType = 131;
pub const FIRST_STRUCT_TYPE: InstanceType = 132;
pub const FIRST_MICROTASK_TYPE: InstanceType = 132;
pub const FIRST_PROMISE_REACTION_JOB_TASK_TYPE: InstanceType = 132;
pub const FIRST_PROMISE_FULFILL_REACTION_JOB_TASK_TYPE: InstanceType = 132;
pub const PROMISE_FULFILL_REACTION_JOB_TASK_TYPE: InstanceType = 132;
pub const LAST_PROMISE_FULFILL_REACTION_JOB_TASK_TYPE: InstanceType = 132;
pub const FIRST_PROMISE_REJECT_REACTION_JOB_TASK_TYPE: InstanceType = 133;
pub const PROMISE_REJECT_REACTION_JOB_TASK_TYPE: InstanceType = 133;
pub const LAST_PROMISE_REJECT_REACTION_JOB_TASK_TYPE: InstanceType = 133;
pub const LAST_PROMISE_REACTION_JOB_TASK_TYPE: InstanceType = 133;
pub const FIRST_ASYNC_RESUME_TASK_TYPE: InstanceType = 134;
pub const ASYNC_RESUME_TASK_TYPE: InstanceType = 134;
pub const LAST_ASYNC_RESUME_TASK_TYPE: InstanceType = 134;
pub const FIRST_CALLABLE_TASK_TYPE: InstanceType = 135;
pub const CALLABLE_TASK_TYPE: InstanceType = 135;
pub const LAST_CALLABLE_TASK_TYPE: InstanceType = 135;
pub const FIRST_CALLBACK_TASK_TYPE: InstanceType = 136;
pub const CALLBACK_TASK_TYPE: InstanceType = 136;
pub const LAST_CALLBACK_TASK_TYPE: InstanceType = 136;
pub const FIRST_PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE: InstanceType = 137;
pub const PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE: InstanceType = 137;
pub const LAST_PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE: InstanceType = 137;
pub const LAST_MICROTASK_TYPE: InstanceType = 137;
pub const FIRST_DATA_HANDLER_TYPE: InstanceType = 138;
pub const FIRST_LOAD_HANDLER_TYPE: InstanceType = 138;
pub const LOAD_HANDLER_TYPE: InstanceType = 138;
pub const LAST_LOAD_HANDLER_TYPE: InstanceType = 138;
pub const FIRST_STORE_HANDLER_TYPE: InstanceType = 139;
pub const STORE_HANDLER_TYPE: InstanceType = 139;
pub const LAST_STORE_HANDLER_TYPE: InstanceType = 139;
pub const LAST_DATA_HANDLER_TYPE: InstanceType = 139;
pub const FIRST_ACCESS_CHECK_INFO_TYPE: InstanceType = 140;
pub const ACCESS_CHECK_INFO_TYPE: InstanceType = 140;
pub const LAST_ACCESS_CHECK_INFO_TYPE: InstanceType = 140;
pub const FIRST_ACCESSOR_PAIR_TYPE: InstanceType = 141;
pub const ACCESSOR_PAIR_TYPE: InstanceType = 141;
pub const LAST_ACCESSOR_PAIR_TYPE: InstanceType = 141;
pub const FIRST_ALIASED_ARGUMENTS_ENTRY_TYPE: InstanceType = 142;
pub const ALIASED_ARGUMENTS_ENTRY_TYPE: InstanceType = 142;
pub const LAST_ALIASED_ARGUMENTS_ENTRY_TYPE: InstanceType = 142;
pub const FIRST_ARRAY_BOILERPLATE_DESCRIPTION_TYPE: InstanceType = 143;
pub const ARRAY_BOILERPLATE_DESCRIPTION_TYPE: InstanceType = 143;
pub const LAST_ARRAY_BOILERPLATE_DESCRIPTION_TYPE: InstanceType = 143;
pub const FIRST_ASYNC_GENERATOR_REQUEST_TYPE: InstanceType = 144;
pub const ASYNC_GENERATOR_REQUEST_TYPE: InstanceType = 144;
pub const LAST_ASYNC_GENERATOR_REQUEST_TYPE: InstanceType = 144;
pub const FIRST_BREAK_POINT_TYPE: InstanceType = 145;
pub const BREAK_POINT_TYPE: InstanceType = 145;
pub const LAST_BREAK_POINT_TYPE: InstanceType = 145;
pub const FIRST_BREAK_POINT_INFO_TYPE: InstanceType = 146;
pub const BREAK_POINT_INFO_TYPE: InstanceType = 146;
pub const LAST_BREAK_POINT_INFO_TYPE: InstanceType = 146;
pub const FIRST_BYTECODE_WRAPPER_TYPE: InstanceType = 147;
pub const BYTECODE_WRAPPER_TYPE: InstanceType = 147;
pub const LAST_BYTECODE_WRAPPER_TYPE: InstanceType = 147;
pub const FIRST_CALL_SITE_INFO_TYPE: InstanceType = 148;
pub const CALL_SITE_INFO_TYPE: InstanceType = 148;
pub const LAST_CALL_SITE_INFO_TYPE: InstanceType = 148;
pub const FIRST_CLASS_BOILERPLATE_TYPE: InstanceType = 149;
pub const CLASS_BOILERPLATE_TYPE: InstanceType = 149;
pub const LAST_CLASS_BOILERPLATE_TYPE: InstanceType = 149;
pub const FIRST_CLASS_POSITIONS_TYPE: InstanceType = 150;
pub const CLASS_POSITIONS_TYPE: InstanceType = 150;
pub const LAST_CLASS_POSITIONS_TYPE: InstanceType = 150;
pub const FIRST_CODE_WRAPPER_TYPE: InstanceType = 151;
pub const CODE_WRAPPER_TYPE: InstanceType = 151;
pub const LAST_CODE_WRAPPER_TYPE: InstanceType = 151;
pub const FIRST_DEBUG_SCRIPT_SCOPE_INFO_TYPE: InstanceType = 152;
pub const DEBUG_SCRIPT_SCOPE_INFO_TYPE: InstanceType = 152;
pub const LAST_DEBUG_SCRIPT_SCOPE_INFO_TYPE: InstanceType = 152;
pub const FIRST_ENUM_CACHE_TYPE: InstanceType = 153;
pub const ENUM_CACHE_TYPE: InstanceType = 153;
pub const LAST_ENUM_CACHE_TYPE: InstanceType = 153;
pub const FIRST_ERROR_STACK_DATA_TYPE: InstanceType = 154;
pub const ERROR_STACK_DATA_TYPE: InstanceType = 154;
pub const LAST_ERROR_STACK_DATA_TYPE: InstanceType = 154;
pub const FIRST_FEEDBACK_CELL_TYPE: InstanceType = 155;
pub const FEEDBACK_CELL_TYPE: InstanceType = 155;
pub const LAST_FEEDBACK_CELL_TYPE: InstanceType = 155;
pub const FIRST_FOR_IN_ENUMERATOR_HOLDER_TYPE: InstanceType = 156;
pub const FOR_IN_ENUMERATOR_HOLDER_TYPE: InstanceType = 156;
pub const LAST_FOR_IN_ENUMERATOR_HOLDER_TYPE: InstanceType = 156;
pub const FIRST_FUNCTION_TEMPLATE_RARE_DATA_TYPE: InstanceType = 157;
pub const FUNCTION_TEMPLATE_RARE_DATA_TYPE: InstanceType = 157;
pub const LAST_FUNCTION_TEMPLATE_RARE_DATA_TYPE: InstanceType = 157;
pub const FIRST_MODULE_REQUEST_TYPE: InstanceType = 158;
pub const MODULE_REQUEST_TYPE: InstanceType = 158;
pub const LAST_MODULE_REQUEST_TYPE: InstanceType = 158;
pub const FIRST_PROMISE_CAPABILITY_TYPE: InstanceType = 159;
pub const PROMISE_CAPABILITY_TYPE: InstanceType = 159;
pub const LAST_PROMISE_CAPABILITY_TYPE: InstanceType = 159;
pub const FIRST_PROMISE_REACTION_TYPE: InstanceType = 160;
pub const PROMISE_REACTION_TYPE: InstanceType = 160;
pub const LAST_PROMISE_REACTION_TYPE: InstanceType = 160;
pub const FIRST_PROPERTY_DESCRIPTOR_OBJECT_TYPE: InstanceType = 161;
pub const PROPERTY_DESCRIPTOR_OBJECT_TYPE: InstanceType = 161;
pub const LAST_PROPERTY_DESCRIPTOR_OBJECT_TYPE: InstanceType = 161;
pub const FIRST_PROTOTYPE_INFO_TYPE: InstanceType = 162;
pub const PROTOTYPE_INFO_TYPE: InstanceType = 162;
pub const LAST_PROTOTYPE_INFO_TYPE: InstanceType = 162;
pub const FIRST_PROTOTYPE_SHARED_CLOSURE_INFO_TYPE: InstanceType = 163;
pub const PROTOTYPE_SHARED_CLOSURE_INFO_TYPE: InstanceType = 163;
pub const LAST_PROTOTYPE_SHARED_CLOSURE_INFO_TYPE: InstanceType = 163;
pub const FIRST_REG_EXP_BOILERPLATE_DESCRIPTION_TYPE: InstanceType = 164;
pub const REG_EXP_BOILERPLATE_DESCRIPTION_TYPE: InstanceType = 164;
pub const LAST_REG_EXP_BOILERPLATE_DESCRIPTION_TYPE: InstanceType = 164;
pub const FIRST_REG_EXP_DATA_WRAPPER_TYPE: InstanceType = 165;
pub const REG_EXP_DATA_WRAPPER_TYPE: InstanceType = 165;
pub const LAST_REG_EXP_DATA_WRAPPER_TYPE: InstanceType = 165;
pub const FIRST_SCRIPT_TYPE: InstanceType = 166;
pub const SCRIPT_TYPE: InstanceType = 166;
pub const LAST_SCRIPT_TYPE: InstanceType = 166;
pub const FIRST_SCRIPT_OR_MODULE_TYPE: InstanceType = 167;
pub const SCRIPT_OR_MODULE_TYPE: InstanceType = 167;
pub const LAST_SCRIPT_OR_MODULE_TYPE: InstanceType = 167;
pub const FIRST_SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE: InstanceType = 168;
pub const SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE: InstanceType = 168;
pub const LAST_SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE: InstanceType = 168;
pub const FIRST_STACK_FRAME_INFO_TYPE: InstanceType = 169;
pub const STACK_FRAME_INFO_TYPE: InstanceType = 169;
pub const LAST_STACK_FRAME_INFO_TYPE: InstanceType = 169;
pub const FIRST_STACK_TRACE_INFO_TYPE: InstanceType = 170;
pub const STACK_TRACE_INFO_TYPE: InstanceType = 170;
pub const LAST_STACK_TRACE_INFO_TYPE: InstanceType = 170;
pub const FIRST_TEMPLATE_OBJECT_DESCRIPTION_TYPE: InstanceType = 171;
pub const TEMPLATE_OBJECT_DESCRIPTION_TYPE: InstanceType = 171;
pub const LAST_TEMPLATE_OBJECT_DESCRIPTION_TYPE: InstanceType = 171;
pub const FIRST_TUPLE2_TYPE: InstanceType = 172;
pub const TUPLE2_TYPE: InstanceType = 172;
pub const LAST_TUPLE2_TYPE: InstanceType = 172;
pub const FIRST_WASM_EXCEPTION_TAG_TYPE: InstanceType = 173;
pub const WASM_EXCEPTION_TAG_TYPE: InstanceType = 173;
pub const LAST_WASM_EXCEPTION_TAG_TYPE: InstanceType = 173;
pub const LAST_STRUCT_TYPE: InstanceType = 173;
pub const FIRST_TRUSTED_OBJECT_TYPE: InstanceType = 174;
pub const FIRST_EXPOSED_TRUSTED_OBJECT_TYPE: InstanceType = 174;
pub const FIRST_UNCOMPILED_DATA_TYPE: InstanceType = 174;
pub const FIRST_UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE: InstanceType = 174;
pub const UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE: InstanceType = 174;
pub const FIRST_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE: InstanceType = 175;
pub const UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE: InstanceType = 175;
pub const LAST_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE: InstanceType = 175;
pub const LAST_UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE: InstanceType = 175;
pub const FIRST_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE: InstanceType = 176;
pub const UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE: InstanceType = 176;
pub const FIRST_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE: InstanceType = 177;
pub const UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE: InstanceType = 177;
pub const LAST_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE: InstanceType = 177;
pub const LAST_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE: InstanceType = 177;
pub const LAST_UNCOMPILED_DATA_TYPE: InstanceType = 177;
pub const FIRST_REG_EXP_DATA_TYPE: InstanceType = 178;
pub const REG_EXP_DATA_TYPE: InstanceType = 178;
pub const FIRST_ATOM_REG_EXP_DATA_TYPE: InstanceType = 179;
pub const ATOM_REG_EXP_DATA_TYPE: InstanceType = 179;
pub const LAST_ATOM_REG_EXP_DATA_TYPE: InstanceType = 179;
pub const FIRST_IR_REG_EXP_DATA_TYPE: InstanceType = 180;
pub const IR_REG_EXP_DATA_TYPE: InstanceType = 180;
pub const LAST_IR_REG_EXP_DATA_TYPE: InstanceType = 180;
pub const LAST_REG_EXP_DATA_TYPE: InstanceType = 180;
pub const FIRST_WASM_FUNCTION_DATA_TYPE: InstanceType = 181;
pub const WASM_FUNCTION_DATA_TYPE: InstanceType = 181;
pub const FIRST_WASM_CAPI_FUNCTION_DATA_TYPE: InstanceType = 182;
pub const WASM_CAPI_FUNCTION_DATA_TYPE: InstanceType = 182;
pub const LAST_WASM_CAPI_FUNCTION_DATA_TYPE: InstanceType = 182;
pub const FIRST_WASM_EXPORTED_FUNCTION_DATA_TYPE: InstanceType = 183;
pub const WASM_EXPORTED_FUNCTION_DATA_TYPE: InstanceType = 183;
pub const LAST_WASM_EXPORTED_FUNCTION_DATA_TYPE: InstanceType = 183;
pub const LAST_WASM_FUNCTION_DATA_TYPE: InstanceType = 183;
pub const FIRST_BYTECODE_ARRAY_TYPE: InstanceType = 184;
pub const BYTECODE_ARRAY_TYPE: InstanceType = 184;
pub const LAST_BYTECODE_ARRAY_TYPE: InstanceType = 184;
pub const FIRST_CODE_TYPE: InstanceType = 185;
pub const CODE_TYPE: InstanceType = 185;
pub const LAST_CODE_TYPE: InstanceType = 185;
pub const FIRST_DEBUG_INFO_TYPE: InstanceType = 186;
pub const DEBUG_INFO_TYPE: InstanceType = 186;
pub const LAST_DEBUG_INFO_TYPE: InstanceType = 186;
pub const FIRST_INTERPRETER_DATA_TYPE: InstanceType = 187;
pub const INTERPRETER_DATA_TYPE: InstanceType = 187;
pub const LAST_INTERPRETER_DATA_TYPE: InstanceType = 187;
pub const FIRST_WASM_DISPATCH_TABLE_TYPE: InstanceType = 188;
pub const WASM_DISPATCH_TABLE_TYPE: InstanceType = 188;
pub const LAST_WASM_DISPATCH_TABLE_TYPE: InstanceType = 188;
pub const FIRST_WASM_INTERNAL_FUNCTION_TYPE: InstanceType = 189;
pub const WASM_INTERNAL_FUNCTION_TYPE: InstanceType = 189;
pub const LAST_WASM_INTERNAL_FUNCTION_TYPE: InstanceType = 189;
pub const FIRST_WASM_SUSPENDER_OBJECT_TYPE: InstanceType = 190;
pub const WASM_SUSPENDER_OBJECT_TYPE: InstanceType = 190;
pub const LAST_WASM_SUSPENDER_OBJECT_TYPE: InstanceType = 190;
pub const FIRST_WASM_TRUSTED_INSTANCE_DATA_TYPE: InstanceType = 191;
pub const WASM_TRUSTED_INSTANCE_DATA_TYPE: InstanceType = 191;
pub const LAST_WASM_TRUSTED_INSTANCE_DATA_TYPE: InstanceType = 191;
pub const LAST_EXPOSED_TRUSTED_OBJECT_TYPE: InstanceType = 191;
pub const FIRST_TRUSTED_FIXED_ARRAY_BASE_TYPE: InstanceType = 192;
pub const FIRST_PROTECTED_FIXED_ARRAY_TYPE: InstanceType = 192;
pub const PROTECTED_FIXED_ARRAY_TYPE: InstanceType = 192;
pub const LAST_PROTECTED_FIXED_ARRAY_TYPE: InstanceType = 192;
pub const FIRST_PROTECTED_WEAK_FIXED_ARRAY_TYPE: InstanceType = 193;
pub const PROTECTED_WEAK_FIXED_ARRAY_TYPE: InstanceType = 193;
pub const LAST_PROTECTED_WEAK_FIXED_ARRAY_TYPE: InstanceType = 193;
pub const FIRST_TRUSTED_BYTE_ARRAY_TYPE: InstanceType = 194;
pub const TRUSTED_BYTE_ARRAY_TYPE: InstanceType = 194;
pub const LAST_TRUSTED_BYTE_ARRAY_TYPE: InstanceType = 194;
pub const FIRST_TRUSTED_FIXED_ARRAY_TYPE: InstanceType = 195;
pub const TRUSTED_FIXED_ARRAY_TYPE: InstanceType = 195;
pub const LAST_TRUSTED_FIXED_ARRAY_TYPE: InstanceType = 195;
pub const FIRST_TRUSTED_WEAK_FIXED_ARRAY_TYPE: InstanceType = 196;
pub const TRUSTED_WEAK_FIXED_ARRAY_TYPE: InstanceType = 196;
pub const LAST_TRUSTED_WEAK_FIXED_ARRAY_TYPE: InstanceType = 196;
pub const LAST_TRUSTED_FIXED_ARRAY_BASE_TYPE: InstanceType = 196;
pub const FIRST_INSTRUCTION_STREAM_TYPE: InstanceType = 197;
pub const INSTRUCTION_STREAM_TYPE: InstanceType = 197;
pub const LAST_INSTRUCTION_STREAM_TYPE: InstanceType = 197;
pub const FIRST_SHARED_FUNCTION_INFO_WRAPPER_TYPE: InstanceType = 198;
pub const SHARED_FUNCTION_INFO_WRAPPER_TYPE: InstanceType = 198;
pub const LAST_SHARED_FUNCTION_INFO_WRAPPER_TYPE: InstanceType = 198;
pub const FIRST_TRUSTED_FOREIGN_TYPE: InstanceType = 199;
pub const TRUSTED_FOREIGN_TYPE: InstanceType = 199;
pub const LAST_TRUSTED_FOREIGN_TYPE: InstanceType = 199;
pub const FIRST_WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE: InstanceType = 200;
pub const WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE: InstanceType = 200;
pub const LAST_WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE: InstanceType = 200;
pub const FIRST_WASM_IMPORT_DATA_TYPE: InstanceType = 201;
pub const WASM_IMPORT_DATA_TYPE: InstanceType = 201;
pub const LAST_WASM_IMPORT_DATA_TYPE: InstanceType = 201;
pub const LAST_TRUSTED_OBJECT_TYPE: InstanceType = 201;
pub const FIRST_MAP_TYPE: InstanceType = 202;
pub const MAP_TYPE: InstanceType = 202;
pub const FIRST_WASM_CUSTOM_MAP_TYPE: InstanceType = 203;
pub const WASM_CUSTOM_MAP_TYPE: InstanceType = 203;
pub const LAST_WASM_CUSTOM_MAP_TYPE: InstanceType = 203;
pub const LAST_MAP_TYPE: InstanceType = 203;
pub const FIRST_FOREIGN_TYPE: InstanceType = 204;
pub const FOREIGN_TYPE: InstanceType = 204;
pub const LAST_FOREIGN_TYPE: InstanceType = 204;
pub const FIRST_FIXED_ARRAY_BASE_TYPE: InstanceType = 205;
pub const FIRST_FIXED_ARRAY_TYPE: InstanceType = 205;
pub const FIXED_ARRAY_TYPE: InstanceType = 205;
pub const FIRST_HASH_TABLE_TYPE: InstanceType = 206;
pub const HASH_TABLE_TYPE: InstanceType = 206;
pub const FIRST_EPHEMERON_HASH_TABLE_TYPE: InstanceType = 207;
pub const EPHEMERON_HASH_TABLE_TYPE: InstanceType = 207;
pub const LAST_EPHEMERON_HASH_TABLE_TYPE: InstanceType = 207;
pub const FIRST_GLOBAL_DICTIONARY_TYPE: InstanceType = 208;
pub const GLOBAL_DICTIONARY_TYPE: InstanceType = 208;
pub const LAST_GLOBAL_DICTIONARY_TYPE: InstanceType = 208;
pub const FIRST_NAME_DICTIONARY_TYPE: InstanceType = 209;
pub const NAME_DICTIONARY_TYPE: InstanceType = 209;
pub const LAST_NAME_DICTIONARY_TYPE: InstanceType = 209;
pub const FIRST_NAME_TO_INDEX_HASH_TABLE_TYPE: InstanceType = 210;
pub const NAME_TO_INDEX_HASH_TABLE_TYPE: InstanceType = 210;
pub const LAST_NAME_TO_INDEX_HASH_TABLE_TYPE: InstanceType = 210;
pub const FIRST_NUMBER_DICTIONARY_TYPE: InstanceType = 211;
pub const NUMBER_DICTIONARY_TYPE: InstanceType = 211;
pub const LAST_NUMBER_DICTIONARY_TYPE: InstanceType = 211;
pub const FIRST_REGISTERED_SYMBOL_TABLE_TYPE: InstanceType = 212;
pub const REGISTERED_SYMBOL_TABLE_TYPE: InstanceType = 212;
pub const LAST_REGISTERED_SYMBOL_TABLE_TYPE: InstanceType = 212;
pub const FIRST_SIMPLE_NAME_DICTIONARY_TYPE: InstanceType = 213;
pub const SIMPLE_NAME_DICTIONARY_TYPE: InstanceType = 213;
pub const LAST_SIMPLE_NAME_DICTIONARY_TYPE: InstanceType = 213;
pub const FIRST_SIMPLE_NUMBER_DICTIONARY_TYPE: InstanceType = 214;
pub const SIMPLE_NUMBER_DICTIONARY_TYPE: InstanceType = 214;
pub const LAST_SIMPLE_NUMBER_DICTIONARY_TYPE: InstanceType = 214;
pub const LAST_HASH_TABLE_TYPE: InstanceType = 214;
pub const FIRST_ORDERED_HASH_MAP_TYPE: InstanceType = 215;
pub const ORDERED_HASH_MAP_TYPE: InstanceType = 215;
pub const LAST_ORDERED_HASH_MAP_TYPE: InstanceType = 215;
pub const FIRST_ORDERED_HASH_SET_TYPE: InstanceType = 216;
pub const ORDERED_HASH_SET_TYPE: InstanceType = 216;
pub const LAST_ORDERED_HASH_SET_TYPE: InstanceType = 216;
pub const FIRST_ORDERED_NAME_DICTIONARY_TYPE: InstanceType = 217;
pub const ORDERED_NAME_DICTIONARY_TYPE: InstanceType = 217;
pub const LAST_ORDERED_NAME_DICTIONARY_TYPE: InstanceType = 217;
pub const LAST_FIXED_ARRAY_TYPE: InstanceType = 217;
pub const FIRST_WEAK_FIXED_ARRAY_TYPE: InstanceType = 218;
pub const WEAK_FIXED_ARRAY_TYPE: InstanceType = 218;
pub const FIRST_TRANSITION_ARRAY_TYPE: InstanceType = 219;
pub const TRANSITION_ARRAY_TYPE: InstanceType = 219;
pub const LAST_TRANSITION_ARRAY_TYPE: InstanceType = 219;
pub const LAST_WEAK_FIXED_ARRAY_TYPE: InstanceType = 219;
pub const FIRST_BYTE_ARRAY_TYPE: InstanceType = 220;
pub const BYTE_ARRAY_TYPE: InstanceType = 220;
pub const LAST_BYTE_ARRAY_TYPE: InstanceType = 220;
pub const FIRST_CLOSURE_FEEDBACK_CELL_ARRAY_TYPE: InstanceType = 221;
pub const CLOSURE_FEEDBACK_CELL_ARRAY_TYPE: InstanceType = 221;
pub const LAST_CLOSURE_FEEDBACK_CELL_ARRAY_TYPE: InstanceType = 221;
pub const FIRST_FIXED_DOUBLE_ARRAY_TYPE: InstanceType = 222;
pub const FIXED_DOUBLE_ARRAY_TYPE: InstanceType = 222;
pub const LAST_FIXED_DOUBLE_ARRAY_TYPE: InstanceType = 222;
pub const FIRST_OBJECT_BOILERPLATE_DESCRIPTION_TYPE: InstanceType = 223;
pub const OBJECT_BOILERPLATE_DESCRIPTION_TYPE: InstanceType = 223;
pub const LAST_OBJECT_BOILERPLATE_DESCRIPTION_TYPE: InstanceType = 223;
pub const FIRST_REG_EXP_MATCH_INFO_TYPE: InstanceType = 224;
pub const REG_EXP_MATCH_INFO_TYPE: InstanceType = 224;
pub const LAST_REG_EXP_MATCH_INFO_TYPE: InstanceType = 224;
pub const FIRST_SLOPPY_ARGUMENTS_ELEMENTS_TYPE: InstanceType = 225;
pub const SLOPPY_ARGUMENTS_ELEMENTS_TYPE: InstanceType = 225;
pub const LAST_SLOPPY_ARGUMENTS_ELEMENTS_TYPE: InstanceType = 225;
pub const FIRST_WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE: InstanceType = 226;
pub const WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE: InstanceType = 226;
pub const LAST_WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE: InstanceType = 226;
pub const LAST_FIXED_ARRAY_BASE_TYPE: InstanceType = 226;
pub const FIRST_CONTEXT_TYPE: InstanceType = 227;
pub const FIRST_AWAIT_CONTEXT_TYPE: InstanceType = 227;
pub const AWAIT_CONTEXT_TYPE: InstanceType = 227;
pub const LAST_AWAIT_CONTEXT_TYPE: InstanceType = 227;
pub const FIRST_BLOCK_CONTEXT_TYPE: InstanceType = 228;
pub const BLOCK_CONTEXT_TYPE: InstanceType = 228;
pub const LAST_BLOCK_CONTEXT_TYPE: InstanceType = 228;
pub const FIRST_CATCH_CONTEXT_TYPE: InstanceType = 229;
pub const CATCH_CONTEXT_TYPE: InstanceType = 229;
pub const LAST_CATCH_CONTEXT_TYPE: InstanceType = 229;
pub const FIRST_DEBUG_EVALUATE_CONTEXT_TYPE: InstanceType = 230;
pub const DEBUG_EVALUATE_CONTEXT_TYPE: InstanceType = 230;
pub const LAST_DEBUG_EVALUATE_CONTEXT_TYPE: InstanceType = 230;
pub const FIRST_EVAL_CONTEXT_TYPE: InstanceType = 231;
pub const EVAL_CONTEXT_TYPE: InstanceType = 231;
pub const LAST_EVAL_CONTEXT_TYPE: InstanceType = 231;
pub const FIRST_FUNCTION_CONTEXT_TYPE: InstanceType = 232;
pub const FUNCTION_CONTEXT_TYPE: InstanceType = 232;
pub const LAST_FUNCTION_CONTEXT_TYPE: InstanceType = 232;
pub const FIRST_MODULE_CONTEXT_TYPE: InstanceType = 233;
pub const MODULE_CONTEXT_TYPE: InstanceType = 233;
pub const LAST_MODULE_CONTEXT_TYPE: InstanceType = 233;
pub const FIRST_NATIVE_CONTEXT_TYPE: InstanceType = 234;
pub const NATIVE_CONTEXT_TYPE: InstanceType = 234;
pub const LAST_NATIVE_CONTEXT_TYPE: InstanceType = 234;
pub const FIRST_SCRIPT_CONTEXT_TYPE: InstanceType = 235;
pub const SCRIPT_CONTEXT_TYPE: InstanceType = 235;
pub const LAST_SCRIPT_CONTEXT_TYPE: InstanceType = 235;
pub const FIRST_WITH_CONTEXT_TYPE: InstanceType = 236;
pub const WITH_CONTEXT_TYPE: InstanceType = 236;
pub const LAST_WITH_CONTEXT_TYPE: InstanceType = 236;
pub const LAST_CONTEXT_TYPE: InstanceType = 236;
pub const FIRST_TURBOSHAFT_TYPE_TYPE: InstanceType = 237;
pub const FIRST_TURBOSHAFT_FLOAT64_TYPE_TYPE: InstanceType = 237;
pub const FIRST_TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE: InstanceType = 237;
pub const TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE: InstanceType = 237;
pub const LAST_TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE: InstanceType = 237;
pub const FIRST_TURBOSHAFT_FLOAT64_SET_TYPE_TYPE: InstanceType = 238;
pub const TURBOSHAFT_FLOAT64_SET_TYPE_TYPE: InstanceType = 238;
pub const LAST_TURBOSHAFT_FLOAT64_SET_TYPE_TYPE: InstanceType = 238;
pub const LAST_TURBOSHAFT_FLOAT64_TYPE_TYPE: InstanceType = 238;
pub const FIRST_TURBOSHAFT_WORD32_TYPE_TYPE: InstanceType = 239;
pub const FIRST_TURBOSHAFT_WORD32_RANGE_TYPE_TYPE: InstanceType = 239;
pub const TURBOSHAFT_WORD32_RANGE_TYPE_TYPE: InstanceType = 239;
pub const LAST_TURBOSHAFT_WORD32_RANGE_TYPE_TYPE: InstanceType = 239;
pub const FIRST_TURBOSHAFT_WORD32_SET_TYPE_TYPE: InstanceType = 240;
pub const TURBOSHAFT_WORD32_SET_TYPE_TYPE: InstanceType = 240;
pub const LAST_TURBOSHAFT_WORD32_SET_TYPE_TYPE: InstanceType = 240;
pub const LAST_TURBOSHAFT_WORD32_TYPE_TYPE: InstanceType = 240;
pub const FIRST_TURBOSHAFT_WORD64_TYPE_TYPE: InstanceType = 241;
pub const FIRST_TURBOSHAFT_WORD64_RANGE_TYPE_TYPE: InstanceType = 241;
pub const TURBOSHAFT_WORD64_RANGE_TYPE_TYPE: InstanceType = 241;
pub const LAST_TURBOSHAFT_WORD64_RANGE_TYPE_TYPE: InstanceType = 241;
pub const FIRST_TURBOSHAFT_WORD64_SET_TYPE_TYPE: InstanceType = 242;
pub const TURBOSHAFT_WORD64_SET_TYPE_TYPE: InstanceType = 242;
pub const LAST_TURBOSHAFT_WORD64_SET_TYPE_TYPE: InstanceType = 242;
pub const LAST_TURBOSHAFT_WORD64_TYPE_TYPE: InstanceType = 242;
pub const LAST_TURBOSHAFT_TYPE_TYPE: InstanceType = 242;
pub const FIRST_TURBOFAN_TYPE_TYPE: InstanceType = 243;
pub const FIRST_TURBOFAN_BITSET_TYPE_TYPE: InstanceType = 243;
pub const TURBOFAN_BITSET_TYPE_TYPE: InstanceType = 243;
pub const LAST_TURBOFAN_BITSET_TYPE_TYPE: InstanceType = 243;
pub const FIRST_TURBOFAN_HEAP_CONSTANT_TYPE_TYPE: InstanceType = 244;
pub const TURBOFAN_HEAP_CONSTANT_TYPE_TYPE: InstanceType = 244;
pub const LAST_TURBOFAN_HEAP_CONSTANT_TYPE_TYPE: InstanceType = 244;
pub const FIRST_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE: InstanceType = 245;
pub const TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE: InstanceType = 245;
pub const LAST_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE: InstanceType = 245;
pub const FIRST_TURBOFAN_RANGE_TYPE_TYPE: InstanceType = 246;
pub const TURBOFAN_RANGE_TYPE_TYPE: InstanceType = 246;
pub const LAST_TURBOFAN_RANGE_TYPE_TYPE: InstanceType = 246;
pub const FIRST_TURBOFAN_UNION_TYPE_TYPE: InstanceType = 247;
pub const TURBOFAN_UNION_TYPE_TYPE: InstanceType = 247;
pub const LAST_TURBOFAN_UNION_TYPE_TYPE: InstanceType = 247;
pub const LAST_TURBOFAN_TYPE_TYPE: InstanceType = 247;
pub const FIRST_SMALL_ORDERED_HASH_TABLE_TYPE: InstanceType = 248;
pub const FIRST_SMALL_ORDERED_HASH_MAP_TYPE: InstanceType = 248;
pub const SMALL_ORDERED_HASH_MAP_TYPE: InstanceType = 248;
pub const LAST_SMALL_ORDERED_HASH_MAP_TYPE: InstanceType = 248;
pub const FIRST_SMALL_ORDERED_HASH_SET_TYPE: InstanceType = 249;
pub const SMALL_ORDERED_HASH_SET_TYPE: InstanceType = 249;
pub const LAST_SMALL_ORDERED_HASH_SET_TYPE: InstanceType = 249;
pub const FIRST_SMALL_ORDERED_NAME_DICTIONARY_TYPE: InstanceType = 250;
pub const SMALL_ORDERED_NAME_DICTIONARY_TYPE: InstanceType = 250;
pub const LAST_SMALL_ORDERED_NAME_DICTIONARY_TYPE: InstanceType = 250;
pub const LAST_SMALL_ORDERED_HASH_TABLE_TYPE: InstanceType = 250;
pub const FIRST_TEMPLATE_INFO_TYPE: InstanceType = 251;
pub const FIRST_TEMPLATE_INFO_WITH_PROPERTIES_TYPE: InstanceType = 251;
pub const FIRST_FUNCTION_TEMPLATE_INFO_TYPE: InstanceType = 251;
pub const FUNCTION_TEMPLATE_INFO_TYPE: InstanceType = 251;
pub const LAST_FUNCTION_TEMPLATE_INFO_TYPE: InstanceType = 251;
pub const FIRST_OBJECT_TEMPLATE_INFO_TYPE: InstanceType = 252;
pub const OBJECT_TEMPLATE_INFO_TYPE: InstanceType = 252;
pub const LAST_OBJECT_TEMPLATE_INFO_TYPE: InstanceType = 252;
pub const LAST_TEMPLATE_INFO_WITH_PROPERTIES_TYPE: InstanceType = 252;
pub const FIRST_DICTIONARY_TEMPLATE_INFO_TYPE: InstanceType = 253;
pub const DICTIONARY_TEMPLATE_INFO_TYPE: InstanceType = 253;
pub const LAST_DICTIONARY_TEMPLATE_INFO_TYPE: InstanceType = 253;
pub const LAST_TEMPLATE_INFO_TYPE: InstanceType = 253;
pub const FIRST_MODULE_TYPE: InstanceType = 254;
pub const FIRST_SOURCE_TEXT_MODULE_TYPE: InstanceType = 254;
pub const SOURCE_TEXT_MODULE_TYPE: InstanceType = 254;
pub const LAST_SOURCE_TEXT_MODULE_TYPE: InstanceType = 254;
pub const FIRST_SYNTHETIC_MODULE_TYPE: InstanceType = 255;
pub const SYNTHETIC_MODULE_TYPE: InstanceType = 255;
pub const LAST_SYNTHETIC_MODULE_TYPE: InstanceType = 255;
pub const LAST_MODULE_TYPE: InstanceType = 255;
pub const FIRST_ACCESSOR_INFO_TYPE: InstanceType = 256;
pub const ACCESSOR_INFO_TYPE: InstanceType = 256;
pub const LAST_ACCESSOR_INFO_TYPE: InstanceType = 256;
pub const FIRST_ALLOCATION_SITE_TYPE: InstanceType = 257;
pub const ALLOCATION_SITE_TYPE: InstanceType = 257;
pub const LAST_ALLOCATION_SITE_TYPE: InstanceType = 257;
pub const FIRST_ARRAY_LIST_TYPE: InstanceType = 258;
pub const ARRAY_LIST_TYPE: InstanceType = 258;
pub const LAST_ARRAY_LIST_TYPE: InstanceType = 258;
pub const FIRST_CELL_TYPE: InstanceType = 259;
pub const CELL_TYPE: InstanceType = 259;
pub const LAST_CELL_TYPE: InstanceType = 259;
pub const FIRST_CONTEXT_CELL_TYPE: InstanceType = 260;
pub const CONTEXT_CELL_TYPE: InstanceType = 260;
pub const LAST_CONTEXT_CELL_TYPE: InstanceType = 260;
pub const FIRST_COVERAGE_INFO_TYPE: InstanceType = 261;
pub const COVERAGE_INFO_TYPE: InstanceType = 261;
pub const LAST_COVERAGE_INFO_TYPE: InstanceType = 261;
pub const FIRST_CPP_GCMANAGED_BASE_TYPE: InstanceType = 262;
pub const CPP_GCMANAGED_BASE_TYPE: InstanceType = 262;
pub const LAST_CPP_GCMANAGED_BASE_TYPE: InstanceType = 262;
pub const FIRST_CPP_HEAP_EXTERNAL_OBJECT_TYPE: InstanceType = 263;
pub const CPP_HEAP_EXTERNAL_OBJECT_TYPE: InstanceType = 263;
pub const LAST_CPP_HEAP_EXTERNAL_OBJECT_TYPE: InstanceType = 263;
pub const FIRST_DESCRIPTOR_ARRAY_TYPE: InstanceType = 264;
pub const DESCRIPTOR_ARRAY_TYPE: InstanceType = 264;
pub const LAST_DESCRIPTOR_ARRAY_TYPE: InstanceType = 264;
pub const FIRST_DOUBLE_STRING_CACHE_TYPE: InstanceType = 265;
pub const DOUBLE_STRING_CACHE_TYPE: InstanceType = 265;
pub const LAST_DOUBLE_STRING_CACHE_TYPE: InstanceType = 265;
pub const FIRST_EMBEDDER_DATA_ARRAY_TYPE: InstanceType = 266;
pub const EMBEDDER_DATA_ARRAY_TYPE: InstanceType = 266;
pub const LAST_EMBEDDER_DATA_ARRAY_TYPE: InstanceType = 266;
pub const FIRST_FEEDBACK_METADATA_TYPE: InstanceType = 267;
pub const FEEDBACK_METADATA_TYPE: InstanceType = 267;
pub const LAST_FEEDBACK_METADATA_TYPE: InstanceType = 267;
pub const FIRST_FEEDBACK_VECTOR_TYPE: InstanceType = 268;
pub const FEEDBACK_VECTOR_TYPE: InstanceType = 268;
pub const LAST_FEEDBACK_VECTOR_TYPE: InstanceType = 268;
pub const FIRST_FILLER_TYPE: InstanceType = 269;
pub const FILLER_TYPE: InstanceType = 269;
pub const LAST_FILLER_TYPE: InstanceType = 269;
pub const FIRST_FREE_SPACE_TYPE: InstanceType = 270;
pub const FREE_SPACE_TYPE: InstanceType = 270;
pub const LAST_FREE_SPACE_TYPE: InstanceType = 270;
pub const FIRST_HASH_SEED_WRAPPER_TYPE: InstanceType = 271;
pub const HASH_SEED_WRAPPER_TYPE: InstanceType = 271;
pub const LAST_HASH_SEED_WRAPPER_TYPE: InstanceType = 271;
pub const FIRST_HOLE_TYPE: InstanceType = 272;
pub const HOLE_TYPE: InstanceType = 272;
pub const LAST_HOLE_TYPE: InstanceType = 272;
pub const FIRST_INTERCEPTOR_INFO_TYPE: InstanceType = 273;
pub const INTERCEPTOR_INFO_TYPE: InstanceType = 273;
pub const LAST_INTERCEPTOR_INFO_TYPE: InstanceType = 273;
pub const FIRST_MEGA_DOM_HANDLER_TYPE: InstanceType = 274;
pub const MEGA_DOM_HANDLER_TYPE: InstanceType = 274;
pub const LAST_MEGA_DOM_HANDLER_TYPE: InstanceType = 274;
pub const FIRST_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE: InstanceType = 275;
pub const ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE: InstanceType = 275;
pub const LAST_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE: InstanceType = 275;
pub const FIRST_PREPARSE_DATA_TYPE: InstanceType = 276;
pub const PREPARSE_DATA_TYPE: InstanceType = 276;
pub const LAST_PREPARSE_DATA_TYPE: InstanceType = 276;
pub const FIRST_PROPERTY_ARRAY_TYPE: InstanceType = 277;
pub const PROPERTY_ARRAY_TYPE: InstanceType = 277;
pub const LAST_PROPERTY_ARRAY_TYPE: InstanceType = 277;
pub const FIRST_PROPERTY_CELL_TYPE: InstanceType = 278;
pub const PROPERTY_CELL_TYPE: InstanceType = 278;
pub const LAST_PROPERTY_CELL_TYPE: InstanceType = 278;
pub const FIRST_SCOPE_INFO_TYPE: InstanceType = 279;
pub const SCOPE_INFO_TYPE: InstanceType = 279;
pub const LAST_SCOPE_INFO_TYPE: InstanceType = 279;
pub const FIRST_SCRIPT_CONTEXT_TABLE_TYPE: InstanceType = 280;
pub const SCRIPT_CONTEXT_TABLE_TYPE: InstanceType = 280;
pub const LAST_SCRIPT_CONTEXT_TABLE_TYPE: InstanceType = 280;
pub const FIRST_SHARED_FUNCTION_INFO_TYPE: InstanceType = 281;
pub const SHARED_FUNCTION_INFO_TYPE: InstanceType = 281;
pub const LAST_SHARED_FUNCTION_INFO_TYPE: InstanceType = 281;
pub const FIRST_SORT_STATE_TYPE: InstanceType = 282;
pub const SORT_STATE_TYPE: InstanceType = 282;
pub const LAST_SORT_STATE_TYPE: InstanceType = 282;
pub const FIRST_SWISS_NAME_DICTIONARY_TYPE: InstanceType = 283;
pub const SWISS_NAME_DICTIONARY_TYPE: InstanceType = 283;
pub const LAST_SWISS_NAME_DICTIONARY_TYPE: InstanceType = 283;
pub const FIRST_UNINITIALIZED_HEAP_NUMBER_TYPE: InstanceType = 284;
pub const UNINITIALIZED_HEAP_NUMBER_TYPE: InstanceType = 284;
pub const LAST_UNINITIALIZED_HEAP_NUMBER_TYPE: InstanceType = 284;
pub const FIRST_WASM_CONTINUATION_OBJECT_TYPE: InstanceType = 285;
pub const WASM_CONTINUATION_OBJECT_TYPE: InstanceType = 285;
pub const LAST_WASM_CONTINUATION_OBJECT_TYPE: InstanceType = 285;
pub const FIRST_WASM_FAST_API_CALL_DATA_TYPE: InstanceType = 286;
pub const WASM_FAST_API_CALL_DATA_TYPE: InstanceType = 286;
pub const LAST_WASM_FAST_API_CALL_DATA_TYPE: InstanceType = 286;
pub const FIRST_WASM_FUNC_REF_TYPE: InstanceType = 287;
pub const WASM_FUNC_REF_TYPE: InstanceType = 287;
pub const LAST_WASM_FUNC_REF_TYPE: InstanceType = 287;
pub const FIRST_WASM_NULL_TYPE: InstanceType = 288;
pub const WASM_NULL_TYPE: InstanceType = 288;
pub const LAST_WASM_NULL_TYPE: InstanceType = 288;
pub const FIRST_WASM_RESUME_DATA_TYPE: InstanceType = 289;
pub const WASM_RESUME_DATA_TYPE: InstanceType = 289;
pub const LAST_WASM_RESUME_DATA_TYPE: InstanceType = 289;
pub const FIRST_WASM_STACK_OBJECT_TYPE: InstanceType = 290;
pub const WASM_STACK_OBJECT_TYPE: InstanceType = 290;
pub const LAST_WASM_STACK_OBJECT_TYPE: InstanceType = 290;
pub const FIRST_WASM_STRING_VIEW_ITER_TYPE: InstanceType = 291;
pub const WASM_STRING_VIEW_ITER_TYPE: InstanceType = 291;
pub const LAST_WASM_STRING_VIEW_ITER_TYPE: InstanceType = 291;
pub const FIRST_WASM_TYPE_INFO_TYPE: InstanceType = 292;
pub const WASM_TYPE_INFO_TYPE: InstanceType = 292;
pub const LAST_WASM_TYPE_INFO_TYPE: InstanceType = 292;
pub const FIRST_WEAK_ARRAY_LIST_TYPE: InstanceType = 293;
pub const WEAK_ARRAY_LIST_TYPE: InstanceType = 293;
pub const LAST_WEAK_ARRAY_LIST_TYPE: InstanceType = 293;
pub const FIRST_WEAK_CELL_TYPE: InstanceType = 294;
pub const WEAK_CELL_TYPE: InstanceType = 294;
pub const LAST_WEAK_CELL_TYPE: InstanceType = 294;
pub const FIRST_JS_RECEIVER_TYPE: InstanceType = 295;
pub const FIRST_WASM_OBJECT_TYPE: InstanceType = 295;
pub const FIRST_WASM_ARRAY_TYPE: InstanceType = 295;
pub const WASM_ARRAY_TYPE: InstanceType = 295;
pub const LAST_WASM_ARRAY_TYPE: InstanceType = 295;
pub const FIRST_WASM_STRUCT_TYPE: InstanceType = 296;
pub const WASM_STRUCT_TYPE: InstanceType = 296;
pub const LAST_WASM_STRUCT_TYPE: InstanceType = 296;
pub const LAST_WASM_OBJECT_TYPE: InstanceType = 296;
pub const FIRST_JS_PROXY_TYPE: InstanceType = 297;
pub const JS_PROXY_TYPE: InstanceType = 297;
pub const LAST_JS_PROXY_TYPE: InstanceType = 297;
pub const FIRST_JS_OBJECT_TYPE: InstanceType = 298;
pub const JS_OBJECT_TYPE: InstanceType = 1057;
pub const FIRST_JS_CUSTOM_ELEMENTS_OBJECT_TYPE: InstanceType = 298;
pub const FIRST_JS_SPECIAL_OBJECT_TYPE: InstanceType = 298;
pub const FIRST_JS_MODULE_NAMESPACE_TYPE: InstanceType = 298;
pub const JS_MODULE_NAMESPACE_TYPE: InstanceType = 298;
pub const FIRST_JS_DEFERRED_MODULE_NAMESPACE_TYPE: InstanceType = 299;
pub const JS_DEFERRED_MODULE_NAMESPACE_TYPE: InstanceType = 299;
pub const LAST_JS_DEFERRED_MODULE_NAMESPACE_TYPE: InstanceType = 299;
pub const LAST_JS_MODULE_NAMESPACE_TYPE: InstanceType = 299;
pub const FIRST_JS_GLOBAL_OBJECT_TYPE: InstanceType = 300;
pub const JS_GLOBAL_OBJECT_TYPE: InstanceType = 300;
pub const LAST_JS_GLOBAL_OBJECT_TYPE: InstanceType = 300;
pub const FIRST_JS_GLOBAL_PROXY_TYPE: InstanceType = 301;
pub const JS_GLOBAL_PROXY_TYPE: InstanceType = 301;
pub const LAST_JS_GLOBAL_PROXY_TYPE: InstanceType = 301;
pub const FIRST_JS_SPECIAL_API_OBJECT_TYPE: InstanceType = 1040;
pub const JS_SPECIAL_API_OBJECT_TYPE: InstanceType = 1040;
pub const LAST_JS_SPECIAL_API_OBJECT_TYPE: InstanceType = 1040;
pub const LAST_JS_SPECIAL_OBJECT_TYPE: InstanceType = 1040;
pub const FIRST_JS_PRIMITIVE_WRAPPER_TYPE: InstanceType = 1041;
pub const JS_PRIMITIVE_WRAPPER_TYPE: InstanceType = 1041;
pub const LAST_JS_PRIMITIVE_WRAPPER_TYPE: InstanceType = 1041;
pub const LAST_JS_CUSTOM_ELEMENTS_OBJECT_TYPE: InstanceType = 1041;
pub const FIRST_JS_APIOBJECT_WITH_EMBEDDER_SLOTS_TYPE: InstanceType = 1058;
pub const FIRST_JS_API_OBJECT_TYPE: InstanceType = 1058;
pub const JS_API_OBJECT_TYPE: InstanceType = 1058;
pub const FIRST_JS_LAST_DUMMY_API_OBJECT_TYPE: InstanceType = 2058;
pub const JS_LAST_DUMMY_API_OBJECT_TYPE: InstanceType = 2058;
pub const LAST_JS_LAST_DUMMY_API_OBJECT_TYPE: InstanceType = 2058;
pub const LAST_JS_API_OBJECT_TYPE: InstanceType = 2058;
pub const FIRST_JS_ARRAY_BUFFER_VIEW_TYPE: InstanceType = 2059;
pub const FIRST_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_TYPE: InstanceType = 2059;
pub const FIRST_JS_DATA_VIEW_TYPE: InstanceType = 2059;
pub const JS_DATA_VIEW_TYPE: InstanceType = 2059;
pub const LAST_JS_DATA_VIEW_TYPE: InstanceType = 2059;
pub const FIRST_JS_RAB_GSAB_DATA_VIEW_TYPE: InstanceType = 2060;
pub const JS_RAB_GSAB_DATA_VIEW_TYPE: InstanceType = 2060;
pub const LAST_JS_RAB_GSAB_DATA_VIEW_TYPE: InstanceType = 2060;
pub const LAST_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_TYPE: InstanceType = 2060;
pub const FIRST_JS_TYPED_ARRAY_TYPE: InstanceType = 2061;
pub const JS_TYPED_ARRAY_TYPE: InstanceType = 2061;
pub const FIRST_JS_DETACHED_TYPED_ARRAY_TYPE: InstanceType = 2062;
pub const JS_DETACHED_TYPED_ARRAY_TYPE: InstanceType = 2062;
pub const LAST_JS_DETACHED_TYPED_ARRAY_TYPE: InstanceType = 2062;
pub const LAST_JS_TYPED_ARRAY_TYPE: InstanceType = 2062;
pub const LAST_JS_ARRAY_BUFFER_VIEW_TYPE: InstanceType = 2062;
pub const FIRST_JS_ARRAY_BUFFER_TYPE: InstanceType = 2063;
pub const JS_ARRAY_BUFFER_TYPE: InstanceType = 2063;
pub const LAST_JS_ARRAY_BUFFER_TYPE: InstanceType = 2063;
pub const LAST_JS_APIOBJECT_WITH_EMBEDDER_SLOTS_TYPE: InstanceType = 2063;
pub const FIRST_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_TYPE: InstanceType = 2064;
pub const FIRST_JS_FUNCTION_TYPE: InstanceType = 2064;
pub const FIRST_JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE: InstanceType = 2064;
pub const JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE: InstanceType = 2064;
pub const LAST_JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE: InstanceType = 2064;
pub const FIRST_JS_FUNCTION_WITH_PROTOTYPE_TYPE: InstanceType = 2065;
pub const JS_FUNCTION_WITH_PROTOTYPE_TYPE: InstanceType = 2065;
pub const FIRST_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2066;
pub const FIRST_BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2066;
pub const BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2066;
pub const LAST_BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2066;
pub const FIRST_BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2067;
pub const BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2067;
pub const LAST_BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2067;
pub const FIRST_FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2068;
pub const FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2068;
pub const LAST_FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2068;
pub const FIRST_FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2069;
pub const FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2069;
pub const LAST_FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2069;
pub const FIRST_FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2070;
pub const FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2070;
pub const LAST_FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2070;
pub const FIRST_INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2071;
pub const INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2071;
pub const LAST_INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2071;
pub const FIRST_INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2072;
pub const INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2072;
pub const LAST_INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2072;
pub const FIRST_INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2073;
pub const INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2073;
pub const LAST_INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2073;
pub const FIRST_UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2074;
pub const UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2074;
pub const LAST_UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2074;
pub const FIRST_UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2075;
pub const UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2075;
pub const LAST_UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2075;
pub const FIRST_UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2076;
pub const UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2076;
pub const LAST_UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2076;
pub const FIRST_UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2077;
pub const UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2077;
pub const LAST_UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2077;
pub const LAST_TYPED_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2077;
pub const FIRST_JS_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2078;
pub const JS_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2078;
pub const LAST_JS_ARRAY_CONSTRUCTOR_TYPE: InstanceType = 2078;
pub const FIRST_JS_PROMISE_CONSTRUCTOR_TYPE: InstanceType = 2079;
pub const JS_PROMISE_CONSTRUCTOR_TYPE: InstanceType = 2079;
pub const LAST_JS_PROMISE_CONSTRUCTOR_TYPE: InstanceType = 2079;
pub const FIRST_JS_REG_EXP_CONSTRUCTOR_TYPE: InstanceType = 2080;
pub const JS_REG_EXP_CONSTRUCTOR_TYPE: InstanceType = 2080;
pub const LAST_JS_REG_EXP_CONSTRUCTOR_TYPE: InstanceType = 2080;
pub const FIRST_JS_CLASS_CONSTRUCTOR_TYPE: InstanceType = 2081;
pub const JS_CLASS_CONSTRUCTOR_TYPE: InstanceType = 2081;
pub const LAST_JS_CLASS_CONSTRUCTOR_TYPE: InstanceType = 2081;
pub const LAST_JS_FUNCTION_WITH_PROTOTYPE_TYPE: InstanceType = 2081;
pub const LAST_JS_FUNCTION_TYPE: InstanceType = 2081;
pub const FIRST_JS_BOUND_FUNCTION_TYPE: InstanceType = 2082;
pub const JS_BOUND_FUNCTION_TYPE: InstanceType = 2082;
pub const LAST_JS_BOUND_FUNCTION_TYPE: InstanceType = 2082;
pub const FIRST_JS_WRAPPED_FUNCTION_TYPE: InstanceType = 2083;
pub const JS_WRAPPED_FUNCTION_TYPE: InstanceType = 2083;
pub const LAST_JS_WRAPPED_FUNCTION_TYPE: InstanceType = 2083;
pub const LAST_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_TYPE: InstanceType = 2083;
pub const FIRST_JS_INTERNAL_PROTOTYPE_BASE_TYPE: InstanceType = 2084;
pub const FIRST_JS_ARRAY_ITERATOR_PROTOTYPE_TYPE: InstanceType = 2084;
pub const JS_ARRAY_ITERATOR_PROTOTYPE_TYPE: InstanceType = 2084;
pub const LAST_JS_ARRAY_ITERATOR_PROTOTYPE_TYPE: InstanceType = 2084;
pub const FIRST_JS_ITERATOR_PROTOTYPE_TYPE: InstanceType = 2085;
pub const JS_ITERATOR_PROTOTYPE_TYPE: InstanceType = 2085;
pub const LAST_JS_ITERATOR_PROTOTYPE_TYPE: InstanceType = 2085;
pub const FIRST_JS_MAP_ITERATOR_PROTOTYPE_TYPE: InstanceType = 2086;
pub const JS_MAP_ITERATOR_PROTOTYPE_TYPE: InstanceType = 2086;
pub const LAST_JS_MAP_ITERATOR_PROTOTYPE_TYPE: InstanceType = 2086;
pub const FIRST_JS_OBJECT_PROTOTYPE_TYPE: InstanceType = 2087;
pub const JS_OBJECT_PROTOTYPE_TYPE: InstanceType = 2087;
pub const LAST_JS_OBJECT_PROTOTYPE_TYPE: InstanceType = 2087;
pub const FIRST_JS_PROMISE_PROTOTYPE_TYPE: InstanceType = 2088;
pub const JS_PROMISE_PROTOTYPE_TYPE: InstanceType = 2088;
pub const LAST_JS_PROMISE_PROTOTYPE_TYPE: InstanceType = 2088;
pub const FIRST_JS_REG_EXP_PROTOTYPE_TYPE: InstanceType = 2089;
pub const JS_REG_EXP_PROTOTYPE_TYPE: InstanceType = 2089;
pub const LAST_JS_REG_EXP_PROTOTYPE_TYPE: InstanceType = 2089;
pub const FIRST_JS_SET_ITERATOR_PROTOTYPE_TYPE: InstanceType = 2090;
pub const JS_SET_ITERATOR_PROTOTYPE_TYPE: InstanceType = 2090;
pub const LAST_JS_SET_ITERATOR_PROTOTYPE_TYPE: InstanceType = 2090;
pub const FIRST_JS_SET_PROTOTYPE_TYPE: InstanceType = 2091;
pub const JS_SET_PROTOTYPE_TYPE: InstanceType = 2091;
pub const LAST_JS_SET_PROTOTYPE_TYPE: InstanceType = 2091;
pub const FIRST_JS_STRING_ITERATOR_PROTOTYPE_TYPE: InstanceType = 2092;
pub const JS_STRING_ITERATOR_PROTOTYPE_TYPE: InstanceType = 2092;
pub const LAST_JS_STRING_ITERATOR_PROTOTYPE_TYPE: InstanceType = 2092;
pub const FIRST_JS_TYPED_ARRAY_PROTOTYPE_TYPE: InstanceType = 2093;
pub const JS_TYPED_ARRAY_PROTOTYPE_TYPE: InstanceType = 2093;
pub const LAST_JS_TYPED_ARRAY_PROTOTYPE_TYPE: InstanceType = 2093;
pub const LAST_JS_INTERNAL_PROTOTYPE_BASE_TYPE: InstanceType = 2093;
pub const FIRST_JS_ITERATOR_HELPER_TYPE: InstanceType = 2094;
pub const FIRST_JS_ITERATOR_HELPER_SIMPLE_TYPE: InstanceType = 2094;
pub const FIRST_JS_ITERATOR_CONCAT_HELPER_TYPE: InstanceType = 2094;
pub const JS_ITERATOR_CONCAT_HELPER_TYPE: InstanceType = 2094;
pub const LAST_JS_ITERATOR_CONCAT_HELPER_TYPE: InstanceType = 2094;
pub const FIRST_JS_ITERATOR_DROP_HELPER_TYPE: InstanceType = 2095;
pub const JS_ITERATOR_DROP_HELPER_TYPE: InstanceType = 2095;
pub const LAST_JS_ITERATOR_DROP_HELPER_TYPE: InstanceType = 2095;
pub const FIRST_JS_ITERATOR_FILTER_HELPER_TYPE: InstanceType = 2096;
pub const JS_ITERATOR_FILTER_HELPER_TYPE: InstanceType = 2096;
pub const LAST_JS_ITERATOR_FILTER_HELPER_TYPE: InstanceType = 2096;
pub const FIRST_JS_ITERATOR_FLAT_MAP_HELPER_TYPE: InstanceType = 2097;
pub const JS_ITERATOR_FLAT_MAP_HELPER_TYPE: InstanceType = 2097;
pub const LAST_JS_ITERATOR_FLAT_MAP_HELPER_TYPE: InstanceType = 2097;
pub const FIRST_JS_ITERATOR_MAP_HELPER_TYPE: InstanceType = 2098;
pub const JS_ITERATOR_MAP_HELPER_TYPE: InstanceType = 2098;
pub const LAST_JS_ITERATOR_MAP_HELPER_TYPE: InstanceType = 2098;
pub const FIRST_JS_ITERATOR_TAKE_HELPER_TYPE: InstanceType = 2099;
pub const JS_ITERATOR_TAKE_HELPER_TYPE: InstanceType = 2099;
pub const LAST_JS_ITERATOR_TAKE_HELPER_TYPE: InstanceType = 2099;
pub const LAST_JS_ITERATOR_HELPER_SIMPLE_TYPE: InstanceType = 2099;
pub const FIRST_JS_ITERATOR_ZIP_HELPER_TYPE: InstanceType = 2100;
pub const JS_ITERATOR_ZIP_HELPER_TYPE: InstanceType = 2100;
pub const FIRST_JS_ITERATOR_ZIP_KEYED_HELPER_TYPE: InstanceType = 2101;
pub const JS_ITERATOR_ZIP_KEYED_HELPER_TYPE: InstanceType = 2101;
pub const LAST_JS_ITERATOR_ZIP_KEYED_HELPER_TYPE: InstanceType = 2101;
pub const LAST_JS_ITERATOR_ZIP_HELPER_TYPE: InstanceType = 2101;
pub const LAST_JS_ITERATOR_HELPER_TYPE: InstanceType = 2101;
pub const FIRST_JS_COLLECTION_ITERATOR_TYPE: InstanceType = 2102;
pub const FIRST_JS_MAP_ITERATOR_TYPE: InstanceType = 2102;
pub const FIRST_JS_MAP_KEY_ITERATOR_TYPE: InstanceType = 2102;
pub const JS_MAP_KEY_ITERATOR_TYPE: InstanceType = 2102;
pub const LAST_JS_MAP_KEY_ITERATOR_TYPE: InstanceType = 2102;
pub const FIRST_JS_MAP_KEY_VALUE_ITERATOR_TYPE: InstanceType = 2103;
pub const JS_MAP_KEY_VALUE_ITERATOR_TYPE: InstanceType = 2103;
pub const LAST_JS_MAP_KEY_VALUE_ITERATOR_TYPE: InstanceType = 2103;
pub const FIRST_JS_MAP_VALUE_ITERATOR_TYPE: InstanceType = 2104;
pub const JS_MAP_VALUE_ITERATOR_TYPE: InstanceType = 2104;
pub const LAST_JS_MAP_VALUE_ITERATOR_TYPE: InstanceType = 2104;
pub const LAST_JS_MAP_ITERATOR_TYPE: InstanceType = 2104;
pub const FIRST_JS_SET_ITERATOR_TYPE: InstanceType = 2105;
pub const FIRST_JS_SET_KEY_VALUE_ITERATOR_TYPE: InstanceType = 2105;
pub const JS_SET_KEY_VALUE_ITERATOR_TYPE: InstanceType = 2105;
pub const LAST_JS_SET_KEY_VALUE_ITERATOR_TYPE: InstanceType = 2105;
pub const FIRST_JS_SET_VALUE_ITERATOR_TYPE: InstanceType = 2106;
pub const JS_SET_VALUE_ITERATOR_TYPE: InstanceType = 2106;
pub const LAST_JS_SET_VALUE_ITERATOR_TYPE: InstanceType = 2106;
pub const LAST_JS_SET_ITERATOR_TYPE: InstanceType = 2106;
pub const LAST_JS_COLLECTION_ITERATOR_TYPE: InstanceType = 2106;
pub const FIRST_JS_DISPOSABLE_STACK_BASE_TYPE: InstanceType = 2107;
pub const JS_DISPOSABLE_STACK_BASE_TYPE: InstanceType = 2107;
pub const FIRST_JS_ASYNC_DISPOSABLE_STACK_TYPE: InstanceType = 2108;
pub const JS_ASYNC_DISPOSABLE_STACK_TYPE: InstanceType = 2108;
pub const LAST_JS_ASYNC_DISPOSABLE_STACK_TYPE: InstanceType = 2108;
pub const FIRST_JS_SYNC_DISPOSABLE_STACK_TYPE: InstanceType = 2109;
pub const JS_SYNC_DISPOSABLE_STACK_TYPE: InstanceType = 2109;
pub const LAST_JS_SYNC_DISPOSABLE_STACK_TYPE: InstanceType = 2109;
pub const LAST_JS_DISPOSABLE_STACK_BASE_TYPE: InstanceType = 2109;
pub const FIRST_JS_GENERATOR_OBJECT_TYPE: InstanceType = 2110;
pub const JS_GENERATOR_OBJECT_TYPE: InstanceType = 2110;
pub const FIRST_JS_ASYNC_FUNCTION_OBJECT_TYPE: InstanceType = 2111;
pub const JS_ASYNC_FUNCTION_OBJECT_TYPE: InstanceType = 2111;
pub const LAST_JS_ASYNC_FUNCTION_OBJECT_TYPE: InstanceType = 2111;
pub const FIRST_JS_ASYNC_GENERATOR_OBJECT_TYPE: InstanceType = 2112;
pub const JS_ASYNC_GENERATOR_OBJECT_TYPE: InstanceType = 2112;
pub const LAST_JS_ASYNC_GENERATOR_OBJECT_TYPE: InstanceType = 2112;
pub const LAST_JS_GENERATOR_OBJECT_TYPE: InstanceType = 2112;
pub const FIRST_JS_COLLECTION_TYPE: InstanceType = 2113;
pub const FIRST_JS_MAP_TYPE: InstanceType = 2113;
pub const JS_MAP_TYPE: InstanceType = 2113;
pub const LAST_JS_MAP_TYPE: InstanceType = 2113;
pub const FIRST_JS_SET_TYPE: InstanceType = 2114;
pub const JS_SET_TYPE: InstanceType = 2114;
pub const LAST_JS_SET_TYPE: InstanceType = 2114;
pub const LAST_JS_COLLECTION_TYPE: InstanceType = 2114;
pub const FIRST_JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE: InstanceType = 2115;
pub const JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE: InstanceType = 2115;
pub const FIRST_JS_PROMISE_TYPE: InstanceType = 2116;
pub const JS_PROMISE_TYPE: InstanceType = 2116;
pub const LAST_JS_PROMISE_TYPE: InstanceType = 2116;
pub const LAST_JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE: InstanceType = 2116;
pub const FIRST_JS_WEAK_COLLECTION_TYPE: InstanceType = 2117;
pub const FIRST_JS_WEAK_MAP_TYPE: InstanceType = 2117;
pub const JS_WEAK_MAP_TYPE: InstanceType = 2117;
pub const LAST_JS_WEAK_MAP_TYPE: InstanceType = 2117;
pub const FIRST_JS_WEAK_SET_TYPE: InstanceType = 2118;
pub const JS_WEAK_SET_TYPE: InstanceType = 2118;
pub const LAST_JS_WEAK_SET_TYPE: InstanceType = 2118;
pub const LAST_JS_WEAK_COLLECTION_TYPE: InstanceType = 2118;
pub const FIRST_JS_ARGUMENTS_OBJECT_TYPE: InstanceType = 2119;
pub const JS_ARGUMENTS_OBJECT_TYPE: InstanceType = 2119;
pub const LAST_JS_ARGUMENTS_OBJECT_TYPE: InstanceType = 2119;
pub const FIRST_JS_ARRAY_TYPE: InstanceType = 2120;
pub const JS_ARRAY_TYPE: InstanceType = 2120;
pub const LAST_JS_ARRAY_TYPE: InstanceType = 2120;
pub const FIRST_JS_ARRAY_ITERATOR_TYPE: InstanceType = 2121;
pub const JS_ARRAY_ITERATOR_TYPE: InstanceType = 2121;
pub const LAST_JS_ARRAY_ITERATOR_TYPE: InstanceType = 2121;
pub const FIRST_JS_ASYNC_FROM_SYNC_ITERATOR_TYPE: InstanceType = 2122;
pub const JS_ASYNC_FROM_SYNC_ITERATOR_TYPE: InstanceType = 2122;
pub const LAST_JS_ASYNC_FROM_SYNC_ITERATOR_TYPE: InstanceType = 2122;
pub const FIRST_JS_COLLATOR_TYPE: InstanceType = 2123;
pub const JS_COLLATOR_TYPE: InstanceType = 2123;
pub const LAST_JS_COLLATOR_TYPE: InstanceType = 2123;
pub const FIRST_JS_CONTEXT_EXTENSION_OBJECT_TYPE: InstanceType = 2124;
pub const JS_CONTEXT_EXTENSION_OBJECT_TYPE: InstanceType = 2124;
pub const LAST_JS_CONTEXT_EXTENSION_OBJECT_TYPE: InstanceType = 2124;
pub const FIRST_JS_DATE_TYPE: InstanceType = 2125;
pub const JS_DATE_TYPE: InstanceType = 2125;
pub const LAST_JS_DATE_TYPE: InstanceType = 2125;
pub const FIRST_JS_DATE_TIME_FORMAT_TYPE: InstanceType = 2126;
pub const JS_DATE_TIME_FORMAT_TYPE: InstanceType = 2126;
pub const LAST_JS_DATE_TIME_FORMAT_TYPE: InstanceType = 2126;
pub const FIRST_JS_DISPLAY_NAMES_TYPE: InstanceType = 2127;
pub const JS_DISPLAY_NAMES_TYPE: InstanceType = 2127;
pub const LAST_JS_DISPLAY_NAMES_TYPE: InstanceType = 2127;
pub const FIRST_JS_DURATION_FORMAT_TYPE: InstanceType = 2128;
pub const JS_DURATION_FORMAT_TYPE: InstanceType = 2128;
pub const LAST_JS_DURATION_FORMAT_TYPE: InstanceType = 2128;
pub const FIRST_JS_ERROR_TYPE: InstanceType = 2129;
pub const JS_ERROR_TYPE: InstanceType = 2129;
pub const LAST_JS_ERROR_TYPE: InstanceType = 2129;
pub const FIRST_JS_EXTERNAL_OBJECT_TYPE: InstanceType = 2130;
pub const JS_EXTERNAL_OBJECT_TYPE: InstanceType = 2130;
pub const LAST_JS_EXTERNAL_OBJECT_TYPE: InstanceType = 2130;
pub const FIRST_JS_FINALIZATION_REGISTRY_TYPE: InstanceType = 2131;
pub const JS_FINALIZATION_REGISTRY_TYPE: InstanceType = 2131;
pub const LAST_JS_FINALIZATION_REGISTRY_TYPE: InstanceType = 2131;
pub const FIRST_JS_LIST_FORMAT_TYPE: InstanceType = 2132;
pub const JS_LIST_FORMAT_TYPE: InstanceType = 2132;
pub const LAST_JS_LIST_FORMAT_TYPE: InstanceType = 2132;
pub const FIRST_JS_LOCALE_TYPE: InstanceType = 2133;
pub const JS_LOCALE_TYPE: InstanceType = 2133;
pub const LAST_JS_LOCALE_TYPE: InstanceType = 2133;
pub const FIRST_JS_MESSAGE_OBJECT_TYPE: InstanceType = 2134;
pub const JS_MESSAGE_OBJECT_TYPE: InstanceType = 2134;
pub const LAST_JS_MESSAGE_OBJECT_TYPE: InstanceType = 2134;
pub const FIRST_JS_NUMBER_FORMAT_TYPE: InstanceType = 2135;
pub const JS_NUMBER_FORMAT_TYPE: InstanceType = 2135;
pub const LAST_JS_NUMBER_FORMAT_TYPE: InstanceType = 2135;
pub const FIRST_JS_PLURAL_RULES_TYPE: InstanceType = 2136;
pub const JS_PLURAL_RULES_TYPE: InstanceType = 2136;
pub const LAST_JS_PLURAL_RULES_TYPE: InstanceType = 2136;
pub const FIRST_JS_RAW_JSON_TYPE: InstanceType = 2137;
pub const JS_RAW_JSON_TYPE: InstanceType = 2137;
pub const LAST_JS_RAW_JSON_TYPE: InstanceType = 2137;
pub const FIRST_JS_REG_EXP_TYPE: InstanceType = 2138;
pub const JS_REG_EXP_TYPE: InstanceType = 2138;
pub const LAST_JS_REG_EXP_TYPE: InstanceType = 2138;
pub const FIRST_JS_REG_EXP_STRING_ITERATOR_TYPE: InstanceType = 2139;
pub const JS_REG_EXP_STRING_ITERATOR_TYPE: InstanceType = 2139;
pub const LAST_JS_REG_EXP_STRING_ITERATOR_TYPE: InstanceType = 2139;
pub const FIRST_JS_RELATIVE_TIME_FORMAT_TYPE: InstanceType = 2140;
pub const JS_RELATIVE_TIME_FORMAT_TYPE: InstanceType = 2140;
pub const LAST_JS_RELATIVE_TIME_FORMAT_TYPE: InstanceType = 2140;
pub const FIRST_JS_SEGMENT_ITERATOR_TYPE: InstanceType = 2141;
pub const JS_SEGMENT_ITERATOR_TYPE: InstanceType = 2141;
pub const LAST_JS_SEGMENT_ITERATOR_TYPE: InstanceType = 2141;
pub const FIRST_JS_SEGMENTER_TYPE: InstanceType = 2142;
pub const JS_SEGMENTER_TYPE: InstanceType = 2142;
pub const LAST_JS_SEGMENTER_TYPE: InstanceType = 2142;
pub const FIRST_JS_SEGMENTS_TYPE: InstanceType = 2143;
pub const JS_SEGMENTS_TYPE: InstanceType = 2143;
pub const LAST_JS_SEGMENTS_TYPE: InstanceType = 2143;
pub const FIRST_JS_SHADOW_REALM_TYPE: InstanceType = 2144;
pub const JS_SHADOW_REALM_TYPE: InstanceType = 2144;
pub const LAST_JS_SHADOW_REALM_TYPE: InstanceType = 2144;
pub const FIRST_JS_STRING_ITERATOR_TYPE: InstanceType = 2145;
pub const JS_STRING_ITERATOR_TYPE: InstanceType = 2145;
pub const LAST_JS_STRING_ITERATOR_TYPE: InstanceType = 2145;
pub const FIRST_JS_TEMPORAL_DURATION_TYPE: InstanceType = 2146;
pub const JS_TEMPORAL_DURATION_TYPE: InstanceType = 2146;
pub const LAST_JS_TEMPORAL_DURATION_TYPE: InstanceType = 2146;
pub const FIRST_JS_TEMPORAL_INSTANT_TYPE: InstanceType = 2147;
pub const JS_TEMPORAL_INSTANT_TYPE: InstanceType = 2147;
pub const LAST_JS_TEMPORAL_INSTANT_TYPE: InstanceType = 2147;
pub const FIRST_JS_TEMPORAL_PLAIN_DATE_TYPE: InstanceType = 2148;
pub const JS_TEMPORAL_PLAIN_DATE_TYPE: InstanceType = 2148;
pub const LAST_JS_TEMPORAL_PLAIN_DATE_TYPE: InstanceType = 2148;
pub const FIRST_JS_TEMPORAL_PLAIN_DATE_TIME_TYPE: InstanceType = 2149;
pub const JS_TEMPORAL_PLAIN_DATE_TIME_TYPE: InstanceType = 2149;
pub const LAST_JS_TEMPORAL_PLAIN_DATE_TIME_TYPE: InstanceType = 2149;
pub const FIRST_JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE: InstanceType = 2150;
pub const JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE: InstanceType = 2150;
pub const LAST_JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE: InstanceType = 2150;
pub const FIRST_JS_TEMPORAL_PLAIN_TIME_TYPE: InstanceType = 2151;
pub const JS_TEMPORAL_PLAIN_TIME_TYPE: InstanceType = 2151;
pub const LAST_JS_TEMPORAL_PLAIN_TIME_TYPE: InstanceType = 2151;
pub const FIRST_JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE: InstanceType = 2152;
pub const JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE: InstanceType = 2152;
pub const LAST_JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE: InstanceType = 2152;
pub const FIRST_JS_TEMPORAL_ZONED_DATE_TIME_TYPE: InstanceType = 2153;
pub const JS_TEMPORAL_ZONED_DATE_TIME_TYPE: InstanceType = 2153;
pub const LAST_JS_TEMPORAL_ZONED_DATE_TIME_TYPE: InstanceType = 2153;
pub const FIRST_JS_V8_BREAK_ITERATOR_TYPE: InstanceType = 2154;
pub const JS_V8_BREAK_ITERATOR_TYPE: InstanceType = 2154;
pub const LAST_JS_V8_BREAK_ITERATOR_TYPE: InstanceType = 2154;
pub const FIRST_JS_VALID_ITERATOR_WRAPPER_TYPE: InstanceType = 2155;
pub const JS_VALID_ITERATOR_WRAPPER_TYPE: InstanceType = 2155;
pub const LAST_JS_VALID_ITERATOR_WRAPPER_TYPE: InstanceType = 2155;
pub const FIRST_JS_WEAK_REF_TYPE: InstanceType = 2156;
pub const JS_WEAK_REF_TYPE: InstanceType = 2156;
pub const LAST_JS_WEAK_REF_TYPE: InstanceType = 2156;
pub const FIRST_WASM_CUSTOM_MAP_WRAPPER_TYPE: InstanceType = 2157;
pub const WASM_CUSTOM_MAP_WRAPPER_TYPE: InstanceType = 2157;
pub const LAST_WASM_CUSTOM_MAP_WRAPPER_TYPE: InstanceType = 2157;
pub const FIRST_WASM_EXCEPTION_PACKAGE_TYPE: InstanceType = 2158;
pub const WASM_EXCEPTION_PACKAGE_TYPE: InstanceType = 2158;
pub const LAST_WASM_EXCEPTION_PACKAGE_TYPE: InstanceType = 2158;
pub const FIRST_WASM_GLOBAL_OBJECT_TYPE: InstanceType = 2159;
pub const WASM_GLOBAL_OBJECT_TYPE: InstanceType = 2159;
pub const LAST_WASM_GLOBAL_OBJECT_TYPE: InstanceType = 2159;
pub const FIRST_WASM_INSTANCE_OBJECT_TYPE: InstanceType = 2160;
pub const WASM_INSTANCE_OBJECT_TYPE: InstanceType = 2160;
pub const LAST_WASM_INSTANCE_OBJECT_TYPE: InstanceType = 2160;
pub const FIRST_WASM_MEMORY_OBJECT_TYPE: InstanceType = 2161;
pub const WASM_MEMORY_OBJECT_TYPE: InstanceType = 2161;
pub const LAST_WASM_MEMORY_OBJECT_TYPE: InstanceType = 2161;
pub const FIRST_WASM_MODULE_OBJECT_TYPE: InstanceType = 2162;
pub const WASM_MODULE_OBJECT_TYPE: InstanceType = 2162;
pub const LAST_WASM_MODULE_OBJECT_TYPE: InstanceType = 2162;
pub const FIRST_WASM_SUSPENDING_OBJECT_TYPE: InstanceType = 2163;
pub const WASM_SUSPENDING_OBJECT_TYPE: InstanceType = 2163;
pub const LAST_WASM_SUSPENDING_OBJECT_TYPE: InstanceType = 2163;
pub const FIRST_WASM_TABLE_OBJECT_TYPE: InstanceType = 2164;
pub const WASM_TABLE_OBJECT_TYPE: InstanceType = 2164;
pub const LAST_WASM_TABLE_OBJECT_TYPE: InstanceType = 2164;
pub const FIRST_WASM_TAG_OBJECT_TYPE: InstanceType = 2165;
pub const WASM_TAG_OBJECT_TYPE: InstanceType = 2165;
pub const LAST_WASM_TAG_OBJECT_TYPE: InstanceType = 2165;
pub const FIRST_WASM_VALUE_OBJECT_TYPE: InstanceType = 2166;
pub const WASM_VALUE_OBJECT_TYPE: InstanceType = 2166;
pub const LAST_WASM_VALUE_OBJECT_TYPE: InstanceType = 2166;
pub const LAST_JS_OBJECT_TYPE: InstanceType = 2166;
pub const LAST_JS_RECEIVER_TYPE: InstanceType = 2166;
pub const LAST_HEAP_OBJECT_TYPE: InstanceType = 2166;
pub const FIRST_UNIQUE_NAME_TYPE: InstanceType = INTERNALIZED_TWO_BYTE_STRING_TYPE;
pub const LAST_UNIQUE_NAME_TYPE: InstanceType = SYMBOL_TYPE;
pub const FIRST_NONSTRING_TYPE: InstanceType = SYMBOL_TYPE;
pub const JS_FUNCTION_TYPE: InstanceType = JS_FUNCTION_WITH_PROTOTYPE_TYPE;
pub const FIRST_CALLABLE_JS_FUNCTION_TYPE: InstanceType = FIRST_JS_FUNCTION_TYPE;
pub const LAST_CALLABLE_JS_FUNCTION_TYPE: InstanceType = (JS_CLASS_CONSTRUCTOR_TYPE as i32 - 1) as u16;
pub const LAST_SPECIAL_RECEIVER_TYPE: InstanceType = LAST_JS_SPECIAL_OBJECT_TYPE;
pub const LAST_CUSTOM_ELEMENTS_RECEIVER: InstanceType = LAST_JS_CUSTOM_ELEMENTS_OBJECT_TYPE;
pub const FIRST_TYPE: InstanceType = FIRST_HEAP_OBJECT_TYPE;
pub const LAST_TYPE: InstanceType = LAST_HEAP_OBJECT_TYPE;
pub const BIGINT_TYPE: InstanceType = BIG_INT_BASE_TYPE;
pub const DEPENDENT_CODE_TYPE: InstanceType = WEAK_ARRAY_LIST_TYPE;

// This constant is defined outside of the InstanceType enum because the
// string instance types are sparse and there's no such string instance type.
// But it's still useful for range checks to have such a value.
pub const LAST_STRING_TYPE: InstanceType = (FIRST_NONSTRING_TYPE as i32 - 1) as InstanceType;

pub const PROPERTY_DICTIONARY_TYPE: InstanceType = NAME_DICTIONARY_TYPE;
