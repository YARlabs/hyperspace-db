// This is a generated file - do not edit.
//
// Generated from hyperspace.proto.

// @dart = 3.3

// ignore_for_file: annotate_overrides, camel_case_types, comment_references
// ignore_for_file: constant_identifier_names
// ignore_for_file: curly_braces_in_flow_control_structures
// ignore_for_file: deprecated_member_use_from_same_package, library_prefixes
// ignore_for_file: non_constant_identifier_names, prefer_relative_imports
// ignore_for_file: unused_import

import 'dart:convert' as $convert;
import 'dart:core' as $core;
import 'dart:typed_data' as $typed_data;

@$core.Deprecated('Use quantizationModeDescriptor instead')
const QuantizationMode$json = {
  '1': 'QuantizationMode',
  '2': [
    {'1': 'NONE', '2': 0},
    {'1': 'SCALAR_I8', '2': 1},
    {'1': 'BINARY', '2': 2},
    {'1': 'TERNARY', '2': 3},
  ],
};

/// Descriptor for `QuantizationMode`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List quantizationModeDescriptor = $convert.base64Decode(
    'ChBRdWFudGl6YXRpb25Nb2RlEggKBE5PTkUQABINCglTQ0FMQVJfSTgQARIKCgZCSU5BUlkQAh'
    'ILCgdURVJOQVJZEAM=');

@$core.Deprecated('Use durabilityLevelDescriptor instead')
const DurabilityLevel$json = {
  '1': 'DurabilityLevel',
  '2': [
    {'1': 'DEFAULT_LEVEL', '2': 0},
    {'1': 'ASYNC', '2': 1},
    {'1': 'BATCH', '2': 2},
    {'1': 'STRICT', '2': 3},
  ],
};

/// Descriptor for `DurabilityLevel`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List durabilityLevelDescriptor = $convert.base64Decode(
    'Cg9EdXJhYmlsaXR5TGV2ZWwSEQoNREVGQVVMVF9MRVZFTBAAEgkKBUFTWU5DEAESCQoFQkFUQ0'
    'gQAhIKCgZTVFJJQ1QQAw==');

@$core.Deprecated('Use edgeTypeDescriptor instead')
const EdgeType$json = {
  '1': 'EdgeType',
  '2': [
    {'1': 'UNKNOWN', '2': 0},
    {'1': 'SIMILARITY', '2': 1},
    {'1': 'HIERARCHY', '2': 2},
  ],
};

/// Descriptor for `EdgeType`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List edgeTypeDescriptor = $convert.base64Decode(
    'CghFZGdlVHlwZRILCgdVTktOT1dOEAASDgoKU0lNSUxBUklUWRABEg0KCUhJRVJBUkNIWRAC');

@$core.Deprecated('Use traversalModeDescriptor instead')
const TraversalMode$json = {
  '1': 'TraversalMode',
  '2': [
    {'1': 'GREEDY', '2': 0},
    {'1': 'DIFFUSIVE', '2': 1},
    {'1': 'MOMENTUM', '2': 2},
  ],
};

/// Descriptor for `TraversalMode`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List traversalModeDescriptor = $convert.base64Decode(
    'Cg1UcmF2ZXJzYWxNb2RlEgoKBkdSRUVEWRAAEg0KCURJRkZVU0lWRRABEgwKCE1PTUVOVFVNEA'
    'I=');

@$core.Deprecated('Use eventTypeDescriptor instead')
const EventType$json = {
  '1': 'EventType',
  '2': [
    {'1': 'EVENT_UNKNOWN', '2': 0},
    {'1': 'VECTOR_INSERTED', '2': 1},
    {'1': 'VECTOR_DELETED', '2': 2},
    {'1': 'TRAJECTORY_STEP', '2': 3},
  ],
};

/// Descriptor for `EventType`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List eventTypeDescriptor = $convert.base64Decode(
    'CglFdmVudFR5cGUSEQoNRVZFTlRfVU5LTk9XThAAEhMKD1ZFQ1RPUl9JTlNFUlRFRBABEhIKDl'
    'ZFQ1RPUl9ERUxFVEVEEAISEwoPVFJBSkVDVE9SWV9TVEVQEAM=');

@$core.Deprecated('Use replicationRequestDescriptor instead')
const ReplicationRequest$json = {
  '1': 'ReplicationRequest',
  '2': [
    {
      '1': 'last_logical_clock',
      '3': 1,
      '4': 1,
      '5': 4,
      '10': 'lastLogicalClock'
    },
  ],
};

/// Descriptor for `ReplicationRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List replicationRequestDescriptor = $convert.base64Decode(
    'ChJSZXBsaWNhdGlvblJlcXVlc3QSLAoSbGFzdF9sb2dpY2FsX2Nsb2NrGAEgASgEUhBsYXN0TG'
    '9naWNhbENsb2Nr');

@$core.Deprecated('Use replicationLogDescriptor instead')
const ReplicationLog$json = {
  '1': 'ReplicationLog',
  '2': [
    {'1': 'logical_clock', '3': 1, '4': 1, '5': 4, '10': 'logicalClock'},
    {'1': 'origin_node_id', '3': 2, '4': 1, '5': 9, '10': 'originNodeId'},
    {'1': 'collection', '3': 3, '4': 1, '5': 9, '10': 'collection'},
    {
      '1': 'insert',
      '3': 4,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.InsertOp',
      '9': 0,
      '10': 'insert'
    },
    {
      '1': 'create_collection',
      '3': 5,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.CreateCollectionOp',
      '9': 0,
      '10': 'createCollection'
    },
    {
      '1': 'delete_collection',
      '3': 6,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.DeleteCollectionOp',
      '9': 0,
      '10': 'deleteCollection'
    },
    {
      '1': 'delete',
      '3': 7,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.DeleteOp',
      '9': 0,
      '10': 'delete'
    },
  ],
  '8': [
    {'1': 'operation'},
  ],
};

/// Descriptor for `ReplicationLog`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List replicationLogDescriptor = $convert.base64Decode(
    'Cg5SZXBsaWNhdGlvbkxvZxIjCg1sb2dpY2FsX2Nsb2NrGAEgASgEUgxsb2dpY2FsQ2xvY2sSJA'
    'oOb3JpZ2luX25vZGVfaWQYAiABKAlSDG9yaWdpbk5vZGVJZBIeCgpjb2xsZWN0aW9uGAMgASgJ'
    'Ugpjb2xsZWN0aW9uEi4KBmluc2VydBgEIAEoCzIULmh5cGVyc3BhY2UuSW5zZXJ0T3BIAFIGaW'
    '5zZXJ0Ek0KEWNyZWF0ZV9jb2xsZWN0aW9uGAUgASgLMh4uaHlwZXJzcGFjZS5DcmVhdGVDb2xs'
    'ZWN0aW9uT3BIAFIQY3JlYXRlQ29sbGVjdGlvbhJNChFkZWxldGVfY29sbGVjdGlvbhgGIAEoCz'
    'IeLmh5cGVyc3BhY2UuRGVsZXRlQ29sbGVjdGlvbk9wSABSEGRlbGV0ZUNvbGxlY3Rpb24SLgoG'
    'ZGVsZXRlGAcgASgLMhQuaHlwZXJzcGFjZS5EZWxldGVPcEgAUgZkZWxldGVCCwoJb3BlcmF0aW'
    '9u');

@$core.Deprecated('Use insertOpDescriptor instead')
const InsertOp$json = {
  '1': 'InsertOp',
  '2': [
    {'1': 'id', '3': 1, '4': 1, '5': 13, '10': 'id'},
    {'1': 'vector', '3': 2, '4': 3, '5': 1, '10': 'vector'},
    {
      '1': 'metadata',
      '3': 3,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.InsertOp.MetadataEntry',
      '10': 'metadata'
    },
    {
      '1': 'typed_metadata',
      '3': 4,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.InsertOp.TypedMetadataEntry',
      '10': 'typedMetadata'
    },
  ],
  '3': [InsertOp_MetadataEntry$json, InsertOp_TypedMetadataEntry$json],
};

@$core.Deprecated('Use insertOpDescriptor instead')
const InsertOp_MetadataEntry$json = {
  '1': 'MetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 9, '10': 'value'},
  ],
  '7': {'7': true},
};

@$core.Deprecated('Use insertOpDescriptor instead')
const InsertOp_TypedMetadataEntry$json = {
  '1': 'TypedMetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {
      '1': 'value',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.MetadataValue',
      '10': 'value'
    },
  ],
  '7': {'7': true},
};

/// Descriptor for `InsertOp`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List insertOpDescriptor = $convert.base64Decode(
    'CghJbnNlcnRPcBIOCgJpZBgBIAEoDVICaWQSFgoGdmVjdG9yGAIgAygBUgZ2ZWN0b3ISPgoIbW'
    'V0YWRhdGEYAyADKAsyIi5oeXBlcnNwYWNlLkluc2VydE9wLk1ldGFkYXRhRW50cnlSCG1ldGFk'
    'YXRhEk4KDnR5cGVkX21ldGFkYXRhGAQgAygLMicuaHlwZXJzcGFjZS5JbnNlcnRPcC5UeXBlZE'
    '1ldGFkYXRhRW50cnlSDXR5cGVkTWV0YWRhdGEaOwoNTWV0YWRhdGFFbnRyeRIQCgNrZXkYASAB'
    'KAlSA2tleRIUCgV2YWx1ZRgCIAEoCVIFdmFsdWU6AjgBGlsKElR5cGVkTWV0YWRhdGFFbnRyeR'
    'IQCgNrZXkYASABKAlSA2tleRIvCgV2YWx1ZRgCIAEoCzIZLmh5cGVyc3BhY2UuTWV0YWRhdGFW'
    'YWx1ZVIFdmFsdWU6AjgB');

@$core.Deprecated('Use createCollectionOpDescriptor instead')
const CreateCollectionOp$json = {
  '1': 'CreateCollectionOp',
  '2': [
    {
      '1': 'schema',
      '3': 3,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.CollectionSchema',
      '9': 0,
      '10': 'schema',
      '17': true
    },
  ],
  '8': [
    {'1': '_schema'},
  ],
  '9': [
    {'1': 1, '2': 2},
    {'1': 2, '2': 3},
  ],
};

/// Descriptor for `CreateCollectionOp`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List createCollectionOpDescriptor = $convert.base64Decode(
    'ChJDcmVhdGVDb2xsZWN0aW9uT3ASOQoGc2NoZW1hGAMgASgLMhwuaHlwZXJzcGFjZS5Db2xsZW'
    'N0aW9uU2NoZW1hSABSBnNjaGVtYYgBAUIJCgdfc2NoZW1hSgQIARACSgQIAhAD');

@$core.Deprecated('Use deleteCollectionOpDescriptor instead')
const DeleteCollectionOp$json = {
  '1': 'DeleteCollectionOp',
};

/// Descriptor for `DeleteCollectionOp`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List deleteCollectionOpDescriptor =
    $convert.base64Decode('ChJEZWxldGVDb2xsZWN0aW9uT3A=');

@$core.Deprecated('Use deleteOpDescriptor instead')
const DeleteOp$json = {
  '1': 'DeleteOp',
  '2': [
    {'1': 'id', '3': 1, '4': 1, '5': 13, '10': 'id'},
  ],
};

/// Descriptor for `DeleteOp`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List deleteOpDescriptor =
    $convert.base64Decode('CghEZWxldGVPcBIOCgJpZBgBIAEoDVICaWQ=');

@$core.Deprecated('Use quantizationConfigDescriptor instead')
const QuantizationConfig$json = {
  '1': 'QuantizationConfig',
  '2': [
    {
      '1': 'mode',
      '3': 1,
      '4': 1,
      '5': 14,
      '6': '.hyperspace.QuantizationMode',
      '10': 'mode'
    },
  ],
};

/// Descriptor for `QuantizationConfig`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List quantizationConfigDescriptor = $convert.base64Decode(
    'ChJRdWFudGl6YXRpb25Db25maWcSMAoEbW9kZRgBIAEoDjIcLmh5cGVyc3BhY2UuUXVhbnRpem'
    'F0aW9uTW9kZVIEbW9kZQ==');

@$core.Deprecated('Use createCollectionRequestDescriptor instead')
const CreateCollectionRequest$json = {
  '1': 'CreateCollectionRequest',
  '2': [
    {'1': 'name', '3': 1, '4': 1, '5': 9, '10': 'name'},
    {
      '1': 'schema',
      '3': 5,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.CollectionSchema',
      '9': 0,
      '10': 'schema',
      '17': true
    },
  ],
  '8': [
    {'1': '_schema'},
  ],
  '9': [
    {'1': 2, '2': 3},
    {'1': 3, '2': 4},
    {'1': 4, '2': 5},
  ],
};

/// Descriptor for `CreateCollectionRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List createCollectionRequestDescriptor = $convert.base64Decode(
    'ChdDcmVhdGVDb2xsZWN0aW9uUmVxdWVzdBISCgRuYW1lGAEgASgJUgRuYW1lEjkKBnNjaGVtYR'
    'gFIAEoCzIcLmh5cGVyc3BhY2UuQ29sbGVjdGlvblNjaGVtYUgAUgZzY2hlbWGIAQFCCQoHX3Nj'
    'aGVtYUoECAIQA0oECAMQBEoECAQQBQ==');

@$core.Deprecated('Use vectorComponentDescriptor instead')
const VectorComponent$json = {
  '1': 'VectorComponent',
  '2': [
    {'1': 'name', '3': 1, '4': 1, '5': 9, '10': 'name'},
    {'1': 'metric', '3': 2, '4': 1, '5': 9, '10': 'metric'},
    {'1': 'full_dimension', '3': 3, '4': 1, '5': 13, '10': 'fullDimension'},
    {'1': 'weight', '3': 4, '4': 1, '5': 2, '10': 'weight'},
  ],
};

/// Descriptor for `VectorComponent`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List vectorComponentDescriptor = $convert.base64Decode(
    'Cg9WZWN0b3JDb21wb25lbnQSEgoEbmFtZRgBIAEoCVIEbmFtZRIWCgZtZXRyaWMYAiABKAlSBm'
    '1ldHJpYxIlCg5mdWxsX2RpbWVuc2lvbhgDIAEoDVINZnVsbERpbWVuc2lvbhIWCgZ3ZWlnaHQY'
    'BCABKAJSBndlaWdodA==');

@$core.Deprecated('Use mrlLayerDescriptor instead')
const MrlLayer$json = {
  '1': 'MrlLayer',
  '2': [
    {'1': 'component_name', '3': 1, '4': 1, '5': 9, '10': 'componentName'},
    {'1': 'cutoff_dimension', '3': 2, '4': 1, '5': 13, '10': 'cutoffDimension'},
    {'1': 'store_in_ram', '3': 3, '4': 1, '5': 8, '10': 'storeInRam'},
    {'1': 'rerank_top_k', '3': 4, '4': 1, '5': 13, '10': 'rerankTopK'},
  ],
};

/// Descriptor for `MrlLayer`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List mrlLayerDescriptor = $convert.base64Decode(
    'CghNcmxMYXllchIlCg5jb21wb25lbnRfbmFtZRgBIAEoCVINY29tcG9uZW50TmFtZRIpChBjdX'
    'RvZmZfZGltZW5zaW9uGAIgASgNUg9jdXRvZmZEaW1lbnNpb24SIAoMc3RvcmVfaW5fcmFtGAMg'
    'ASgIUgpzdG9yZUluUmFtEiAKDHJlcmFua190b3BfaxgEIAEoDVIKcmVyYW5rVG9wSw==');

@$core.Deprecated('Use collectionSchemaDescriptor instead')
const CollectionSchema$json = {
  '1': 'CollectionSchema',
  '2': [
    {
      '1': 'components',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.VectorComponent',
      '10': 'components'
    },
    {
      '1': 'cascade_pipeline',
      '3': 2,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.MrlLayer',
      '10': 'cascadePipeline'
    },
    {
      '1': 'encrypted',
      '3': 3,
      '4': 1,
      '5': 8,
      '9': 0,
      '10': 'encrypted',
      '17': true
    },
  ],
  '8': [
    {'1': '_encrypted'},
  ],
};

/// Descriptor for `CollectionSchema`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List collectionSchemaDescriptor = $convert.base64Decode(
    'ChBDb2xsZWN0aW9uU2NoZW1hEjsKCmNvbXBvbmVudHMYASADKAsyGy5oeXBlcnNwYWNlLlZlY3'
    'RvckNvbXBvbmVudFIKY29tcG9uZW50cxI/ChBjYXNjYWRlX3BpcGVsaW5lGAIgAygLMhQuaHlw'
    'ZXJzcGFjZS5NcmxMYXllclIPY2FzY2FkZVBpcGVsaW5lEiEKCWVuY3J5cHRlZBgDIAEoCEgAUg'
    'llbmNyeXB0ZWSIAQFCDAoKX2VuY3J5cHRlZA==');

@$core.Deprecated('Use collectionComponentDescriptor instead')
const CollectionComponent$json = {
  '1': 'CollectionComponent',
  '2': [
    {'1': 'space', '3': 1, '4': 1, '5': 9, '10': 'space'},
    {'1': 'dimension', '3': 2, '4': 1, '5': 13, '10': 'dimension'},
    {'1': 'metric', '3': 3, '4': 1, '5': 9, '10': 'metric'},
    {'1': 'weight', '3': 4, '4': 1, '5': 2, '9': 0, '10': 'weight', '17': true},
  ],
  '8': [
    {'1': '_weight'},
  ],
};

/// Descriptor for `CollectionComponent`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List collectionComponentDescriptor = $convert.base64Decode(
    'ChNDb2xsZWN0aW9uQ29tcG9uZW50EhQKBXNwYWNlGAEgASgJUgVzcGFjZRIcCglkaW1lbnNpb2'
    '4YAiABKA1SCWRpbWVuc2lvbhIWCgZtZXRyaWMYAyABKAlSBm1ldHJpYxIbCgZ3ZWlnaHQYBCAB'
    'KAJIAFIGd2VpZ2h0iAEBQgkKB193ZWlnaHQ=');

@$core.Deprecated('Use deleteCollectionRequestDescriptor instead')
const DeleteCollectionRequest$json = {
  '1': 'DeleteCollectionRequest',
  '2': [
    {'1': 'name', '3': 1, '4': 1, '5': 9, '10': 'name'},
  ],
};

/// Descriptor for `DeleteCollectionRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List deleteCollectionRequestDescriptor =
    $convert.base64Decode(
        'ChdEZWxldGVDb2xsZWN0aW9uUmVxdWVzdBISCgRuYW1lGAEgASgJUgRuYW1l');

@$core.Deprecated('Use collectionSummaryDescriptor instead')
const CollectionSummary$json = {
  '1': 'CollectionSummary',
  '2': [
    {'1': 'name', '3': 1, '4': 1, '5': 9, '10': 'name'},
    {'1': 'count', '3': 2, '4': 1, '5': 4, '10': 'count'},
    {
      '1': 'schema',
      '3': 5,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.CollectionSchema',
      '9': 0,
      '10': 'schema',
      '17': true
    },
    {
      '1': 'encrypted',
      '3': 6,
      '4': 1,
      '5': 8,
      '9': 1,
      '10': 'encrypted',
      '17': true
    },
  ],
  '8': [
    {'1': '_schema'},
    {'1': '_encrypted'},
  ],
  '9': [
    {'1': 3, '2': 4},
    {'1': 4, '2': 5},
  ],
};

/// Descriptor for `CollectionSummary`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List collectionSummaryDescriptor = $convert.base64Decode(
    'ChFDb2xsZWN0aW9uU3VtbWFyeRISCgRuYW1lGAEgASgJUgRuYW1lEhQKBWNvdW50GAIgASgEUg'
    'Vjb3VudBI5CgZzY2hlbWEYBSABKAsyHC5oeXBlcnNwYWNlLkNvbGxlY3Rpb25TY2hlbWFIAFIG'
    'c2NoZW1hiAEBEiEKCWVuY3J5cHRlZBgGIAEoCEgBUgllbmNyeXB0ZWSIAQFCCQoHX3NjaGVtYU'
    'IMCgpfZW5jcnlwdGVkSgQIAxAESgQIBBAF');

@$core.Deprecated('Use listCollectionsResponseDescriptor instead')
const ListCollectionsResponse$json = {
  '1': 'ListCollectionsResponse',
  '2': [
    {
      '1': 'collections',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.CollectionSummary',
      '10': 'collections'
    },
  ],
};

/// Descriptor for `ListCollectionsResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List listCollectionsResponseDescriptor =
    $convert.base64Decode(
        'ChdMaXN0Q29sbGVjdGlvbnNSZXNwb25zZRI/Cgtjb2xsZWN0aW9ucxgBIAMoCzIdLmh5cGVyc3'
        'BhY2UuQ29sbGVjdGlvblN1bW1hcnlSC2NvbGxlY3Rpb25z');

@$core.Deprecated('Use collectionStatsRequestDescriptor instead')
const CollectionStatsRequest$json = {
  '1': 'CollectionStatsRequest',
  '2': [
    {'1': 'name', '3': 1, '4': 1, '5': 9, '10': 'name'},
  ],
};

/// Descriptor for `CollectionStatsRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List collectionStatsRequestDescriptor =
    $convert.base64Decode(
        'ChZDb2xsZWN0aW9uU3RhdHNSZXF1ZXN0EhIKBG5hbWUYASABKAlSBG5hbWU=');

@$core.Deprecated('Use collectionStatsResponseDescriptor instead')
const CollectionStatsResponse$json = {
  '1': 'CollectionStatsResponse',
  '2': [
    {'1': 'count', '3': 1, '4': 1, '5': 4, '10': 'count'},
    {'1': 'indexing_queue', '3': 4, '4': 1, '5': 4, '10': 'indexingQueue'},
    {'1': 'disk_usage_bytes', '3': 5, '4': 1, '5': 4, '10': 'diskUsageBytes'},
    {'1': 'ram_usage_bytes', '3': 6, '4': 1, '5': 4, '10': 'ramUsageBytes'},
    {'1': 'active_tasks', '3': 7, '4': 1, '5': 4, '10': 'activeTasks'},
    {
      '1': 'schema',
      '3': 8,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.CollectionSchema',
      '9': 0,
      '10': 'schema',
      '17': true
    },
    {
      '1': 'encrypted',
      '3': 9,
      '4': 1,
      '5': 8,
      '9': 1,
      '10': 'encrypted',
      '17': true
    },
  ],
  '8': [
    {'1': '_schema'},
    {'1': '_encrypted'},
  ],
  '9': [
    {'1': 2, '2': 3},
    {'1': 3, '2': 4},
  ],
};

/// Descriptor for `CollectionStatsResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List collectionStatsResponseDescriptor = $convert.base64Decode(
    'ChdDb2xsZWN0aW9uU3RhdHNSZXNwb25zZRIUCgVjb3VudBgBIAEoBFIFY291bnQSJQoOaW5kZX'
    'hpbmdfcXVldWUYBCABKARSDWluZGV4aW5nUXVldWUSKAoQZGlza191c2FnZV9ieXRlcxgFIAEo'
    'BFIOZGlza1VzYWdlQnl0ZXMSJgoPcmFtX3VzYWdlX2J5dGVzGAYgASgEUg1yYW1Vc2FnZUJ5dG'
    'VzEiEKDGFjdGl2ZV90YXNrcxgHIAEoBFILYWN0aXZlVGFza3MSOQoGc2NoZW1hGAggASgLMhwu'
    'aHlwZXJzcGFjZS5Db2xsZWN0aW9uU2NoZW1hSABSBnNjaGVtYYgBARIhCgllbmNyeXB0ZWQYCS'
    'ABKAhIAVIJZW5jcnlwdGVkiAEBQgkKB19zY2hlbWFCDAoKX2VuY3J5cHRlZEoECAIQA0oECAMQ'
    'BA==');

@$core.Deprecated('Use rebuildIndexRequestDescriptor instead')
const RebuildIndexRequest$json = {
  '1': 'RebuildIndexRequest',
  '2': [
    {'1': 'name', '3': 1, '4': 1, '5': 9, '10': 'name'},
    {
      '1': 'filter_query',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.VacuumFilterQuery',
      '9': 0,
      '10': 'filterQuery',
      '17': true
    },
  ],
  '8': [
    {'1': '_filter_query'},
  ],
};

/// Descriptor for `RebuildIndexRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List rebuildIndexRequestDescriptor = $convert.base64Decode(
    'ChNSZWJ1aWxkSW5kZXhSZXF1ZXN0EhIKBG5hbWUYASABKAlSBG5hbWUSRQoMZmlsdGVyX3F1ZX'
    'J5GAIgASgLMh0uaHlwZXJzcGFjZS5WYWN1dW1GaWx0ZXJRdWVyeUgAUgtmaWx0ZXJRdWVyeYgB'
    'AUIPCg1fZmlsdGVyX3F1ZXJ5');

@$core.Deprecated('Use configUpdateDescriptor instead')
const ConfigUpdate$json = {
  '1': 'ConfigUpdate',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {
      '1': 'ef_search',
      '3': 2,
      '4': 1,
      '5': 13,
      '9': 0,
      '10': 'efSearch',
      '17': true
    },
    {
      '1': 'ef_construction',
      '3': 3,
      '4': 1,
      '5': 13,
      '9': 1,
      '10': 'efConstruction',
      '17': true
    },
    {'1': 'm', '3': 4, '4': 1, '5': 13, '9': 2, '10': 'm', '17': true},
  ],
  '8': [
    {'1': '_ef_search'},
    {'1': '_ef_construction'},
    {'1': '_m'},
  ],
};

/// Descriptor for `ConfigUpdate`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List configUpdateDescriptor = $convert.base64Decode(
    'CgxDb25maWdVcGRhdGUSHgoKY29sbGVjdGlvbhgBIAEoCVIKY29sbGVjdGlvbhIgCgllZl9zZW'
    'FyY2gYAiABKA1IAFIIZWZTZWFyY2iIAQESLAoPZWZfY29uc3RydWN0aW9uGAMgASgNSAFSDmVm'
    'Q29uc3RydWN0aW9uiAEBEhEKAW0YBCABKA1IAlIBbYgBAUIMCgpfZWZfc2VhcmNoQhIKEF9lZl'
    '9jb25zdHJ1Y3Rpb25CBAoCX20=');

@$core.Deprecated('Use vacuumFilterQueryDescriptor instead')
const VacuumFilterQuery$json = {
  '1': 'VacuumFilterQuery',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'op', '3': 2, '4': 1, '5': 9, '10': 'op'},
    {'1': 'value', '3': 3, '4': 1, '5': 1, '10': 'value'},
  ],
};

/// Descriptor for `VacuumFilterQuery`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List vacuumFilterQueryDescriptor = $convert.base64Decode(
    'ChFWYWN1dW1GaWx0ZXJRdWVyeRIQCgNrZXkYASABKAlSA2tleRIOCgJvcBgCIAEoCVICb3ASFA'
    'oFdmFsdWUYAyABKAFSBXZhbHVl');

@$core.Deprecated('Use reconsolidationRequestDescriptor instead')
const ReconsolidationRequest$json = {
  '1': 'ReconsolidationRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'target_vector', '3': 2, '4': 3, '5': 1, '10': 'targetVector'},
    {'1': 'learning_rate', '3': 3, '4': 1, '5': 1, '10': 'learningRate'},
  ],
};

/// Descriptor for `ReconsolidationRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List reconsolidationRequestDescriptor = $convert.base64Decode(
    'ChZSZWNvbnNvbGlkYXRpb25SZXF1ZXN0Eh4KCmNvbGxlY3Rpb24YASABKAlSCmNvbGxlY3Rpb2'
    '4SIwoNdGFyZ2V0X3ZlY3RvchgCIAMoAVIMdGFyZ2V0VmVjdG9yEiMKDWxlYXJuaW5nX3JhdGUY'
    'AyABKAFSDGxlYXJuaW5nUmF0ZQ==');

@$core.Deprecated('Use insertRequestDescriptor instead')
const InsertRequest$json = {
  '1': 'InsertRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'vector', '3': 2, '4': 3, '5': 1, '10': 'vector'},
    {'1': 'id', '3': 3, '4': 1, '5': 13, '10': 'id'},
    {
      '1': 'metadata',
      '3': 4,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.InsertRequest.MetadataEntry',
      '10': 'metadata'
    },
    {'1': 'origin_node_id', '3': 5, '4': 1, '5': 9, '10': 'originNodeId'},
    {'1': 'logical_clock', '3': 6, '4': 1, '5': 4, '10': 'logicalClock'},
    {
      '1': 'durability',
      '3': 7,
      '4': 1,
      '5': 14,
      '6': '.hyperspace.DurabilityLevel',
      '10': 'durability'
    },
    {
      '1': 'typed_metadata',
      '3': 8,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.InsertRequest.TypedMetadataEntry',
      '10': 'typedMetadata'
    },
    {
      '1': 'payload',
      '3': 9,
      '4': 1,
      '5': 12,
      '9': 0,
      '10': 'payload',
      '17': true
    },
    {'1': 'vector_f32', '3': 10, '4': 3, '5': 2, '10': 'vectorF32'},
  ],
  '3': [
    InsertRequest_MetadataEntry$json,
    InsertRequest_TypedMetadataEntry$json
  ],
  '8': [
    {'1': '_payload'},
  ],
};

@$core.Deprecated('Use insertRequestDescriptor instead')
const InsertRequest_MetadataEntry$json = {
  '1': 'MetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 9, '10': 'value'},
  ],
  '7': {'7': true},
};

@$core.Deprecated('Use insertRequestDescriptor instead')
const InsertRequest_TypedMetadataEntry$json = {
  '1': 'TypedMetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {
      '1': 'value',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.MetadataValue',
      '10': 'value'
    },
  ],
  '7': {'7': true},
};

/// Descriptor for `InsertRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List insertRequestDescriptor = $convert.base64Decode(
    'Cg1JbnNlcnRSZXF1ZXN0Eh4KCmNvbGxlY3Rpb24YASABKAlSCmNvbGxlY3Rpb24SFgoGdmVjdG'
    '9yGAIgAygBUgZ2ZWN0b3ISDgoCaWQYAyABKA1SAmlkEkMKCG1ldGFkYXRhGAQgAygLMicuaHlw'
    'ZXJzcGFjZS5JbnNlcnRSZXF1ZXN0Lk1ldGFkYXRhRW50cnlSCG1ldGFkYXRhEiQKDm9yaWdpbl'
    '9ub2RlX2lkGAUgASgJUgxvcmlnaW5Ob2RlSWQSIwoNbG9naWNhbF9jbG9jaxgGIAEoBFIMbG9n'
    'aWNhbENsb2NrEjsKCmR1cmFiaWxpdHkYByABKA4yGy5oeXBlcnNwYWNlLkR1cmFiaWxpdHlMZX'
    'ZlbFIKZHVyYWJpbGl0eRJTCg50eXBlZF9tZXRhZGF0YRgIIAMoCzIsLmh5cGVyc3BhY2UuSW5z'
    'ZXJ0UmVxdWVzdC5UeXBlZE1ldGFkYXRhRW50cnlSDXR5cGVkTWV0YWRhdGESHQoHcGF5bG9hZB'
    'gJIAEoDEgAUgdwYXlsb2FkiAEBEh0KCnZlY3Rvcl9mMzIYCiADKAJSCXZlY3RvckYzMho7Cg1N'
    'ZXRhZGF0YUVudHJ5EhAKA2tleRgBIAEoCVIDa2V5EhQKBXZhbHVlGAIgASgJUgV2YWx1ZToCOA'
    'EaWwoSVHlwZWRNZXRhZGF0YUVudHJ5EhAKA2tleRgBIAEoCVIDa2V5Ei8KBXZhbHVlGAIgASgL'
    'MhkuaHlwZXJzcGFjZS5NZXRhZGF0YVZhbHVlUgV2YWx1ZToCOAFCCgoIX3BheWxvYWQ=');

@$core.Deprecated('Use vectorDataDescriptor instead')
const VectorData$json = {
  '1': 'VectorData',
  '2': [
    {'1': 'vector', '3': 1, '4': 3, '5': 1, '10': 'vector'},
    {'1': 'id', '3': 2, '4': 1, '5': 13, '10': 'id'},
    {
      '1': 'metadata',
      '3': 3,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.VectorData.MetadataEntry',
      '10': 'metadata'
    },
    {
      '1': 'typed_metadata',
      '3': 4,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.VectorData.TypedMetadataEntry',
      '10': 'typedMetadata'
    },
    {'1': 'vector_f32', '3': 5, '4': 3, '5': 2, '10': 'vectorF32'},
  ],
  '3': [VectorData_MetadataEntry$json, VectorData_TypedMetadataEntry$json],
};

@$core.Deprecated('Use vectorDataDescriptor instead')
const VectorData_MetadataEntry$json = {
  '1': 'MetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 9, '10': 'value'},
  ],
  '7': {'7': true},
};

@$core.Deprecated('Use vectorDataDescriptor instead')
const VectorData_TypedMetadataEntry$json = {
  '1': 'TypedMetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {
      '1': 'value',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.MetadataValue',
      '10': 'value'
    },
  ],
  '7': {'7': true},
};

/// Descriptor for `VectorData`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List vectorDataDescriptor = $convert.base64Decode(
    'CgpWZWN0b3JEYXRhEhYKBnZlY3RvchgBIAMoAVIGdmVjdG9yEg4KAmlkGAIgASgNUgJpZBJACg'
    'htZXRhZGF0YRgDIAMoCzIkLmh5cGVyc3BhY2UuVmVjdG9yRGF0YS5NZXRhZGF0YUVudHJ5Ught'
    'ZXRhZGF0YRJQCg50eXBlZF9tZXRhZGF0YRgEIAMoCzIpLmh5cGVyc3BhY2UuVmVjdG9yRGF0YS'
    '5UeXBlZE1ldGFkYXRhRW50cnlSDXR5cGVkTWV0YWRhdGESHQoKdmVjdG9yX2YzMhgFIAMoAlIJ'
    'dmVjdG9yRjMyGjsKDU1ldGFkYXRhRW50cnkSEAoDa2V5GAEgASgJUgNrZXkSFAoFdmFsdWUYAi'
    'ABKAlSBXZhbHVlOgI4ARpbChJUeXBlZE1ldGFkYXRhRW50cnkSEAoDa2V5GAEgASgJUgNrZXkS'
    'LwoFdmFsdWUYAiABKAsyGS5oeXBlcnNwYWNlLk1ldGFkYXRhVmFsdWVSBXZhbHVlOgI4AQ==');

@$core.Deprecated('Use batchInsertRequestDescriptor instead')
const BatchInsertRequest$json = {
  '1': 'BatchInsertRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {
      '1': 'vectors',
      '3': 2,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.VectorData',
      '10': 'vectors'
    },
    {'1': 'origin_node_id', '3': 3, '4': 1, '5': 9, '10': 'originNodeId'},
    {'1': 'logical_clock', '3': 4, '4': 1, '5': 4, '10': 'logicalClock'},
    {
      '1': 'durability',
      '3': 5,
      '4': 1,
      '5': 14,
      '6': '.hyperspace.DurabilityLevel',
      '10': 'durability'
    },
  ],
};

/// Descriptor for `BatchInsertRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List batchInsertRequestDescriptor = $convert.base64Decode(
    'ChJCYXRjaEluc2VydFJlcXVlc3QSHgoKY29sbGVjdGlvbhgBIAEoCVIKY29sbGVjdGlvbhIwCg'
    'd2ZWN0b3JzGAIgAygLMhYuaHlwZXJzcGFjZS5WZWN0b3JEYXRhUgd2ZWN0b3JzEiQKDm9yaWdp'
    'bl9ub2RlX2lkGAMgASgJUgxvcmlnaW5Ob2RlSWQSIwoNbG9naWNhbF9jbG9jaxgEIAEoBFIMbG'
    '9naWNhbENsb2NrEjsKCmR1cmFiaWxpdHkYBSABKA4yGy5oeXBlcnNwYWNlLkR1cmFiaWxpdHlM'
    'ZXZlbFIKZHVyYWJpbGl0eQ==');

@$core.Deprecated('Use insertTextRequestDescriptor instead')
const InsertTextRequest$json = {
  '1': 'InsertTextRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'id', '3': 2, '4': 1, '5': 13, '10': 'id'},
    {'1': 'text', '3': 3, '4': 1, '5': 9, '10': 'text'},
    {
      '1': 'metadata',
      '3': 4,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.InsertTextRequest.MetadataEntry',
      '10': 'metadata'
    },
    {
      '1': 'durability',
      '3': 5,
      '4': 1,
      '5': 14,
      '6': '.hyperspace.DurabilityLevel',
      '10': 'durability'
    },
  ],
  '3': [InsertTextRequest_MetadataEntry$json],
};

@$core.Deprecated('Use insertTextRequestDescriptor instead')
const InsertTextRequest_MetadataEntry$json = {
  '1': 'MetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 9, '10': 'value'},
  ],
  '7': {'7': true},
};

/// Descriptor for `InsertTextRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List insertTextRequestDescriptor = $convert.base64Decode(
    'ChFJbnNlcnRUZXh0UmVxdWVzdBIeCgpjb2xsZWN0aW9uGAEgASgJUgpjb2xsZWN0aW9uEg4KAm'
    'lkGAIgASgNUgJpZBISCgR0ZXh0GAMgASgJUgR0ZXh0EkcKCG1ldGFkYXRhGAQgAygLMisuaHlw'
    'ZXJzcGFjZS5JbnNlcnRUZXh0UmVxdWVzdC5NZXRhZGF0YUVudHJ5UghtZXRhZGF0YRI7CgpkdX'
    'JhYmlsaXR5GAUgASgOMhsuaHlwZXJzcGFjZS5EdXJhYmlsaXR5TGV2ZWxSCmR1cmFiaWxpdHka'
    'OwoNTWV0YWRhdGFFbnRyeRIQCgNrZXkYASABKAlSA2tleRIUCgV2YWx1ZRgCIAEoCVIFdmFsdW'
    'U6AjgB');

@$core.Deprecated('Use vectorizeRequestDescriptor instead')
const VectorizeRequest$json = {
  '1': 'VectorizeRequest',
  '2': [
    {'1': 'text', '3': 1, '4': 1, '5': 9, '10': 'text'},
    {'1': 'metric', '3': 2, '4': 1, '5': 9, '10': 'metric'},
  ],
};

/// Descriptor for `VectorizeRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List vectorizeRequestDescriptor = $convert.base64Decode(
    'ChBWZWN0b3JpemVSZXF1ZXN0EhIKBHRleHQYASABKAlSBHRleHQSFgoGbWV0cmljGAIgASgJUg'
    'ZtZXRyaWM=');

@$core.Deprecated('Use vectorizeResponseDescriptor instead')
const VectorizeResponse$json = {
  '1': 'VectorizeResponse',
  '2': [
    {'1': 'vector', '3': 1, '4': 3, '5': 1, '10': 'vector'},
  ],
};

/// Descriptor for `VectorizeResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List vectorizeResponseDescriptor = $convert.base64Decode(
    'ChFWZWN0b3JpemVSZXNwb25zZRIWCgZ2ZWN0b3IYASADKAFSBnZlY3Rvcg==');

@$core.Deprecated('Use searchTextRequestDescriptor instead')
const SearchTextRequest$json = {
  '1': 'SearchTextRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'text', '3': 2, '4': 1, '5': 9, '10': 'text'},
    {'1': 'top_k', '3': 3, '4': 1, '5': 13, '10': 'topK'},
    {
      '1': 'filter',
      '3': 4,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.SearchTextRequest.FilterEntry',
      '10': 'filter'
    },
    {
      '1': 'filters',
      '3': 5,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.Filter',
      '10': 'filters'
    },
    {
      '1': 'bm25_options',
      '3': 6,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.Bm25Options',
      '9': 0,
      '10': 'bm25Options',
      '17': true
    },
    {
      '1': 'hybrid_alpha',
      '3': 7,
      '4': 1,
      '5': 2,
      '9': 1,
      '10': 'hybridAlpha',
      '17': true
    },
    {'1': 'include_payload', '3': 8, '4': 1, '5': 8, '10': 'includePayload'},
    {
      '1': 'component_weights',
      '3': 9,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.SearchTextRequest.ComponentWeightsEntry',
      '10': 'componentWeights'
    },
    {
      '1': 'ef_search',
      '3': 10,
      '4': 1,
      '5': 13,
      '9': 2,
      '10': 'efSearch',
      '17': true
    },
    {
      '1': 'graph_depth',
      '3': 11,
      '4': 1,
      '5': 13,
      '9': 3,
      '10': 'graphDepth',
      '17': true
    },
    {
      '1': 'graph_limit',
      '3': 12,
      '4': 1,
      '5': 13,
      '9': 4,
      '10': 'graphLimit',
      '17': true
    },
  ],
  '3': [
    SearchTextRequest_FilterEntry$json,
    SearchTextRequest_ComponentWeightsEntry$json
  ],
  '8': [
    {'1': '_bm25_options'},
    {'1': '_hybrid_alpha'},
    {'1': '_ef_search'},
    {'1': '_graph_depth'},
    {'1': '_graph_limit'},
  ],
};

@$core.Deprecated('Use searchTextRequestDescriptor instead')
const SearchTextRequest_FilterEntry$json = {
  '1': 'FilterEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 9, '10': 'value'},
  ],
  '7': {'7': true},
};

@$core.Deprecated('Use searchTextRequestDescriptor instead')
const SearchTextRequest_ComponentWeightsEntry$json = {
  '1': 'ComponentWeightsEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 2, '10': 'value'},
  ],
  '7': {'7': true},
};

/// Descriptor for `SearchTextRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List searchTextRequestDescriptor = $convert.base64Decode(
    'ChFTZWFyY2hUZXh0UmVxdWVzdBIeCgpjb2xsZWN0aW9uGAEgASgJUgpjb2xsZWN0aW9uEhIKBH'
    'RleHQYAiABKAlSBHRleHQSEwoFdG9wX2sYAyABKA1SBHRvcEsSQQoGZmlsdGVyGAQgAygLMiku'
    'aHlwZXJzcGFjZS5TZWFyY2hUZXh0UmVxdWVzdC5GaWx0ZXJFbnRyeVIGZmlsdGVyEiwKB2ZpbH'
    'RlcnMYBSADKAsyEi5oeXBlcnNwYWNlLkZpbHRlclIHZmlsdGVycxI/CgxibTI1X29wdGlvbnMY'
    'BiABKAsyFy5oeXBlcnNwYWNlLkJtMjVPcHRpb25zSABSC2JtMjVPcHRpb25ziAEBEiYKDGh5Yn'
    'JpZF9hbHBoYRgHIAEoAkgBUgtoeWJyaWRBbHBoYYgBARInCg9pbmNsdWRlX3BheWxvYWQYCCAB'
    'KAhSDmluY2x1ZGVQYXlsb2FkEmAKEWNvbXBvbmVudF93ZWlnaHRzGAkgAygLMjMuaHlwZXJzcG'
    'FjZS5TZWFyY2hUZXh0UmVxdWVzdC5Db21wb25lbnRXZWlnaHRzRW50cnlSEGNvbXBvbmVudFdl'
    'aWdodHMSIAoJZWZfc2VhcmNoGAogASgNSAJSCGVmU2VhcmNoiAEBEiQKC2dyYXBoX2RlcHRoGA'
    'sgASgNSANSCmdyYXBoRGVwdGiIAQESJAoLZ3JhcGhfbGltaXQYDCABKA1IBFIKZ3JhcGhMaW1p'
    'dIgBARo5CgtGaWx0ZXJFbnRyeRIQCgNrZXkYASABKAlSA2tleRIUCgV2YWx1ZRgCIAEoCVIFdm'
    'FsdWU6AjgBGkMKFUNvbXBvbmVudFdlaWdodHNFbnRyeRIQCgNrZXkYASABKAlSA2tleRIUCgV2'
    'YWx1ZRgCIAEoAlIFdmFsdWU6AjgBQg8KDV9ibTI1X29wdGlvbnNCDwoNX2h5YnJpZF9hbHBoYU'
    'IMCgpfZWZfc2VhcmNoQg4KDF9ncmFwaF9kZXB0aEIOCgxfZ3JhcGhfbGltaXQ=');

@$core.Deprecated('Use bm25OptionsDescriptor instead')
const Bm25Options$json = {
  '1': 'Bm25Options',
  '2': [
    {'1': 'method', '3': 1, '4': 1, '5': 9, '9': 0, '10': 'method', '17': true},
    {'1': 'k1', '3': 2, '4': 1, '5': 2, '9': 1, '10': 'k1', '17': true},
    {'1': 'b', '3': 3, '4': 1, '5': 2, '9': 2, '10': 'b', '17': true},
    {'1': 'delta', '3': 4, '4': 1, '5': 2, '9': 3, '10': 'delta', '17': true},
    {
      '1': 'language',
      '3': 5,
      '4': 1,
      '5': 9,
      '9': 4,
      '10': 'language',
      '17': true
    },
    {
      '1': 'ngrams',
      '3': 6,
      '4': 1,
      '5': 13,
      '9': 5,
      '10': 'ngrams',
      '17': true
    },
    {
      '1': 'fusion_method',
      '3': 7,
      '4': 1,
      '5': 9,
      '9': 6,
      '10': 'fusionMethod',
      '17': true
    },
  ],
  '8': [
    {'1': '_method'},
    {'1': '_k1'},
    {'1': '_b'},
    {'1': '_delta'},
    {'1': '_language'},
    {'1': '_ngrams'},
    {'1': '_fusion_method'},
  ],
};

/// Descriptor for `Bm25Options`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List bm25OptionsDescriptor = $convert.base64Decode(
    'CgtCbTI1T3B0aW9ucxIbCgZtZXRob2QYASABKAlIAFIGbWV0aG9kiAEBEhMKAmsxGAIgASgCSA'
    'FSAmsxiAEBEhEKAWIYAyABKAJIAlIBYogBARIZCgVkZWx0YRgEIAEoAkgDUgVkZWx0YYgBARIf'
    'CghsYW5ndWFnZRgFIAEoCUgEUghsYW5ndWFnZYgBARIbCgZuZ3JhbXMYBiABKA1IBVIGbmdyYW'
    '1ziAEBEigKDWZ1c2lvbl9tZXRob2QYByABKAlIBlIMZnVzaW9uTWV0aG9kiAEBQgkKB19tZXRo'
    'b2RCBQoDX2sxQgQKAl9iQggKBl9kZWx0YUILCglfbGFuZ3VhZ2VCCQoHX25ncmFtc0IQCg5fZn'
    'VzaW9uX21ldGhvZA==');

@$core.Deprecated('Use insertResponseDescriptor instead')
const InsertResponse$json = {
  '1': 'InsertResponse',
  '2': [
    {'1': 'success', '3': 1, '4': 1, '5': 8, '10': 'success'},
  ],
};

/// Descriptor for `InsertResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List insertResponseDescriptor = $convert
    .base64Decode('Cg5JbnNlcnRSZXNwb25zZRIYCgdzdWNjZXNzGAEgASgIUgdzdWNjZXNz');

@$core.Deprecated('Use deleteRequestDescriptor instead')
const DeleteRequest$json = {
  '1': 'DeleteRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'id', '3': 2, '4': 1, '5': 13, '10': 'id'},
  ],
};

/// Descriptor for `DeleteRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List deleteRequestDescriptor = $convert.base64Decode(
    'Cg1EZWxldGVSZXF1ZXN0Eh4KCmNvbGxlY3Rpb24YASABKAlSCmNvbGxlY3Rpb24SDgoCaWQYAi'
    'ABKA1SAmlk');

@$core.Deprecated('Use deleteResponseDescriptor instead')
const DeleteResponse$json = {
  '1': 'DeleteResponse',
  '2': [
    {'1': 'success', '3': 1, '4': 1, '5': 8, '10': 'success'},
  ],
};

/// Descriptor for `DeleteResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List deleteResponseDescriptor = $convert
    .base64Decode('Cg5EZWxldGVSZXNwb25zZRIYCgdzdWNjZXNzGAEgASgIUgdzdWNjZXNz');

@$core.Deprecated('Use getPointsRequestDescriptor instead')
const GetPointsRequest$json = {
  '1': 'GetPointsRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'ids', '3': 2, '4': 3, '5': 13, '10': 'ids'},
  ],
};

/// Descriptor for `GetPointsRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List getPointsRequestDescriptor = $convert.base64Decode(
    'ChBHZXRQb2ludHNSZXF1ZXN0Eh4KCmNvbGxlY3Rpb24YASABKAlSCmNvbGxlY3Rpb24SEAoDaW'
    'RzGAIgAygNUgNpZHM=');

@$core.Deprecated('Use getPointsResponseDescriptor instead')
const GetPointsResponse$json = {
  '1': 'GetPointsResponse',
  '2': [
    {
      '1': 'points',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.VectorData',
      '10': 'points'
    },
  ],
};

/// Descriptor for `GetPointsResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List getPointsResponseDescriptor = $convert.base64Decode(
    'ChFHZXRQb2ludHNSZXNwb25zZRIuCgZwb2ludHMYASADKAsyFi5oeXBlcnNwYWNlLlZlY3Rvck'
    'RhdGFSBnBvaW50cw==');

@$core.Deprecated('Use updatePayloadRequestDescriptor instead')
const UpdatePayloadRequest$json = {
  '1': 'UpdatePayloadRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'id', '3': 2, '4': 1, '5': 13, '10': 'id'},
    {
      '1': 'metadata',
      '3': 3,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.UpdatePayloadRequest.MetadataEntry',
      '10': 'metadata'
    },
    {
      '1': 'typed_metadata',
      '3': 4,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.UpdatePayloadRequest.TypedMetadataEntry',
      '10': 'typedMetadata'
    },
  ],
  '3': [
    UpdatePayloadRequest_MetadataEntry$json,
    UpdatePayloadRequest_TypedMetadataEntry$json
  ],
};

@$core.Deprecated('Use updatePayloadRequestDescriptor instead')
const UpdatePayloadRequest_MetadataEntry$json = {
  '1': 'MetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 9, '10': 'value'},
  ],
  '7': {'7': true},
};

@$core.Deprecated('Use updatePayloadRequestDescriptor instead')
const UpdatePayloadRequest_TypedMetadataEntry$json = {
  '1': 'TypedMetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {
      '1': 'value',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.MetadataValue',
      '10': 'value'
    },
  ],
  '7': {'7': true},
};

/// Descriptor for `UpdatePayloadRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List updatePayloadRequestDescriptor = $convert.base64Decode(
    'ChRVcGRhdGVQYXlsb2FkUmVxdWVzdBIeCgpjb2xsZWN0aW9uGAEgASgJUgpjb2xsZWN0aW9uEg'
    '4KAmlkGAIgASgNUgJpZBJKCghtZXRhZGF0YRgDIAMoCzIuLmh5cGVyc3BhY2UuVXBkYXRlUGF5'
    'bG9hZFJlcXVlc3QuTWV0YWRhdGFFbnRyeVIIbWV0YWRhdGESWgoOdHlwZWRfbWV0YWRhdGEYBC'
    'ADKAsyMy5oeXBlcnNwYWNlLlVwZGF0ZVBheWxvYWRSZXF1ZXN0LlR5cGVkTWV0YWRhdGFFbnRy'
    'eVINdHlwZWRNZXRhZGF0YRo7Cg1NZXRhZGF0YUVudHJ5EhAKA2tleRgBIAEoCVIDa2V5EhQKBX'
    'ZhbHVlGAIgASgJUgV2YWx1ZToCOAEaWwoSVHlwZWRNZXRhZGF0YUVudHJ5EhAKA2tleRgBIAEo'
    'CVIDa2V5Ei8KBXZhbHVlGAIgASgLMhkuaHlwZXJzcGFjZS5NZXRhZGF0YVZhbHVlUgV2YWx1ZT'
    'oCOAE=');

@$core.Deprecated('Use scrollRequestDescriptor instead')
const ScrollRequest$json = {
  '1': 'ScrollRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'limit', '3': 2, '4': 1, '5': 13, '10': 'limit'},
    {'1': 'offset', '3': 3, '4': 1, '5': 13, '10': 'offset'},
    {
      '1': 'filters',
      '3': 4,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.Filter',
      '10': 'filters'
    },
  ],
};

/// Descriptor for `ScrollRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List scrollRequestDescriptor = $convert.base64Decode(
    'Cg1TY3JvbGxSZXF1ZXN0Eh4KCmNvbGxlY3Rpb24YASABKAlSCmNvbGxlY3Rpb24SFAoFbGltaX'
    'QYAiABKA1SBWxpbWl0EhYKBm9mZnNldBgDIAEoDVIGb2Zmc2V0EiwKB2ZpbHRlcnMYBCADKAsy'
    'Ei5oeXBlcnNwYWNlLkZpbHRlclIHZmlsdGVycw==');

@$core.Deprecated('Use scrollResponseDescriptor instead')
const ScrollResponse$json = {
  '1': 'ScrollResponse',
  '2': [
    {
      '1': 'points',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.VectorData',
      '10': 'points'
    },
  ],
};

/// Descriptor for `ScrollResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List scrollResponseDescriptor = $convert.base64Decode(
    'Cg5TY3JvbGxSZXNwb25zZRIuCgZwb2ludHMYASADKAsyFi5oeXBlcnNwYWNlLlZlY3RvckRhdG'
    'FSBnBvaW50cw==');

@$core.Deprecated('Use countRequestDescriptor instead')
const CountRequest$json = {
  '1': 'CountRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {
      '1': 'filters',
      '3': 2,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.Filter',
      '10': 'filters'
    },
  ],
};

/// Descriptor for `CountRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List countRequestDescriptor = $convert.base64Decode(
    'CgxDb3VudFJlcXVlc3QSHgoKY29sbGVjdGlvbhgBIAEoCVIKY29sbGVjdGlvbhIsCgdmaWx0ZX'
    'JzGAIgAygLMhIuaHlwZXJzcGFjZS5GaWx0ZXJSB2ZpbHRlcnM=');

@$core.Deprecated('Use countResponseDescriptor instead')
const CountResponse$json = {
  '1': 'CountResponse',
  '2': [
    {'1': 'count', '3': 1, '4': 1, '5': 4, '10': 'count'},
  ],
};

/// Descriptor for `CountResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List countResponseDescriptor = $convert
    .base64Decode('Cg1Db3VudFJlc3BvbnNlEhQKBWNvdW50GAEgASgEUgVjb3VudA==');

@$core.Deprecated('Use healthCheckResponseDescriptor instead')
const HealthCheckResponse$json = {
  '1': 'HealthCheckResponse',
  '2': [
    {'1': 'status', '3': 1, '4': 1, '5': 9, '10': 'status'},
  ],
};

/// Descriptor for `HealthCheckResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List healthCheckResponseDescriptor =
    $convert.base64Decode(
        'ChNIZWFsdGhDaGVja1Jlc3BvbnNlEhYKBnN0YXR1cxgBIAEoCVIGc3RhdHVz');

@$core.Deprecated('Use searchRequestDescriptor instead')
const SearchRequest$json = {
  '1': 'SearchRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'vector', '3': 2, '4': 3, '5': 1, '10': 'vector'},
    {'1': 'top_k', '3': 3, '4': 1, '5': 13, '10': 'topK'},
    {
      '1': 'filter',
      '3': 4,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.SearchRequest.FilterEntry',
      '10': 'filter'
    },
    {
      '1': 'filters',
      '3': 5,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.Filter',
      '10': 'filters'
    },
    {
      '1': 'hybrid_query',
      '3': 6,
      '4': 1,
      '5': 9,
      '9': 0,
      '10': 'hybridQuery',
      '17': true
    },
    {
      '1': 'hybrid_alpha',
      '3': 7,
      '4': 1,
      '5': 2,
      '9': 1,
      '10': 'hybridAlpha',
      '17': true
    },
    {'1': 'use_wasserstein', '3': 8, '4': 1, '5': 8, '10': 'useWasserstein'},
    {
      '1': 'bm25_options',
      '3': 9,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.Bm25Options',
      '9': 2,
      '10': 'bm25Options',
      '17': true
    },
    {
      '1': 'mrl_dimension',
      '3': 10,
      '4': 1,
      '5': 13,
      '9': 3,
      '10': 'mrlDimension',
      '17': true
    },
    {'1': 'include_payload', '3': 11, '4': 1, '5': 8, '10': 'includePayload'},
    {
      '1': 'component_weights',
      '3': 12,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.SearchRequest.ComponentWeightsEntry',
      '10': 'componentWeights'
    },
    {'1': 'use_wave', '3': 13, '4': 1, '5': 8, '10': 'useWave'},
    {'1': 'vector_f32', '3': 14, '4': 3, '5': 2, '10': 'vectorF32'},
    {
      '1': 'ef_search',
      '3': 15,
      '4': 1,
      '5': 13,
      '9': 4,
      '10': 'efSearch',
      '17': true
    },
    {
      '1': 'graph_depth',
      '3': 16,
      '4': 1,
      '5': 13,
      '9': 5,
      '10': 'graphDepth',
      '17': true
    },
    {
      '1': 'graph_limit',
      '3': 17,
      '4': 1,
      '5': 13,
      '9': 6,
      '10': 'graphLimit',
      '17': true
    },
  ],
  '3': [
    SearchRequest_FilterEntry$json,
    SearchRequest_ComponentWeightsEntry$json
  ],
  '8': [
    {'1': '_hybrid_query'},
    {'1': '_hybrid_alpha'},
    {'1': '_bm25_options'},
    {'1': '_mrl_dimension'},
    {'1': '_ef_search'},
    {'1': '_graph_depth'},
    {'1': '_graph_limit'},
  ],
};

@$core.Deprecated('Use searchRequestDescriptor instead')
const SearchRequest_FilterEntry$json = {
  '1': 'FilterEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 9, '10': 'value'},
  ],
  '7': {'7': true},
};

@$core.Deprecated('Use searchRequestDescriptor instead')
const SearchRequest_ComponentWeightsEntry$json = {
  '1': 'ComponentWeightsEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 2, '10': 'value'},
  ],
  '7': {'7': true},
};

/// Descriptor for `SearchRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List searchRequestDescriptor = $convert.base64Decode(
    'Cg1TZWFyY2hSZXF1ZXN0Eh4KCmNvbGxlY3Rpb24YASABKAlSCmNvbGxlY3Rpb24SFgoGdmVjdG'
    '9yGAIgAygBUgZ2ZWN0b3ISEwoFdG9wX2sYAyABKA1SBHRvcEsSPQoGZmlsdGVyGAQgAygLMiUu'
    'aHlwZXJzcGFjZS5TZWFyY2hSZXF1ZXN0LkZpbHRlckVudHJ5UgZmaWx0ZXISLAoHZmlsdGVycx'
    'gFIAMoCzISLmh5cGVyc3BhY2UuRmlsdGVyUgdmaWx0ZXJzEiYKDGh5YnJpZF9xdWVyeRgGIAEo'
    'CUgAUgtoeWJyaWRRdWVyeYgBARImCgxoeWJyaWRfYWxwaGEYByABKAJIAVILaHlicmlkQWxwaG'
    'GIAQESJwoPdXNlX3dhc3NlcnN0ZWluGAggASgIUg51c2VXYXNzZXJzdGVpbhI/CgxibTI1X29w'
    'dGlvbnMYCSABKAsyFy5oeXBlcnNwYWNlLkJtMjVPcHRpb25zSAJSC2JtMjVPcHRpb25ziAEBEi'
    'gKDW1ybF9kaW1lbnNpb24YCiABKA1IA1IMbXJsRGltZW5zaW9uiAEBEicKD2luY2x1ZGVfcGF5'
    'bG9hZBgLIAEoCFIOaW5jbHVkZVBheWxvYWQSXAoRY29tcG9uZW50X3dlaWdodHMYDCADKAsyLy'
    '5oeXBlcnNwYWNlLlNlYXJjaFJlcXVlc3QuQ29tcG9uZW50V2VpZ2h0c0VudHJ5UhBjb21wb25l'
    'bnRXZWlnaHRzEhkKCHVzZV93YXZlGA0gASgIUgd1c2VXYXZlEh0KCnZlY3Rvcl9mMzIYDiADKA'
    'JSCXZlY3RvckYzMhIgCgllZl9zZWFyY2gYDyABKA1IBFIIZWZTZWFyY2iIAQESJAoLZ3JhcGhf'
    'ZGVwdGgYECABKA1IBVIKZ3JhcGhEZXB0aIgBARIkCgtncmFwaF9saW1pdBgRIAEoDUgGUgpncm'
    'FwaExpbWl0iAEBGjkKC0ZpbHRlckVudHJ5EhAKA2tleRgBIAEoCVIDa2V5EhQKBXZhbHVlGAIg'
    'ASgJUgV2YWx1ZToCOAEaQwoVQ29tcG9uZW50V2VpZ2h0c0VudHJ5EhAKA2tleRgBIAEoCVIDa2'
    'V5EhQKBXZhbHVlGAIgASgCUgV2YWx1ZToCOAFCDwoNX2h5YnJpZF9xdWVyeUIPCg1faHlicmlk'
    'X2FscGhhQg8KDV9ibTI1X29wdGlvbnNCEAoOX21ybF9kaW1lbnNpb25CDAoKX2VmX3NlYXJjaE'
    'IOCgxfZ3JhcGhfZGVwdGhCDgoMX2dyYXBoX2xpbWl0');

@$core.Deprecated('Use filterDescriptor instead')
const Filter$json = {
  '1': 'Filter',
  '2': [
    {
      '1': 'match',
      '3': 1,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.Match',
      '9': 0,
      '10': 'match'
    },
    {
      '1': 'range',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.Range',
      '9': 0,
      '10': 'range'
    },
    {
      '1': 'in_cone',
      '3': 3,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.InCone',
      '9': 0,
      '10': 'inCone'
    },
    {
      '1': 'in_box',
      '3': 4,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.InBox',
      '9': 0,
      '10': 'inBox'
    },
    {
      '1': 'in_ball',
      '3': 5,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.InBall',
      '9': 0,
      '10': 'inBall'
    },
    {
      '1': 'and_op',
      '3': 6,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.FilterAnd',
      '9': 0,
      '10': 'andOp'
    },
    {
      '1': 'or_op',
      '3': 7,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.FilterOr',
      '9': 0,
      '10': 'orOp'
    },
    {
      '1': 'not_op',
      '3': 8,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.FilterNot',
      '9': 0,
      '10': 'notOp'
    },
    {
      '1': 'prefix',
      '3': 9,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.Prefix',
      '9': 0,
      '10': 'prefix'
    },
  ],
  '8': [
    {'1': 'condition'},
  ],
};

/// Descriptor for `Filter`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List filterDescriptor = $convert.base64Decode(
    'CgZGaWx0ZXISKQoFbWF0Y2gYASABKAsyES5oeXBlcnNwYWNlLk1hdGNoSABSBW1hdGNoEikKBX'
    'JhbmdlGAIgASgLMhEuaHlwZXJzcGFjZS5SYW5nZUgAUgVyYW5nZRItCgdpbl9jb25lGAMgASgL'
    'MhIuaHlwZXJzcGFjZS5JbkNvbmVIAFIGaW5Db25lEioKBmluX2JveBgEIAEoCzIRLmh5cGVyc3'
    'BhY2UuSW5Cb3hIAFIFaW5Cb3gSLQoHaW5fYmFsbBgFIAEoCzISLmh5cGVyc3BhY2UuSW5CYWxs'
    'SABSBmluQmFsbBIuCgZhbmRfb3AYBiABKAsyFS5oeXBlcnNwYWNlLkZpbHRlckFuZEgAUgVhbm'
    'RPcBIrCgVvcl9vcBgHIAEoCzIULmh5cGVyc3BhY2UuRmlsdGVyT3JIAFIEb3JPcBIuCgZub3Rf'
    'b3AYCCABKAsyFS5oeXBlcnNwYWNlLkZpbHRlck5vdEgAUgVub3RPcBIsCgZwcmVmaXgYCSABKA'
    'syEi5oeXBlcnNwYWNlLlByZWZpeEgAUgZwcmVmaXhCCwoJY29uZGl0aW9u');

@$core.Deprecated('Use filterAndDescriptor instead')
const FilterAnd$json = {
  '1': 'FilterAnd',
  '2': [
    {
      '1': 'conditions',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.Filter',
      '10': 'conditions'
    },
  ],
};

/// Descriptor for `FilterAnd`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List filterAndDescriptor = $convert.base64Decode(
    'CglGaWx0ZXJBbmQSMgoKY29uZGl0aW9ucxgBIAMoCzISLmh5cGVyc3BhY2UuRmlsdGVyUgpjb2'
    '5kaXRpb25z');

@$core.Deprecated('Use filterOrDescriptor instead')
const FilterOr$json = {
  '1': 'FilterOr',
  '2': [
    {
      '1': 'conditions',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.Filter',
      '10': 'conditions'
    },
  ],
};

/// Descriptor for `FilterOr`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List filterOrDescriptor = $convert.base64Decode(
    'CghGaWx0ZXJPchIyCgpjb25kaXRpb25zGAEgAygLMhIuaHlwZXJzcGFjZS5GaWx0ZXJSCmNvbm'
    'RpdGlvbnM=');

@$core.Deprecated('Use filterNotDescriptor instead')
const FilterNot$json = {
  '1': 'FilterNot',
  '2': [
    {
      '1': 'condition',
      '3': 1,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.Filter',
      '10': 'condition'
    },
  ],
};

/// Descriptor for `FilterNot`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List filterNotDescriptor = $convert.base64Decode(
    'CglGaWx0ZXJOb3QSMAoJY29uZGl0aW9uGAEgASgLMhIuaHlwZXJzcGFjZS5GaWx0ZXJSCWNvbm'
    'RpdGlvbg==');

@$core.Deprecated('Use matchDescriptor instead')
const Match$json = {
  '1': 'Match',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 9, '10': 'value'},
  ],
};

/// Descriptor for `Match`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List matchDescriptor = $convert.base64Decode(
    'CgVNYXRjaBIQCgNrZXkYASABKAlSA2tleRIUCgV2YWx1ZRgCIAEoCVIFdmFsdWU=');

@$core.Deprecated('Use prefixDescriptor instead')
const Prefix$json = {
  '1': 'Prefix',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'prefix', '3': 2, '4': 1, '5': 9, '10': 'prefix'},
  ],
};

/// Descriptor for `Prefix`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List prefixDescriptor = $convert.base64Decode(
    'CgZQcmVmaXgSEAoDa2V5GAEgASgJUgNrZXkSFgoGcHJlZml4GAIgASgJUgZwcmVmaXg=');

@$core.Deprecated('Use rangeDescriptor instead')
const Range$json = {
  '1': 'Range',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'gte', '3': 2, '4': 1, '5': 3, '9': 0, '10': 'gte', '17': true},
    {'1': 'lte', '3': 3, '4': 1, '5': 3, '9': 1, '10': 'lte', '17': true},
    {
      '1': 'gte_f64',
      '3': 4,
      '4': 1,
      '5': 1,
      '9': 2,
      '10': 'gteF64',
      '17': true
    },
    {
      '1': 'lte_f64',
      '3': 5,
      '4': 1,
      '5': 1,
      '9': 3,
      '10': 'lteF64',
      '17': true
    },
  ],
  '8': [
    {'1': '_gte'},
    {'1': '_lte'},
    {'1': '_gte_f64'},
    {'1': '_lte_f64'},
  ],
};

/// Descriptor for `Range`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List rangeDescriptor = $convert.base64Decode(
    'CgVSYW5nZRIQCgNrZXkYASABKAlSA2tleRIVCgNndGUYAiABKANIAFIDZ3RliAEBEhUKA2x0ZR'
    'gDIAEoA0gBUgNsdGWIAQESHAoHZ3RlX2Y2NBgEIAEoAUgCUgZndGVGNjSIAQESHAoHbHRlX2Y2'
    'NBgFIAEoAUgDUgZsdGVGNjSIAQFCBgoEX2d0ZUIGCgRfbHRlQgoKCF9ndGVfZjY0QgoKCF9sdG'
    'VfZjY0');

@$core.Deprecated('Use inConeDescriptor instead')
const InCone$json = {
  '1': 'InCone',
  '2': [
    {'1': 'axes', '3': 1, '4': 3, '5': 1, '10': 'axes'},
    {'1': 'apertures', '3': 2, '4': 3, '5': 1, '10': 'apertures'},
    {'1': 'cen', '3': 3, '4': 1, '5': 1, '10': 'cen'},
  ],
};

/// Descriptor for `InCone`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List inConeDescriptor = $convert.base64Decode(
    'CgZJbkNvbmUSEgoEYXhlcxgBIAMoAVIEYXhlcxIcCglhcGVydHVyZXMYAiADKAFSCWFwZXJ0dX'
    'JlcxIQCgNjZW4YAyABKAFSA2Nlbg==');

@$core.Deprecated('Use inBoxDescriptor instead')
const InBox$json = {
  '1': 'InBox',
  '2': [
    {'1': 'min_bounds', '3': 1, '4': 3, '5': 1, '10': 'minBounds'},
    {'1': 'max_bounds', '3': 2, '4': 3, '5': 1, '10': 'maxBounds'},
  ],
};

/// Descriptor for `InBox`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List inBoxDescriptor = $convert.base64Decode(
    'CgVJbkJveBIdCgptaW5fYm91bmRzGAEgAygBUgltaW5Cb3VuZHMSHQoKbWF4X2JvdW5kcxgCIA'
    'MoAVIJbWF4Qm91bmRz');

@$core.Deprecated('Use inBallDescriptor instead')
const InBall$json = {
  '1': 'InBall',
  '2': [
    {'1': 'center', '3': 1, '4': 3, '5': 1, '10': 'center'},
    {'1': 'radius', '3': 2, '4': 1, '5': 1, '10': 'radius'},
  ],
};

/// Descriptor for `InBall`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List inBallDescriptor = $convert.base64Decode(
    'CgZJbkJhbGwSFgoGY2VudGVyGAEgAygBUgZjZW50ZXISFgoGcmFkaXVzGAIgASgBUgZyYWRpdX'
    'M=');

@$core.Deprecated('Use searchResponseDescriptor instead')
const SearchResponse$json = {
  '1': 'SearchResponse',
  '2': [
    {
      '1': 'results',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.SearchResult',
      '10': 'results'
    },
  ],
};

/// Descriptor for `SearchResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List searchResponseDescriptor = $convert.base64Decode(
    'Cg5TZWFyY2hSZXNwb25zZRIyCgdyZXN1bHRzGAEgAygLMhguaHlwZXJzcGFjZS5TZWFyY2hSZX'
    'N1bHRSB3Jlc3VsdHM=');

@$core.Deprecated('Use batchSearchRequestDescriptor instead')
const BatchSearchRequest$json = {
  '1': 'BatchSearchRequest',
  '2': [
    {
      '1': 'searches',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.SearchRequest',
      '10': 'searches'
    },
  ],
};

/// Descriptor for `BatchSearchRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List batchSearchRequestDescriptor = $convert.base64Decode(
    'ChJCYXRjaFNlYXJjaFJlcXVlc3QSNQoIc2VhcmNoZXMYASADKAsyGS5oeXBlcnNwYWNlLlNlYX'
    'JjaFJlcXVlc3RSCHNlYXJjaGVz');

@$core.Deprecated('Use batchSearchResponseDescriptor instead')
const BatchSearchResponse$json = {
  '1': 'BatchSearchResponse',
  '2': [
    {
      '1': 'responses',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.SearchResponse',
      '10': 'responses'
    },
  ],
};

/// Descriptor for `BatchSearchResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List batchSearchResponseDescriptor = $convert.base64Decode(
    'ChNCYXRjaFNlYXJjaFJlc3BvbnNlEjgKCXJlc3BvbnNlcxgBIAMoCzIaLmh5cGVyc3BhY2UuU2'
    'VhcmNoUmVzcG9uc2VSCXJlc3BvbnNlcw==');

@$core.Deprecated('Use searchMultiCollectionRequestDescriptor instead')
const SearchMultiCollectionRequest$json = {
  '1': 'SearchMultiCollectionRequest',
  '2': [
    {'1': 'collections', '3': 1, '4': 3, '5': 9, '10': 'collections'},
    {'1': 'vector', '3': 2, '4': 3, '5': 1, '10': 'vector'},
    {'1': 'top_k', '3': 3, '4': 1, '5': 13, '10': 'topK'},
    {'1': 'vector_f32', '3': 4, '4': 3, '5': 2, '10': 'vectorF32'},
    {
      '1': 'ef_search',
      '3': 5,
      '4': 1,
      '5': 13,
      '9': 0,
      '10': 'efSearch',
      '17': true
    },
  ],
  '8': [
    {'1': '_ef_search'},
  ],
};

/// Descriptor for `SearchMultiCollectionRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List searchMultiCollectionRequestDescriptor = $convert.base64Decode(
    'ChxTZWFyY2hNdWx0aUNvbGxlY3Rpb25SZXF1ZXN0EiAKC2NvbGxlY3Rpb25zGAEgAygJUgtjb2'
    'xsZWN0aW9ucxIWCgZ2ZWN0b3IYAiADKAFSBnZlY3RvchITCgV0b3BfaxgDIAEoDVIEdG9wSxId'
    'Cgp2ZWN0b3JfZjMyGAQgAygCUgl2ZWN0b3JGMzISIAoJZWZfc2VhcmNoGAUgASgNSABSCGVmU2'
    'VhcmNoiAEBQgwKCl9lZl9zZWFyY2g=');

@$core.Deprecated('Use searchMultiCollectionResponseDescriptor instead')
const SearchMultiCollectionResponse$json = {
  '1': 'SearchMultiCollectionResponse',
  '2': [
    {
      '1': 'responses',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.SearchMultiCollectionResponse.ResponsesEntry',
      '10': 'responses'
    },
  ],
  '3': [SearchMultiCollectionResponse_ResponsesEntry$json],
};

@$core.Deprecated('Use searchMultiCollectionResponseDescriptor instead')
const SearchMultiCollectionResponse_ResponsesEntry$json = {
  '1': 'ResponsesEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {
      '1': 'value',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.SearchResponse',
      '10': 'value'
    },
  ],
  '7': {'7': true},
};

/// Descriptor for `SearchMultiCollectionResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List searchMultiCollectionResponseDescriptor = $convert.base64Decode(
    'Ch1TZWFyY2hNdWx0aUNvbGxlY3Rpb25SZXNwb25zZRJWCglyZXNwb25zZXMYASADKAsyOC5oeX'
    'BlcnNwYWNlLlNlYXJjaE11bHRpQ29sbGVjdGlvblJlc3BvbnNlLlJlc3BvbnNlc0VudHJ5Ugly'
    'ZXNwb25zZXMaWAoOUmVzcG9uc2VzRW50cnkSEAoDa2V5GAEgASgJUgNrZXkSMAoFdmFsdWUYAi'
    'ABKAsyGi5oeXBlcnNwYWNlLlNlYXJjaFJlc3BvbnNlUgV2YWx1ZToCOAE=');

@$core.Deprecated('Use searchResultDescriptor instead')
const SearchResult$json = {
  '1': 'SearchResult',
  '2': [
    {'1': 'id', '3': 1, '4': 1, '5': 13, '10': 'id'},
    {'1': 'distance', '3': 2, '4': 1, '5': 1, '10': 'distance'},
    {
      '1': 'metadata',
      '3': 3,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.SearchResult.MetadataEntry',
      '10': 'metadata'
    },
    {
      '1': 'typed_metadata',
      '3': 4,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.SearchResult.TypedMetadataEntry',
      '10': 'typedMetadata'
    },
    {
      '1': 'payload',
      '3': 5,
      '4': 1,
      '5': 12,
      '9': 0,
      '10': 'payload',
      '17': true
    },
  ],
  '3': [SearchResult_MetadataEntry$json, SearchResult_TypedMetadataEntry$json],
  '8': [
    {'1': '_payload'},
  ],
};

@$core.Deprecated('Use searchResultDescriptor instead')
const SearchResult_MetadataEntry$json = {
  '1': 'MetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 9, '10': 'value'},
  ],
  '7': {'7': true},
};

@$core.Deprecated('Use searchResultDescriptor instead')
const SearchResult_TypedMetadataEntry$json = {
  '1': 'TypedMetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {
      '1': 'value',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.MetadataValue',
      '10': 'value'
    },
  ],
  '7': {'7': true},
};

/// Descriptor for `SearchResult`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List searchResultDescriptor = $convert.base64Decode(
    'CgxTZWFyY2hSZXN1bHQSDgoCaWQYASABKA1SAmlkEhoKCGRpc3RhbmNlGAIgASgBUghkaXN0YW'
    '5jZRJCCghtZXRhZGF0YRgDIAMoCzImLmh5cGVyc3BhY2UuU2VhcmNoUmVzdWx0Lk1ldGFkYXRh'
    'RW50cnlSCG1ldGFkYXRhElIKDnR5cGVkX21ldGFkYXRhGAQgAygLMisuaHlwZXJzcGFjZS5TZW'
    'FyY2hSZXN1bHQuVHlwZWRNZXRhZGF0YUVudHJ5Ug10eXBlZE1ldGFkYXRhEh0KB3BheWxvYWQY'
    'BSABKAxIAFIHcGF5bG9hZIgBARo7Cg1NZXRhZGF0YUVudHJ5EhAKA2tleRgBIAEoCVIDa2V5Eh'
    'QKBXZhbHVlGAIgASgJUgV2YWx1ZToCOAEaWwoSVHlwZWRNZXRhZGF0YUVudHJ5EhAKA2tleRgB'
    'IAEoCVIDa2V5Ei8KBXZhbHVlGAIgASgLMhkuaHlwZXJzcGFjZS5NZXRhZGF0YVZhbHVlUgV2YW'
    'x1ZToCOAFCCgoIX3BheWxvYWQ=');

@$core.Deprecated('Use getNodeRequestDescriptor instead')
const GetNodeRequest$json = {
  '1': 'GetNodeRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'id', '3': 2, '4': 1, '5': 13, '10': 'id'},
    {'1': 'layer', '3': 3, '4': 1, '5': 13, '10': 'layer'},
  ],
};

/// Descriptor for `GetNodeRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List getNodeRequestDescriptor = $convert.base64Decode(
    'Cg5HZXROb2RlUmVxdWVzdBIeCgpjb2xsZWN0aW9uGAEgASgJUgpjb2xsZWN0aW9uEg4KAmlkGA'
    'IgASgNUgJpZBIUCgVsYXllchgDIAEoDVIFbGF5ZXI=');

@$core.Deprecated('Use graphNodeDescriptor instead')
const GraphNode$json = {
  '1': 'GraphNode',
  '2': [
    {'1': 'id', '3': 1, '4': 1, '5': 13, '10': 'id'},
    {'1': 'layer', '3': 2, '4': 1, '5': 13, '10': 'layer'},
    {'1': 'neighbors', '3': 3, '4': 3, '5': 13, '10': 'neighbors'},
    {
      '1': 'metadata',
      '3': 4,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.GraphNode.MetadataEntry',
      '10': 'metadata'
    },
    {
      '1': 'typed_metadata',
      '3': 5,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.GraphNode.TypedMetadataEntry',
      '10': 'typedMetadata'
    },
    {
      '1': 'edge_types',
      '3': 6,
      '4': 3,
      '5': 14,
      '6': '.hyperspace.EdgeType',
      '10': 'edgeTypes'
    },
  ],
  '3': [GraphNode_MetadataEntry$json, GraphNode_TypedMetadataEntry$json],
};

@$core.Deprecated('Use graphNodeDescriptor instead')
const GraphNode_MetadataEntry$json = {
  '1': 'MetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 9, '10': 'value'},
  ],
  '7': {'7': true},
};

@$core.Deprecated('Use graphNodeDescriptor instead')
const GraphNode_TypedMetadataEntry$json = {
  '1': 'TypedMetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {
      '1': 'value',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.MetadataValue',
      '10': 'value'
    },
  ],
  '7': {'7': true},
};

/// Descriptor for `GraphNode`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List graphNodeDescriptor = $convert.base64Decode(
    'CglHcmFwaE5vZGUSDgoCaWQYASABKA1SAmlkEhQKBWxheWVyGAIgASgNUgVsYXllchIcCgluZW'
    'lnaGJvcnMYAyADKA1SCW5laWdoYm9ycxI/CghtZXRhZGF0YRgEIAMoCzIjLmh5cGVyc3BhY2Uu'
    'R3JhcGhOb2RlLk1ldGFkYXRhRW50cnlSCG1ldGFkYXRhEk8KDnR5cGVkX21ldGFkYXRhGAUgAy'
    'gLMiguaHlwZXJzcGFjZS5HcmFwaE5vZGUuVHlwZWRNZXRhZGF0YUVudHJ5Ug10eXBlZE1ldGFk'
    'YXRhEjMKCmVkZ2VfdHlwZXMYBiADKA4yFC5oeXBlcnNwYWNlLkVkZ2VUeXBlUgllZGdlVHlwZX'
    'MaOwoNTWV0YWRhdGFFbnRyeRIQCgNrZXkYASABKAlSA2tleRIUCgV2YWx1ZRgCIAEoCVIFdmFs'
    'dWU6AjgBGlsKElR5cGVkTWV0YWRhdGFFbnRyeRIQCgNrZXkYASABKAlSA2tleRIvCgV2YWx1ZR'
    'gCIAEoCzIZLmh5cGVyc3BhY2UuTWV0YWRhdGFWYWx1ZVIFdmFsdWU6AjgB');

@$core.Deprecated('Use getNeighborsRequestDescriptor instead')
const GetNeighborsRequest$json = {
  '1': 'GetNeighborsRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'id', '3': 2, '4': 1, '5': 13, '10': 'id'},
    {'1': 'layer', '3': 3, '4': 1, '5': 13, '10': 'layer'},
    {'1': 'limit', '3': 4, '4': 1, '5': 13, '10': 'limit'},
    {'1': 'offset', '3': 5, '4': 1, '5': 13, '10': 'offset'},
  ],
};

/// Descriptor for `GetNeighborsRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List getNeighborsRequestDescriptor = $convert.base64Decode(
    'ChNHZXROZWlnaGJvcnNSZXF1ZXN0Eh4KCmNvbGxlY3Rpb24YASABKAlSCmNvbGxlY3Rpb24SDg'
    'oCaWQYAiABKA1SAmlkEhQKBWxheWVyGAMgASgNUgVsYXllchIUCgVsaW1pdBgEIAEoDVIFbGlt'
    'aXQSFgoGb2Zmc2V0GAUgASgNUgZvZmZzZXQ=');

@$core.Deprecated('Use getNeighborsResponseDescriptor instead')
const GetNeighborsResponse$json = {
  '1': 'GetNeighborsResponse',
  '2': [
    {
      '1': 'neighbors',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.GraphNode',
      '10': 'neighbors'
    },
    {'1': 'edge_weights', '3': 2, '4': 3, '5': 1, '10': 'edgeWeights'},
  ],
};

/// Descriptor for `GetNeighborsResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List getNeighborsResponseDescriptor = $convert.base64Decode(
    'ChRHZXROZWlnaGJvcnNSZXNwb25zZRIzCgluZWlnaGJvcnMYASADKAsyFS5oeXBlcnNwYWNlLk'
    'dyYXBoTm9kZVIJbmVpZ2hib3JzEiEKDGVkZ2Vfd2VpZ2h0cxgCIAMoAVILZWRnZVdlaWdodHM=');

@$core.Deprecated('Use traverseRequestDescriptor instead')
const TraverseRequest$json = {
  '1': 'TraverseRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'start_id', '3': 2, '4': 1, '5': 13, '10': 'startId'},
    {'1': 'max_depth', '3': 3, '4': 1, '5': 13, '10': 'maxDepth'},
    {'1': 'max_nodes', '3': 4, '4': 1, '5': 13, '10': 'maxNodes'},
    {'1': 'layer', '3': 5, '4': 1, '5': 13, '10': 'layer'},
    {
      '1': 'filter',
      '3': 6,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.TraverseRequest.FilterEntry',
      '10': 'filter'
    },
    {
      '1': 'filters',
      '3': 7,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.Filter',
      '10': 'filters'
    },
    {
      '1': 'traversal_mode',
      '3': 8,
      '4': 1,
      '5': 14,
      '6': '.hyperspace.TraversalMode',
      '10': 'traversalMode'
    },
    {'1': 'breadth_limit', '3': 9, '4': 1, '5': 13, '10': 'breadthLimit'},
  ],
  '3': [TraverseRequest_FilterEntry$json],
};

@$core.Deprecated('Use traverseRequestDescriptor instead')
const TraverseRequest_FilterEntry$json = {
  '1': 'FilterEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 9, '10': 'value'},
  ],
  '7': {'7': true},
};

/// Descriptor for `TraverseRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List traverseRequestDescriptor = $convert.base64Decode(
    'Cg9UcmF2ZXJzZVJlcXVlc3QSHgoKY29sbGVjdGlvbhgBIAEoCVIKY29sbGVjdGlvbhIZCghzdG'
    'FydF9pZBgCIAEoDVIHc3RhcnRJZBIbCgltYXhfZGVwdGgYAyABKA1SCG1heERlcHRoEhsKCW1h'
    'eF9ub2RlcxgEIAEoDVIIbWF4Tm9kZXMSFAoFbGF5ZXIYBSABKA1SBWxheWVyEj8KBmZpbHRlch'
    'gGIAMoCzInLmh5cGVyc3BhY2UuVHJhdmVyc2VSZXF1ZXN0LkZpbHRlckVudHJ5UgZmaWx0ZXIS'
    'LAoHZmlsdGVycxgHIAMoCzISLmh5cGVyc3BhY2UuRmlsdGVyUgdmaWx0ZXJzEkAKDnRyYXZlcn'
    'NhbF9tb2RlGAggASgOMhkuaHlwZXJzcGFjZS5UcmF2ZXJzYWxNb2RlUg10cmF2ZXJzYWxNb2Rl'
    'EiMKDWJyZWFkdGhfbGltaXQYCSABKA1SDGJyZWFkdGhMaW1pdBo5CgtGaWx0ZXJFbnRyeRIQCg'
    'NrZXkYASABKAlSA2tleRIUCgV2YWx1ZRgCIAEoCVIFdmFsdWU6AjgB');

@$core.Deprecated('Use traverseResponseDescriptor instead')
const TraverseResponse$json = {
  '1': 'TraverseResponse',
  '2': [
    {
      '1': 'nodes',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.GraphNode',
      '10': 'nodes'
    },
  ],
};

/// Descriptor for `TraverseResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List traverseResponseDescriptor = $convert.base64Decode(
    'ChBUcmF2ZXJzZVJlc3BvbnNlEisKBW5vZGVzGAEgAygLMhUuaHlwZXJzcGFjZS5HcmFwaE5vZG'
    'VSBW5vZGVz');

@$core.Deprecated('Use getSubsumptionTreeRequestDescriptor instead')
const GetSubsumptionTreeRequest$json = {
  '1': 'GetSubsumptionTreeRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'root_id', '3': 2, '4': 1, '5': 13, '10': 'rootId'},
    {'1': 'max_depth', '3': 3, '4': 1, '5': 13, '10': 'maxDepth'},
  ],
};

/// Descriptor for `GetSubsumptionTreeRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List getSubsumptionTreeRequestDescriptor = $convert.base64Decode(
    'ChlHZXRTdWJzdW1wdGlvblRyZWVSZXF1ZXN0Eh4KCmNvbGxlY3Rpb24YASABKAlSCmNvbGxlY3'
    'Rpb24SFwoHcm9vdF9pZBgCIAEoDVIGcm9vdElkEhsKCW1heF9kZXB0aBgDIAEoDVIIbWF4RGVw'
    'dGg=');

@$core.Deprecated('Use getSubsumptionTreeResponseDescriptor instead')
const GetSubsumptionTreeResponse$json = {
  '1': 'GetSubsumptionTreeResponse',
  '2': [
    {
      '1': 'nodes',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.GraphNode',
      '10': 'nodes'
    },
  ],
};

/// Descriptor for `GetSubsumptionTreeResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List getSubsumptionTreeResponseDescriptor =
    $convert.base64Decode(
        'ChpHZXRTdWJzdW1wdGlvblRyZWVSZXNwb25zZRIrCgVub2RlcxgBIAMoCzIVLmh5cGVyc3BhY2'
        'UuR3JhcGhOb2RlUgVub2Rlcw==');

@$core.Deprecated('Use findSemanticClustersRequestDescriptor instead')
const FindSemanticClustersRequest$json = {
  '1': 'FindSemanticClustersRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'layer', '3': 2, '4': 1, '5': 13, '10': 'layer'},
    {'1': 'min_cluster_size', '3': 3, '4': 1, '5': 13, '10': 'minClusterSize'},
    {'1': 'max_clusters', '3': 4, '4': 1, '5': 13, '10': 'maxClusters'},
    {'1': 'max_nodes', '3': 5, '4': 1, '5': 13, '10': 'maxNodes'},
  ],
};

/// Descriptor for `FindSemanticClustersRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List findSemanticClustersRequestDescriptor = $convert.base64Decode(
    'ChtGaW5kU2VtYW50aWNDbHVzdGVyc1JlcXVlc3QSHgoKY29sbGVjdGlvbhgBIAEoCVIKY29sbG'
    'VjdGlvbhIUCgVsYXllchgCIAEoDVIFbGF5ZXISKAoQbWluX2NsdXN0ZXJfc2l6ZRgDIAEoDVIO'
    'bWluQ2x1c3RlclNpemUSIQoMbWF4X2NsdXN0ZXJzGAQgASgNUgttYXhDbHVzdGVycxIbCgltYX'
    'hfbm9kZXMYBSABKA1SCG1heE5vZGVz');

@$core.Deprecated('Use getConceptParentsRequestDescriptor instead')
const GetConceptParentsRequest$json = {
  '1': 'GetConceptParentsRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'id', '3': 2, '4': 1, '5': 13, '10': 'id'},
    {'1': 'layer', '3': 3, '4': 1, '5': 13, '10': 'layer'},
    {'1': 'limit', '3': 4, '4': 1, '5': 13, '10': 'limit'},
  ],
};

/// Descriptor for `GetConceptParentsRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List getConceptParentsRequestDescriptor = $convert.base64Decode(
    'ChhHZXRDb25jZXB0UGFyZW50c1JlcXVlc3QSHgoKY29sbGVjdGlvbhgBIAEoCVIKY29sbGVjdG'
    'lvbhIOCgJpZBgCIAEoDVICaWQSFAoFbGF5ZXIYAyABKA1SBWxheWVyEhQKBWxpbWl0GAQgASgN'
    'UgVsaW1pdA==');

@$core.Deprecated('Use getConceptParentsResponseDescriptor instead')
const GetConceptParentsResponse$json = {
  '1': 'GetConceptParentsResponse',
  '2': [
    {
      '1': 'parents',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.GraphNode',
      '10': 'parents'
    },
  ],
};

/// Descriptor for `GetConceptParentsResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List getConceptParentsResponseDescriptor =
    $convert.base64Decode(
        'ChlHZXRDb25jZXB0UGFyZW50c1Jlc3BvbnNlEi8KB3BhcmVudHMYASADKAsyFS5oeXBlcnNwYW'
        'NlLkdyYXBoTm9kZVIHcGFyZW50cw==');

@$core.Deprecated('Use graphClusterDescriptor instead')
const GraphCluster$json = {
  '1': 'GraphCluster',
  '2': [
    {'1': 'node_ids', '3': 1, '4': 3, '5': 13, '10': 'nodeIds'},
  ],
};

/// Descriptor for `GraphCluster`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List graphClusterDescriptor = $convert
    .base64Decode('CgxHcmFwaENsdXN0ZXISGQoIbm9kZV9pZHMYASADKA1SB25vZGVJZHM=');

@$core.Deprecated('Use findSemanticClustersResponseDescriptor instead')
const FindSemanticClustersResponse$json = {
  '1': 'FindSemanticClustersResponse',
  '2': [
    {
      '1': 'clusters',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.GraphCluster',
      '10': 'clusters'
    },
  ],
};

/// Descriptor for `FindSemanticClustersResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List findSemanticClustersResponseDescriptor =
    $convert.base64Decode(
        'ChxGaW5kU2VtYW50aWNDbHVzdGVyc1Jlc3BvbnNlEjQKCGNsdXN0ZXJzGAEgAygLMhguaHlwZX'
        'JzcGFjZS5HcmFwaENsdXN0ZXJSCGNsdXN0ZXJz');

@$core.Deprecated('Use edgeItemDescriptor instead')
const EdgeItem$json = {
  '1': 'EdgeItem',
  '2': [
    {'1': 'source_id', '3': 1, '4': 1, '5': 13, '10': 'sourceId'},
    {'1': 'target_id', '3': 2, '4': 1, '5': 13, '10': 'targetId'},
    {'1': 'relation', '3': 3, '4': 1, '5': 9, '10': 'relation'},
    {'1': 'weight', '3': 4, '4': 1, '5': 2, '10': 'weight'},
  ],
};

/// Descriptor for `EdgeItem`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List edgeItemDescriptor = $convert.base64Decode(
    'CghFZGdlSXRlbRIbCglzb3VyY2VfaWQYASABKA1SCHNvdXJjZUlkEhsKCXRhcmdldF9pZBgCIA'
    'EoDVIIdGFyZ2V0SWQSGgoIcmVsYXRpb24YAyABKAlSCHJlbGF0aW9uEhYKBndlaWdodBgEIAEo'
    'AlIGd2VpZ2h0');

@$core.Deprecated('Use linkRequestDescriptor instead')
const LinkRequest$json = {
  '1': 'LinkRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {
      '1': 'edge',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.EdgeItem',
      '10': 'edge'
    },
  ],
};

/// Descriptor for `LinkRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List linkRequestDescriptor = $convert.base64Decode(
    'CgtMaW5rUmVxdWVzdBIeCgpjb2xsZWN0aW9uGAEgASgJUgpjb2xsZWN0aW9uEigKBGVkZ2UYAi'
    'ABKAsyFC5oeXBlcnNwYWNlLkVkZ2VJdGVtUgRlZGdl');

@$core.Deprecated('Use linkBatchRequestDescriptor instead')
const LinkBatchRequest$json = {
  '1': 'LinkBatchRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {
      '1': 'edges',
      '3': 2,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.EdgeItem',
      '10': 'edges'
    },
  ],
};

/// Descriptor for `LinkBatchRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List linkBatchRequestDescriptor = $convert.base64Decode(
    'ChBMaW5rQmF0Y2hSZXF1ZXN0Eh4KCmNvbGxlY3Rpb24YASABKAlSCmNvbGxlY3Rpb24SKgoFZW'
    'RnZXMYAiADKAsyFC5oeXBlcnNwYWNlLkVkZ2VJdGVtUgVlZGdlcw==');

@$core.Deprecated('Use linkBatchResponseDescriptor instead')
const LinkBatchResponse$json = {
  '1': 'LinkBatchResponse',
  '2': [
    {'1': 'success', '3': 1, '4': 1, '5': 8, '10': 'success'},
    {'1': 'edges_linked', '3': 2, '4': 1, '5': 4, '10': 'edgesLinked'},
  ],
};

/// Descriptor for `LinkBatchResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List linkBatchResponseDescriptor = $convert.base64Decode(
    'ChFMaW5rQmF0Y2hSZXNwb25zZRIYCgdzdWNjZXNzGAEgASgIUgdzdWNjZXNzEiEKDGVkZ2VzX2'
    'xpbmtlZBgCIAEoBFILZWRnZXNMaW5rZWQ=');

@$core.Deprecated('Use unlinkRequestDescriptor instead')
const UnlinkRequest$json = {
  '1': 'UnlinkRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'source_id', '3': 2, '4': 1, '5': 13, '10': 'sourceId'},
    {'1': 'target_id', '3': 3, '4': 1, '5': 13, '10': 'targetId'},
    {'1': 'relation', '3': 4, '4': 1, '5': 9, '10': 'relation'},
  ],
};

/// Descriptor for `UnlinkRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List unlinkRequestDescriptor = $convert.base64Decode(
    'Cg1VbmxpbmtSZXF1ZXN0Eh4KCmNvbGxlY3Rpb24YASABKAlSCmNvbGxlY3Rpb24SGwoJc291cm'
    'NlX2lkGAIgASgNUghzb3VyY2VJZBIbCgl0YXJnZXRfaWQYAyABKA1SCHRhcmdldElkEhoKCHJl'
    'bGF0aW9uGAQgASgJUghyZWxhdGlvbg==');

@$core.Deprecated('Use metadataInductionRuleProtoDescriptor instead')
const MetadataInductionRuleProto$json = {
  '1': 'MetadataInductionRuleProto',
  '2': [
    {'1': 'field', '3': 1, '4': 1, '5': 9, '10': 'field'},
    {'1': 'rule_type', '3': 2, '4': 1, '5': 9, '10': 'ruleType'},
    {
      '1': 'target_field',
      '3': 3,
      '4': 1,
      '5': 9,
      '9': 0,
      '10': 'targetField',
      '17': true
    },
    {'1': 'relation', '3': 4, '4': 1, '5': 9, '10': 'relation'},
    {'1': 'weight', '3': 5, '4': 1, '5': 2, '9': 1, '10': 'weight', '17': true},
  ],
  '8': [
    {'1': '_target_field'},
    {'1': '_weight'},
  ],
};

/// Descriptor for `MetadataInductionRuleProto`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List metadataInductionRuleProtoDescriptor = $convert.base64Decode(
    'ChpNZXRhZGF0YUluZHVjdGlvblJ1bGVQcm90bxIUCgVmaWVsZBgBIAEoCVIFZmllbGQSGwoJcn'
    'VsZV90eXBlGAIgASgJUghydWxlVHlwZRImCgx0YXJnZXRfZmllbGQYAyABKAlIAFILdGFyZ2V0'
    'RmllbGSIAQESGgoIcmVsYXRpb24YBCABKAlSCHJlbGF0aW9uEhsKBndlaWdodBgFIAEoAkgBUg'
    'Z3ZWlnaHSIAQFCDwoNX3RhcmdldF9maWVsZEIJCgdfd2VpZ2h0');

@$core.Deprecated('Use induceEdgesRequestDescriptor instead')
const InduceEdgesRequest$json = {
  '1': 'InduceEdgesRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {
      '1': 'rules',
      '3': 2,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.MetadataInductionRuleProto',
      '10': 'rules'
    },
  ],
};

/// Descriptor for `InduceEdgesRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List induceEdgesRequestDescriptor = $convert.base64Decode(
    'ChJJbmR1Y2VFZGdlc1JlcXVlc3QSHgoKY29sbGVjdGlvbhgBIAEoCVIKY29sbGVjdGlvbhI8Cg'
    'VydWxlcxgCIAMoCzImLmh5cGVyc3BhY2UuTWV0YWRhdGFJbmR1Y3Rpb25SdWxlUHJvdG9SBXJ1'
    'bGVz');

@$core.Deprecated('Use induceEdgesResponseDescriptor instead')
const InduceEdgesResponse$json = {
  '1': 'InduceEdgesResponse',
  '2': [
    {'1': 'success', '3': 1, '4': 1, '5': 8, '10': 'success'},
    {'1': 'edges_created', '3': 2, '4': 1, '5': 4, '10': 'edgesCreated'},
  ],
};

/// Descriptor for `InduceEdgesResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List induceEdgesResponseDescriptor = $convert.base64Decode(
    'ChNJbmR1Y2VFZGdlc1Jlc3BvbnNlEhgKB3N1Y2Nlc3MYASABKAhSB3N1Y2Nlc3MSIwoNZWRnZX'
    'NfY3JlYXRlZBgCIAEoBFIMZWRnZXNDcmVhdGVk');

@$core.Deprecated('Use metadataValueDescriptor instead')
const MetadataValue$json = {
  '1': 'MetadataValue',
  '2': [
    {'1': 'string_value', '3': 1, '4': 1, '5': 9, '9': 0, '10': 'stringValue'},
    {'1': 'int_value', '3': 2, '4': 1, '5': 3, '9': 0, '10': 'intValue'},
    {'1': 'double_value', '3': 3, '4': 1, '5': 1, '9': 0, '10': 'doubleValue'},
    {'1': 'bool_value', '3': 4, '4': 1, '5': 8, '9': 0, '10': 'boolValue'},
  ],
  '8': [
    {'1': 'kind'},
  ],
};

/// Descriptor for `MetadataValue`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List metadataValueDescriptor = $convert.base64Decode(
    'Cg1NZXRhZGF0YVZhbHVlEiMKDHN0cmluZ192YWx1ZRgBIAEoCUgAUgtzdHJpbmdWYWx1ZRIdCg'
    'lpbnRfdmFsdWUYAiABKANIAFIIaW50VmFsdWUSIwoMZG91YmxlX3ZhbHVlGAMgASgBSABSC2Rv'
    'dWJsZVZhbHVlEh8KCmJvb2xfdmFsdWUYBCABKAhIAFIJYm9vbFZhbHVlQgYKBGtpbmQ=');

@$core.Deprecated('Use eventSubscriptionRequestDescriptor instead')
const EventSubscriptionRequest$json = {
  '1': 'EventSubscriptionRequest',
  '2': [
    {
      '1': 'types',
      '3': 1,
      '4': 3,
      '5': 14,
      '6': '.hyperspace.EventType',
      '10': 'types'
    },
    {
      '1': 'collection',
      '3': 2,
      '4': 1,
      '5': 9,
      '9': 0,
      '10': 'collection',
      '17': true
    },
  ],
  '8': [
    {'1': '_collection'},
  ],
};

/// Descriptor for `EventSubscriptionRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List eventSubscriptionRequestDescriptor = $convert.base64Decode(
    'ChhFdmVudFN1YnNjcmlwdGlvblJlcXVlc3QSKwoFdHlwZXMYASADKA4yFS5oeXBlcnNwYWNlLk'
    'V2ZW50VHlwZVIFdHlwZXMSIwoKY29sbGVjdGlvbhgCIAEoCUgAUgpjb2xsZWN0aW9uiAEBQg0K'
    'C19jb2xsZWN0aW9u');

@$core.Deprecated('Use vectorInsertedEventDescriptor instead')
const VectorInsertedEvent$json = {
  '1': 'VectorInsertedEvent',
  '2': [
    {'1': 'id', '3': 1, '4': 1, '5': 13, '10': 'id'},
    {'1': 'collection', '3': 2, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'logical_clock', '3': 3, '4': 1, '5': 4, '10': 'logicalClock'},
    {'1': 'origin_node_id', '3': 4, '4': 1, '5': 9, '10': 'originNodeId'},
    {
      '1': 'metadata',
      '3': 5,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.VectorInsertedEvent.MetadataEntry',
      '10': 'metadata'
    },
    {
      '1': 'typed_metadata',
      '3': 6,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.VectorInsertedEvent.TypedMetadataEntry',
      '10': 'typedMetadata'
    },
  ],
  '3': [
    VectorInsertedEvent_MetadataEntry$json,
    VectorInsertedEvent_TypedMetadataEntry$json
  ],
};

@$core.Deprecated('Use vectorInsertedEventDescriptor instead')
const VectorInsertedEvent_MetadataEntry$json = {
  '1': 'MetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 9, '10': 'value'},
  ],
  '7': {'7': true},
};

@$core.Deprecated('Use vectorInsertedEventDescriptor instead')
const VectorInsertedEvent_TypedMetadataEntry$json = {
  '1': 'TypedMetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {
      '1': 'value',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.MetadataValue',
      '10': 'value'
    },
  ],
  '7': {'7': true},
};

/// Descriptor for `VectorInsertedEvent`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List vectorInsertedEventDescriptor = $convert.base64Decode(
    'ChNWZWN0b3JJbnNlcnRlZEV2ZW50Eg4KAmlkGAEgASgNUgJpZBIeCgpjb2xsZWN0aW9uGAIgAS'
    'gJUgpjb2xsZWN0aW9uEiMKDWxvZ2ljYWxfY2xvY2sYAyABKARSDGxvZ2ljYWxDbG9jaxIkCg5v'
    'cmlnaW5fbm9kZV9pZBgEIAEoCVIMb3JpZ2luTm9kZUlkEkkKCG1ldGFkYXRhGAUgAygLMi0uaH'
    'lwZXJzcGFjZS5WZWN0b3JJbnNlcnRlZEV2ZW50Lk1ldGFkYXRhRW50cnlSCG1ldGFkYXRhElkK'
    'DnR5cGVkX21ldGFkYXRhGAYgAygLMjIuaHlwZXJzcGFjZS5WZWN0b3JJbnNlcnRlZEV2ZW50Ll'
    'R5cGVkTWV0YWRhdGFFbnRyeVINdHlwZWRNZXRhZGF0YRo7Cg1NZXRhZGF0YUVudHJ5EhAKA2tl'
    'eRgBIAEoCVIDa2V5EhQKBXZhbHVlGAIgASgJUgV2YWx1ZToCOAEaWwoSVHlwZWRNZXRhZGF0YU'
    'VudHJ5EhAKA2tleRgBIAEoCVIDa2V5Ei8KBXZhbHVlGAIgASgLMhkuaHlwZXJzcGFjZS5NZXRh'
    'ZGF0YVZhbHVlUgV2YWx1ZToCOAE=');

@$core.Deprecated('Use trajectoryStepEventDescriptor instead')
const TrajectoryStepEvent$json = {
  '1': 'TrajectoryStepEvent',
  '2': [
    {'1': 'id', '3': 1, '4': 1, '5': 13, '10': 'id'},
    {'1': 'collection', '3': 2, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'x', '3': 3, '4': 1, '5': 2, '10': 'x'},
    {'1': 'y', '3': 4, '4': 1, '5': 2, '10': 'y'},
    {
      '1': 'metadata',
      '3': 5,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.TrajectoryStepEvent.MetadataEntry',
      '10': 'metadata'
    },
  ],
  '3': [TrajectoryStepEvent_MetadataEntry$json],
};

@$core.Deprecated('Use trajectoryStepEventDescriptor instead')
const TrajectoryStepEvent_MetadataEntry$json = {
  '1': 'MetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 9, '10': 'value'},
  ],
  '7': {'7': true},
};

/// Descriptor for `TrajectoryStepEvent`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List trajectoryStepEventDescriptor = $convert.base64Decode(
    'ChNUcmFqZWN0b3J5U3RlcEV2ZW50Eg4KAmlkGAEgASgNUgJpZBIeCgpjb2xsZWN0aW9uGAIgAS'
    'gJUgpjb2xsZWN0aW9uEgwKAXgYAyABKAJSAXgSDAoBeRgEIAEoAlIBeRJJCghtZXRhZGF0YRgF'
    'IAMoCzItLmh5cGVyc3BhY2UuVHJhamVjdG9yeVN0ZXBFdmVudC5NZXRhZGF0YUVudHJ5UghtZX'
    'RhZGF0YRo7Cg1NZXRhZGF0YUVudHJ5EhAKA2tleRgBIAEoCVIDa2V5EhQKBXZhbHVlGAIgASgJ'
    'UgV2YWx1ZToCOAE=');

@$core.Deprecated('Use vectorDeletedEventDescriptor instead')
const VectorDeletedEvent$json = {
  '1': 'VectorDeletedEvent',
  '2': [
    {'1': 'id', '3': 1, '4': 1, '5': 13, '10': 'id'},
    {'1': 'collection', '3': 2, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'logical_clock', '3': 3, '4': 1, '5': 4, '10': 'logicalClock'},
    {'1': 'origin_node_id', '3': 4, '4': 1, '5': 9, '10': 'originNodeId'},
  ],
};

/// Descriptor for `VectorDeletedEvent`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List vectorDeletedEventDescriptor = $convert.base64Decode(
    'ChJWZWN0b3JEZWxldGVkRXZlbnQSDgoCaWQYASABKA1SAmlkEh4KCmNvbGxlY3Rpb24YAiABKA'
    'lSCmNvbGxlY3Rpb24SIwoNbG9naWNhbF9jbG9jaxgDIAEoBFIMbG9naWNhbENsb2NrEiQKDm9y'
    'aWdpbl9ub2RlX2lkGAQgASgJUgxvcmlnaW5Ob2RlSWQ=');

@$core.Deprecated('Use eventMessageDescriptor instead')
const EventMessage$json = {
  '1': 'EventMessage',
  '2': [
    {
      '1': 'type',
      '3': 1,
      '4': 1,
      '5': 14,
      '6': '.hyperspace.EventType',
      '10': 'type'
    },
    {
      '1': 'vector_inserted',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.VectorInsertedEvent',
      '9': 0,
      '10': 'vectorInserted'
    },
    {
      '1': 'vector_deleted',
      '3': 3,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.VectorDeletedEvent',
      '9': 0,
      '10': 'vectorDeleted'
    },
    {
      '1': 'trajectory_step',
      '3': 4,
      '4': 1,
      '5': 11,
      '6': '.hyperspace.TrajectoryStepEvent',
      '9': 0,
      '10': 'trajectoryStep'
    },
  ],
  '8': [
    {'1': 'payload'},
  ],
};

/// Descriptor for `EventMessage`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List eventMessageDescriptor = $convert.base64Decode(
    'CgxFdmVudE1lc3NhZ2USKQoEdHlwZRgBIAEoDjIVLmh5cGVyc3BhY2UuRXZlbnRUeXBlUgR0eX'
    'BlEkoKD3ZlY3Rvcl9pbnNlcnRlZBgCIAEoCzIfLmh5cGVyc3BhY2UuVmVjdG9ySW5zZXJ0ZWRF'
    'dmVudEgAUg52ZWN0b3JJbnNlcnRlZBJHCg52ZWN0b3JfZGVsZXRlZBgDIAEoCzIeLmh5cGVyc3'
    'BhY2UuVmVjdG9yRGVsZXRlZEV2ZW50SABSDXZlY3RvckRlbGV0ZWQSSgoPdHJhamVjdG9yeV9z'
    'dGVwGAQgASgLMh8uaHlwZXJzcGFjZS5UcmFqZWN0b3J5U3RlcEV2ZW50SABSDnRyYWplY3Rvcn'
    'lTdGVwQgkKB3BheWxvYWQ=');

@$core.Deprecated('Use emptyDescriptor instead')
const Empty$json = {
  '1': 'Empty',
};

/// Descriptor for `Empty`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List emptyDescriptor =
    $convert.base64Decode('CgVFbXB0eQ==');

@$core.Deprecated('Use statusResponseDescriptor instead')
const StatusResponse$json = {
  '1': 'StatusResponse',
  '2': [
    {'1': 'status', '3': 1, '4': 1, '5': 9, '10': 'status'},
  ],
};

/// Descriptor for `StatusResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List statusResponseDescriptor = $convert
    .base64Decode('Cg5TdGF0dXNSZXNwb25zZRIWCgZzdGF0dXMYASABKAlSBnN0YXR1cw==');

@$core.Deprecated('Use monitorRequestDescriptor instead')
const MonitorRequest$json = {
  '1': 'MonitorRequest',
};

/// Descriptor for `MonitorRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List monitorRequestDescriptor =
    $convert.base64Decode('Cg5Nb25pdG9yUmVxdWVzdA==');

@$core.Deprecated('Use systemStatsDescriptor instead')
const SystemStats$json = {
  '1': 'SystemStats',
  '2': [
    {
      '1': 'total_collections',
      '3': 1,
      '4': 1,
      '5': 4,
      '10': 'totalCollections'
    },
    {'1': 'total_vectors', '3': 2, '4': 1, '5': 4, '10': 'totalVectors'},
    {'1': 'total_memory_mb', '3': 3, '4': 1, '5': 1, '10': 'totalMemoryMb'},
    {'1': 'qps', '3': 4, '4': 1, '5': 1, '10': 'qps'},
  ],
};

/// Descriptor for `SystemStats`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List systemStatsDescriptor = $convert.base64Decode(
    'CgtTeXN0ZW1TdGF0cxIrChF0b3RhbF9jb2xsZWN0aW9ucxgBIAEoBFIQdG90YWxDb2xsZWN0aW'
    '9ucxIjCg10b3RhbF92ZWN0b3JzGAIgASgEUgx0b3RhbFZlY3RvcnMSJgoPdG90YWxfbWVtb3J5'
    'X21iGAMgASgBUg10b3RhbE1lbW9yeU1iEhAKA3FwcxgEIAEoAVIDcXBz');

@$core.Deprecated('Use digestRequestDescriptor instead')
const DigestRequest$json = {
  '1': 'DigestRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
  ],
};

/// Descriptor for `DigestRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List digestRequestDescriptor = $convert.base64Decode(
    'Cg1EaWdlc3RSZXF1ZXN0Eh4KCmNvbGxlY3Rpb24YASABKAlSCmNvbGxlY3Rpb24=');

@$core.Deprecated('Use digestResponseDescriptor instead')
const DigestResponse$json = {
  '1': 'DigestResponse',
  '2': [
    {'1': 'logical_clock', '3': 1, '4': 1, '5': 4, '10': 'logicalClock'},
    {'1': 'state_hash', '3': 2, '4': 1, '5': 4, '10': 'stateHash'},
    {'1': 'buckets', '3': 3, '4': 3, '5': 4, '10': 'buckets'},
    {'1': 'count', '3': 4, '4': 1, '5': 4, '10': 'count'},
  ],
};

/// Descriptor for `DigestResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List digestResponseDescriptor = $convert.base64Decode(
    'Cg5EaWdlc3RSZXNwb25zZRIjCg1sb2dpY2FsX2Nsb2NrGAEgASgEUgxsb2dpY2FsQ2xvY2sSHQ'
    'oKc3RhdGVfaGFzaBgCIAEoBFIJc3RhdGVIYXNoEhgKB2J1Y2tldHMYAyADKARSB2J1Y2tldHMS'
    'FAoFY291bnQYBCABKARSBWNvdW50');

@$core.Deprecated('Use syncHandshakeRequestDescriptor instead')
const SyncHandshakeRequest$json = {
  '1': 'SyncHandshakeRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'client_buckets', '3': 2, '4': 3, '5': 4, '10': 'clientBuckets'},
    {
      '1': 'client_logical_clock',
      '3': 3,
      '4': 1,
      '5': 4,
      '10': 'clientLogicalClock'
    },
    {'1': 'client_count', '3': 4, '4': 1, '5': 4, '10': 'clientCount'},
  ],
};

/// Descriptor for `SyncHandshakeRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List syncHandshakeRequestDescriptor = $convert.base64Decode(
    'ChRTeW5jSGFuZHNoYWtlUmVxdWVzdBIeCgpjb2xsZWN0aW9uGAEgASgJUgpjb2xsZWN0aW9uEi'
    'UKDmNsaWVudF9idWNrZXRzGAIgAygEUg1jbGllbnRCdWNrZXRzEjAKFGNsaWVudF9sb2dpY2Fs'
    'X2Nsb2NrGAMgASgEUhJjbGllbnRMb2dpY2FsQ2xvY2sSIQoMY2xpZW50X2NvdW50GAQgASgEUg'
    'tjbGllbnRDb3VudA==');

@$core.Deprecated('Use diffBucketDescriptor instead')
const DiffBucket$json = {
  '1': 'DiffBucket',
  '2': [
    {'1': 'bucket_index', '3': 1, '4': 1, '5': 13, '10': 'bucketIndex'},
    {'1': 'server_hash', '3': 2, '4': 1, '5': 4, '10': 'serverHash'},
    {'1': 'client_hash', '3': 3, '4': 1, '5': 4, '10': 'clientHash'},
  ],
};

/// Descriptor for `DiffBucket`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List diffBucketDescriptor = $convert.base64Decode(
    'CgpEaWZmQnVja2V0EiEKDGJ1Y2tldF9pbmRleBgBIAEoDVILYnVja2V0SW5kZXgSHwoLc2Vydm'
    'VyX2hhc2gYAiABKARSCnNlcnZlckhhc2gSHwoLY2xpZW50X2hhc2gYAyABKARSCmNsaWVudEhh'
    'c2g=');

@$core.Deprecated('Use syncHandshakeResponseDescriptor instead')
const SyncHandshakeResponse$json = {
  '1': 'SyncHandshakeResponse',
  '2': [
    {
      '1': 'diff_buckets',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.DiffBucket',
      '10': 'diffBuckets'
    },
    {
      '1': 'server_logical_clock',
      '3': 2,
      '4': 1,
      '5': 4,
      '10': 'serverLogicalClock'
    },
    {'1': 'server_count', '3': 3, '4': 1, '5': 4, '10': 'serverCount'},
    {'1': 'in_sync', '3': 4, '4': 1, '5': 8, '10': 'inSync'},
  ],
};

/// Descriptor for `SyncHandshakeResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List syncHandshakeResponseDescriptor = $convert.base64Decode(
    'ChVTeW5jSGFuZHNoYWtlUmVzcG9uc2USOQoMZGlmZl9idWNrZXRzGAEgAygLMhYuaHlwZXJzcG'
    'FjZS5EaWZmQnVja2V0UgtkaWZmQnVja2V0cxIwChRzZXJ2ZXJfbG9naWNhbF9jbG9jaxgCIAEo'
    'BFISc2VydmVyTG9naWNhbENsb2NrEiEKDHNlcnZlcl9jb3VudBgDIAEoBFILc2VydmVyQ291bn'
    'QSFwoHaW5fc3luYxgEIAEoCFIGaW5TeW5j');

@$core.Deprecated('Use syncPullRequestDescriptor instead')
const SyncPullRequest$json = {
  '1': 'SyncPullRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'bucket_indices', '3': 2, '4': 3, '5': 13, '10': 'bucketIndices'},
  ],
};

/// Descriptor for `SyncPullRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List syncPullRequestDescriptor = $convert.base64Decode(
    'Cg9TeW5jUHVsbFJlcXVlc3QSHgoKY29sbGVjdGlvbhgBIAEoCVIKY29sbGVjdGlvbhIlCg5idW'
    'NrZXRfaW5kaWNlcxgCIAMoDVINYnVja2V0SW5kaWNlcw==');

@$core.Deprecated('Use syncVectorDataDescriptor instead')
const SyncVectorData$json = {
  '1': 'SyncVectorData',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'id', '3': 2, '4': 1, '5': 13, '10': 'id'},
    {'1': 'vector', '3': 3, '4': 3, '5': 1, '10': 'vector'},
    {
      '1': 'metadata',
      '3': 4,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.SyncVectorData.MetadataEntry',
      '10': 'metadata'
    },
    {'1': 'bucket_index', '3': 5, '4': 1, '5': 13, '10': 'bucketIndex'},
  ],
  '3': [SyncVectorData_MetadataEntry$json],
};

@$core.Deprecated('Use syncVectorDataDescriptor instead')
const SyncVectorData_MetadataEntry$json = {
  '1': 'MetadataEntry',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 9, '10': 'value'},
  ],
  '7': {'7': true},
};

/// Descriptor for `SyncVectorData`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List syncVectorDataDescriptor = $convert.base64Decode(
    'Cg5TeW5jVmVjdG9yRGF0YRIeCgpjb2xsZWN0aW9uGAEgASgJUgpjb2xsZWN0aW9uEg4KAmlkGA'
    'IgASgNUgJpZBIWCgZ2ZWN0b3IYAyADKAFSBnZlY3RvchJECghtZXRhZGF0YRgEIAMoCzIoLmh5'
    'cGVyc3BhY2UuU3luY1ZlY3RvckRhdGEuTWV0YWRhdGFFbnRyeVIIbWV0YWRhdGESIQoMYnVja2'
    'V0X2luZGV4GAUgASgNUgtidWNrZXRJbmRleBo7Cg1NZXRhZGF0YUVudHJ5EhAKA2tleRgBIAEo'
    'CVIDa2V5EhQKBXZhbHVlGAIgASgJUgV2YWx1ZToCOAE=');

@$core.Deprecated('Use syncPushResponseDescriptor instead')
const SyncPushResponse$json = {
  '1': 'SyncPushResponse',
  '2': [
    {'1': 'accepted', '3': 1, '4': 1, '5': 13, '10': 'accepted'},
    {'1': 'rejected', '3': 2, '4': 1, '5': 13, '10': 'rejected'},
    {'1': 'duplicates', '3': 3, '4': 1, '5': 13, '10': 'duplicates'},
  ],
};

/// Descriptor for `SyncPushResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List syncPushResponseDescriptor = $convert.base64Decode(
    'ChBTeW5jUHVzaFJlc3BvbnNlEhoKCGFjY2VwdGVkGAEgASgNUghhY2NlcHRlZBIaCghyZWplY3'
    'RlZBgCIAEoDVIIcmVqZWN0ZWQSHgoKZHVwbGljYXRlcxgDIAEoDVIKZHVwbGljYXRlcw==');

@$core.Deprecated('Use freezeCollectionRequestDescriptor instead')
const FreezeCollectionRequest$json = {
  '1': 'FreezeCollectionRequest',
  '2': [
    {'1': 'name', '3': 1, '4': 1, '5': 9, '10': 'name'},
  ],
};

/// Descriptor for `FreezeCollectionRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List freezeCollectionRequestDescriptor =
    $convert.base64Decode(
        'ChdGcmVlemVDb2xsZWN0aW9uUmVxdWVzdBISCgRuYW1lGAEgASgJUgRuYW1l');

@$core.Deprecated('Use unfreezeCollectionRequestDescriptor instead')
const UnfreezeCollectionRequest$json = {
  '1': 'UnfreezeCollectionRequest',
  '2': [
    {'1': 'name', '3': 1, '4': 1, '5': 9, '10': 'name'},
  ],
};

/// Descriptor for `UnfreezeCollectionRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List unfreezeCollectionRequestDescriptor =
    $convert.base64Decode(
        'ChlVbmZyZWV6ZUNvbGxlY3Rpb25SZXF1ZXN0EhIKBG5hbWUYASABKAlSBG5hbWU=');

@$core.Deprecated('Use verifyGenerationRequestDescriptor instead')
const VerifyGenerationRequest$json = {
  '1': 'VerifyGenerationRequest',
  '2': [
    {'1': 'collection', '3': 1, '4': 1, '5': 9, '10': 'collection'},
    {'1': 'llm_answer', '3': 2, '4': 1, '5': 9, '10': 'llmAnswer'},
    {'1': 'context_ids', '3': 3, '4': 3, '5': 9, '10': 'contextIds'},
    {
      '1': 'max_distance_threshold',
      '3': 4,
      '4': 1,
      '5': 1,
      '9': 0,
      '10': 'maxDistanceThreshold',
      '17': true
    },
    {
      '1': 'check_geodesic',
      '3': 5,
      '4': 1,
      '5': 8,
      '9': 1,
      '10': 'checkGeodesic',
      '17': true
    },
  ],
  '8': [
    {'1': '_max_distance_threshold'},
    {'1': '_check_geodesic'},
  ],
};

/// Descriptor for `VerifyGenerationRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List verifyGenerationRequestDescriptor = $convert.base64Decode(
    'ChdWZXJpZnlHZW5lcmF0aW9uUmVxdWVzdBIeCgpjb2xsZWN0aW9uGAEgASgJUgpjb2xsZWN0aW'
    '9uEh0KCmxsbV9hbnN3ZXIYAiABKAlSCWxsbUFuc3dlchIfCgtjb250ZXh0X2lkcxgDIAMoCVIK'
    'Y29udGV4dElkcxI5ChZtYXhfZGlzdGFuY2VfdGhyZXNob2xkGAQgASgBSABSFG1heERpc3Rhbm'
    'NlVGhyZXNob2xkiAEBEioKDmNoZWNrX2dlb2Rlc2ljGAUgASgISAFSDWNoZWNrR2VvZGVzaWOI'
    'AQFCGQoXX21heF9kaXN0YW5jZV90aHJlc2hvbGRCEQoPX2NoZWNrX2dlb2Rlc2lj');

@$core.Deprecated('Use verifyGenerationResponseDescriptor instead')
const VerifyGenerationResponse$json = {
  '1': 'VerifyGenerationResponse',
  '2': [
    {'1': 'trust_score', '3': 1, '4': 1, '5': 1, '10': 'trustScore'},
    {'1': 'is_valid', '3': 2, '4': 1, '5': 8, '10': 'isValid'},
    {'1': 'min_distance', '3': 3, '4': 1, '5': 1, '10': 'minDistance'},
    {'1': 'avg_distance', '3': 4, '4': 1, '5': 1, '10': 'avgDistance'},
    {
      '1': 'geodesic_distance',
      '3': 5,
      '4': 1,
      '5': 1,
      '10': 'geodesicDistance'
    },
    {'1': 'geodesic_hops', '3': 6, '4': 1, '5': 13, '10': 'geodesicHops'},
    {'1': 'cone_satisfied', '3': 7, '4': 1, '5': 8, '10': 'coneSatisfied'},
    {'1': 'details', '3': 8, '4': 1, '5': 9, '10': 'details'},
    {
      '1': 'resolved_context_ids',
      '3': 9,
      '4': 3,
      '5': 13,
      '10': 'resolvedContextIds'
    },
  ],
};

/// Descriptor for `VerifyGenerationResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List verifyGenerationResponseDescriptor = $convert.base64Decode(
    'ChhWZXJpZnlHZW5lcmF0aW9uUmVzcG9uc2USHwoLdHJ1c3Rfc2NvcmUYASABKAFSCnRydXN0U2'
    'NvcmUSGQoIaXNfdmFsaWQYAiABKAhSB2lzVmFsaWQSIQoMbWluX2Rpc3RhbmNlGAMgASgBUgtt'
    'aW5EaXN0YW5jZRIhCgxhdmdfZGlzdGFuY2UYBCABKAFSC2F2Z0Rpc3RhbmNlEisKEWdlb2Rlc2'
    'ljX2Rpc3RhbmNlGAUgASgBUhBnZW9kZXNpY0Rpc3RhbmNlEiMKDWdlb2Rlc2ljX2hvcHMYBiAB'
    'KA1SDGdlb2Rlc2ljSG9wcxIlCg5jb25lX3NhdGlzZmllZBgHIAEoCFINY29uZVNhdGlzZmllZB'
    'IYCgdkZXRhaWxzGAggASgJUgdkZXRhaWxzEjAKFHJlc29sdmVkX2NvbnRleHRfaWRzGAkgAygN'
    'UhJyZXNvbHZlZENvbnRleHRJZHM=');

@$core.Deprecated('Use extensionRequestDescriptor instead')
const ExtensionRequest$json = {
  '1': 'ExtensionRequest',
  '2': [
    {'1': 'plugin', '3': 1, '4': 1, '5': 9, '10': 'plugin'},
    {'1': 'method', '3': 2, '4': 1, '5': 9, '10': 'method'},
    {
      '1': 'collection',
      '3': 3,
      '4': 1,
      '5': 9,
      '9': 0,
      '10': 'collection',
      '17': true
    },
    {'1': 'json_payload', '3': 4, '4': 1, '5': 9, '10': 'jsonPayload'},
  ],
  '8': [
    {'1': '_collection'},
  ],
};

/// Descriptor for `ExtensionRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List extensionRequestDescriptor = $convert.base64Decode(
    'ChBFeHRlbnNpb25SZXF1ZXN0EhYKBnBsdWdpbhgBIAEoCVIGcGx1Z2luEhYKBm1ldGhvZBgCIA'
    'EoCVIGbWV0aG9kEiMKCmNvbGxlY3Rpb24YAyABKAlIAFIKY29sbGVjdGlvbogBARIhCgxqc29u'
    'X3BheWxvYWQYBCABKAlSC2pzb25QYXlsb2FkQg0KC19jb2xsZWN0aW9u');

@$core.Deprecated('Use extensionResponseDescriptor instead')
const ExtensionResponse$json = {
  '1': 'ExtensionResponse',
  '2': [
    {'1': 'success', '3': 1, '4': 1, '5': 8, '10': 'success'},
    {'1': 'json_result', '3': 2, '4': 1, '5': 9, '10': 'jsonResult'},
    {'1': 'error', '3': 3, '4': 1, '5': 9, '10': 'error'},
  ],
};

/// Descriptor for `ExtensionResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List extensionResponseDescriptor = $convert.base64Decode(
    'ChFFeHRlbnNpb25SZXNwb25zZRIYCgdzdWNjZXNzGAEgASgIUgdzdWNjZXNzEh8KC2pzb25fcm'
    'VzdWx0GAIgASgJUgpqc29uUmVzdWx0EhQKBWVycm9yGAMgASgJUgVlcnJvcg==');

@$core.Deprecated('Use extensionProcedureInfoDescriptor instead')
const ExtensionProcedureInfo$json = {
  '1': 'ExtensionProcedureInfo',
  '2': [
    {'1': 'name', '3': 1, '4': 1, '5': 9, '10': 'name'},
    {'1': 'description', '3': 2, '4': 1, '5': 9, '10': 'description'},
    {
      '1': 'requires_collection',
      '3': 3,
      '4': 1,
      '5': 8,
      '10': 'requiresCollection'
    },
    {'1': 'input_schema_json', '3': 4, '4': 1, '5': 9, '10': 'inputSchemaJson'},
    {
      '1': 'output_schema_json',
      '3': 5,
      '4': 1,
      '5': 9,
      '10': 'outputSchemaJson'
    },
  ],
};

/// Descriptor for `ExtensionProcedureInfo`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List extensionProcedureInfoDescriptor = $convert.base64Decode(
    'ChZFeHRlbnNpb25Qcm9jZWR1cmVJbmZvEhIKBG5hbWUYASABKAlSBG5hbWUSIAoLZGVzY3JpcH'
    'Rpb24YAiABKAlSC2Rlc2NyaXB0aW9uEi8KE3JlcXVpcmVzX2NvbGxlY3Rpb24YAyABKAhSEnJl'
    'cXVpcmVzQ29sbGVjdGlvbhIqChFpbnB1dF9zY2hlbWFfanNvbhgEIAEoCVIPaW5wdXRTY2hlbW'
    'FKc29uEiwKEm91dHB1dF9zY2hlbWFfanNvbhgFIAEoCVIQb3V0cHV0U2NoZW1hSnNvbg==');

@$core.Deprecated('Use extensionInfoDescriptor instead')
const ExtensionInfo$json = {
  '1': 'ExtensionInfo',
  '2': [
    {'1': 'name', '3': 1, '4': 1, '5': 9, '10': 'name'},
    {'1': 'version', '3': 2, '4': 1, '5': 9, '10': 'version'},
    {'1': 'author', '3': 3, '4': 1, '5': 9, '10': 'author'},
    {'1': 'description', '3': 4, '4': 1, '5': 9, '10': 'description'},
    {'1': 'runtime', '3': 5, '4': 1, '5': 9, '10': 'runtime'},
    {'1': 'hooks', '3': 6, '4': 3, '5': 9, '10': 'hooks'},
    {
      '1': 'procedures',
      '3': 7,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.ExtensionProcedureInfo',
      '10': 'procedures'
    },
  ],
};

/// Descriptor for `ExtensionInfo`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List extensionInfoDescriptor = $convert.base64Decode(
    'Cg1FeHRlbnNpb25JbmZvEhIKBG5hbWUYASABKAlSBG5hbWUSGAoHdmVyc2lvbhgCIAEoCVIHdm'
    'Vyc2lvbhIWCgZhdXRob3IYAyABKAlSBmF1dGhvchIgCgtkZXNjcmlwdGlvbhgEIAEoCVILZGVz'
    'Y3JpcHRpb24SGAoHcnVudGltZRgFIAEoCVIHcnVudGltZRIUCgVob29rcxgGIAMoCVIFaG9va3'
    'MSQgoKcHJvY2VkdXJlcxgHIAMoCzIiLmh5cGVyc3BhY2UuRXh0ZW5zaW9uUHJvY2VkdXJlSW5m'
    'b1IKcHJvY2VkdXJlcw==');

@$core.Deprecated('Use listExtensionsResponseDescriptor instead')
const ListExtensionsResponse$json = {
  '1': 'ListExtensionsResponse',
  '2': [
    {'1': 'pdk_version', '3': 1, '4': 1, '5': 9, '10': 'pdkVersion'},
    {
      '1': 'supported_metrics',
      '3': 2,
      '4': 3,
      '5': 9,
      '10': 'supportedMetrics'
    },
    {
      '1': 'extensions',
      '3': 3,
      '4': 3,
      '5': 11,
      '6': '.hyperspace.ExtensionInfo',
      '10': 'extensions'
    },
  ],
};

/// Descriptor for `ListExtensionsResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List listExtensionsResponseDescriptor = $convert.base64Decode(
    'ChZMaXN0RXh0ZW5zaW9uc1Jlc3BvbnNlEh8KC3Bka192ZXJzaW9uGAEgASgJUgpwZGtWZXJzaW'
    '9uEisKEXN1cHBvcnRlZF9tZXRyaWNzGAIgAygJUhBzdXBwb3J0ZWRNZXRyaWNzEjkKCmV4dGVu'
    'c2lvbnMYAyADKAsyGS5oeXBlcnNwYWNlLkV4dGVuc2lvbkluZm9SCmV4dGVuc2lvbnM=');
