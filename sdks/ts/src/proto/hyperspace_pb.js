// source: hyperspace.proto
/**
 * @fileoverview
 * @enhanceable
 * @suppress {missingRequire} reports error on implicit type usages.
 * @suppress {messageConventions} JS Compiler reports an error if a variable or
 *     field starts with 'MSG_' and isn't a translatable message.
 * @public
 */
// GENERATED CODE -- DO NOT EDIT!
/* eslint-disable */
// @ts-nocheck

var jspb = require('google-protobuf');
var goog = jspb;
var global = (function() {
  if (this) { return this; }
  if (typeof window !== 'undefined') { return window; }
  if (typeof global !== 'undefined') { return global; }
  if (typeof self !== 'undefined') { return self; }
  return Function('return this')();
}.call(null));

goog.exportSymbol('proto.hyperspace.BatchInsertRequest', null, global);
goog.exportSymbol('proto.hyperspace.BatchSearchRequest', null, global);
goog.exportSymbol('proto.hyperspace.BatchSearchResponse', null, global);
goog.exportSymbol('proto.hyperspace.Bm25Options', null, global);
goog.exportSymbol('proto.hyperspace.CollectionComponent', null, global);
goog.exportSymbol('proto.hyperspace.CollectionSchema', null, global);
goog.exportSymbol('proto.hyperspace.CollectionStatsRequest', null, global);
goog.exportSymbol('proto.hyperspace.CollectionStatsResponse', null, global);
goog.exportSymbol('proto.hyperspace.CollectionSummary', null, global);
goog.exportSymbol('proto.hyperspace.ConfigUpdate', null, global);
goog.exportSymbol('proto.hyperspace.CountRequest', null, global);
goog.exportSymbol('proto.hyperspace.CountResponse', null, global);
goog.exportSymbol('proto.hyperspace.CreateCollectionOp', null, global);
goog.exportSymbol('proto.hyperspace.CreateCollectionRequest', null, global);
goog.exportSymbol('proto.hyperspace.DeleteCollectionOp', null, global);
goog.exportSymbol('proto.hyperspace.DeleteCollectionRequest', null, global);
goog.exportSymbol('proto.hyperspace.DeleteOp', null, global);
goog.exportSymbol('proto.hyperspace.DeleteRequest', null, global);
goog.exportSymbol('proto.hyperspace.DeleteResponse', null, global);
goog.exportSymbol('proto.hyperspace.DiffBucket', null, global);
goog.exportSymbol('proto.hyperspace.DigestRequest', null, global);
goog.exportSymbol('proto.hyperspace.DigestResponse', null, global);
goog.exportSymbol('proto.hyperspace.DurabilityLevel', null, global);
goog.exportSymbol('proto.hyperspace.EdgeItem', null, global);
goog.exportSymbol('proto.hyperspace.EdgeType', null, global);
goog.exportSymbol('proto.hyperspace.Empty', null, global);
goog.exportSymbol('proto.hyperspace.EventMessage', null, global);
goog.exportSymbol('proto.hyperspace.EventMessage.PayloadCase', null, global);
goog.exportSymbol('proto.hyperspace.EventSubscriptionRequest', null, global);
goog.exportSymbol('proto.hyperspace.EventType', null, global);
goog.exportSymbol('proto.hyperspace.ExtensionInfo', null, global);
goog.exportSymbol('proto.hyperspace.ExtensionProcedureInfo', null, global);
goog.exportSymbol('proto.hyperspace.ExtensionRequest', null, global);
goog.exportSymbol('proto.hyperspace.ExtensionResponse', null, global);
goog.exportSymbol('proto.hyperspace.Filter', null, global);
goog.exportSymbol('proto.hyperspace.Filter.ConditionCase', null, global);
goog.exportSymbol('proto.hyperspace.FilterAnd', null, global);
goog.exportSymbol('proto.hyperspace.FilterNot', null, global);
goog.exportSymbol('proto.hyperspace.FilterOr', null, global);
goog.exportSymbol('proto.hyperspace.FindSemanticClustersRequest', null, global);
goog.exportSymbol('proto.hyperspace.FindSemanticClustersResponse', null, global);
goog.exportSymbol('proto.hyperspace.FreezeCollectionRequest', null, global);
goog.exportSymbol('proto.hyperspace.GetConceptParentsRequest', null, global);
goog.exportSymbol('proto.hyperspace.GetConceptParentsResponse', null, global);
goog.exportSymbol('proto.hyperspace.GetNeighborsRequest', null, global);
goog.exportSymbol('proto.hyperspace.GetNeighborsResponse', null, global);
goog.exportSymbol('proto.hyperspace.GetNodeRequest', null, global);
goog.exportSymbol('proto.hyperspace.GetPointsRequest', null, global);
goog.exportSymbol('proto.hyperspace.GetPointsResponse', null, global);
goog.exportSymbol('proto.hyperspace.GetSubsumptionTreeRequest', null, global);
goog.exportSymbol('proto.hyperspace.GetSubsumptionTreeResponse', null, global);
goog.exportSymbol('proto.hyperspace.GraphCluster', null, global);
goog.exportSymbol('proto.hyperspace.GraphNode', null, global);
goog.exportSymbol('proto.hyperspace.HealthCheckResponse', null, global);
goog.exportSymbol('proto.hyperspace.InBall', null, global);
goog.exportSymbol('proto.hyperspace.InBox', null, global);
goog.exportSymbol('proto.hyperspace.InCone', null, global);
goog.exportSymbol('proto.hyperspace.InduceEdgesRequest', null, global);
goog.exportSymbol('proto.hyperspace.InduceEdgesResponse', null, global);
goog.exportSymbol('proto.hyperspace.InsertOp', null, global);
goog.exportSymbol('proto.hyperspace.InsertRequest', null, global);
goog.exportSymbol('proto.hyperspace.InsertResponse', null, global);
goog.exportSymbol('proto.hyperspace.InsertTextRequest', null, global);
goog.exportSymbol('proto.hyperspace.LinkBatchRequest', null, global);
goog.exportSymbol('proto.hyperspace.LinkBatchResponse', null, global);
goog.exportSymbol('proto.hyperspace.LinkRequest', null, global);
goog.exportSymbol('proto.hyperspace.ListCollectionsResponse', null, global);
goog.exportSymbol('proto.hyperspace.ListExtensionsResponse', null, global);
goog.exportSymbol('proto.hyperspace.Match', null, global);
goog.exportSymbol('proto.hyperspace.MetadataInductionRuleProto', null, global);
goog.exportSymbol('proto.hyperspace.MetadataValue', null, global);
goog.exportSymbol('proto.hyperspace.MetadataValue.KindCase', null, global);
goog.exportSymbol('proto.hyperspace.MonitorRequest', null, global);
goog.exportSymbol('proto.hyperspace.MrlLayer', null, global);
goog.exportSymbol('proto.hyperspace.Prefix', null, global);
goog.exportSymbol('proto.hyperspace.QuantizationConfig', null, global);
goog.exportSymbol('proto.hyperspace.QuantizationMode', null, global);
goog.exportSymbol('proto.hyperspace.Range', null, global);
goog.exportSymbol('proto.hyperspace.RebuildIndexRequest', null, global);
goog.exportSymbol('proto.hyperspace.ReconsolidationRequest', null, global);
goog.exportSymbol('proto.hyperspace.ReplicationLog', null, global);
goog.exportSymbol('proto.hyperspace.ReplicationLog.OperationCase', null, global);
goog.exportSymbol('proto.hyperspace.ReplicationRequest', null, global);
goog.exportSymbol('proto.hyperspace.ScrollRequest', null, global);
goog.exportSymbol('proto.hyperspace.ScrollResponse', null, global);
goog.exportSymbol('proto.hyperspace.SearchMultiCollectionRequest', null, global);
goog.exportSymbol('proto.hyperspace.SearchMultiCollectionResponse', null, global);
goog.exportSymbol('proto.hyperspace.SearchRequest', null, global);
goog.exportSymbol('proto.hyperspace.SearchResponse', null, global);
goog.exportSymbol('proto.hyperspace.SearchResult', null, global);
goog.exportSymbol('proto.hyperspace.SearchTextRequest', null, global);
goog.exportSymbol('proto.hyperspace.StatusResponse', null, global);
goog.exportSymbol('proto.hyperspace.SyncHandshakeRequest', null, global);
goog.exportSymbol('proto.hyperspace.SyncHandshakeResponse', null, global);
goog.exportSymbol('proto.hyperspace.SyncPullRequest', null, global);
goog.exportSymbol('proto.hyperspace.SyncPushResponse', null, global);
goog.exportSymbol('proto.hyperspace.SyncVectorData', null, global);
goog.exportSymbol('proto.hyperspace.SystemStats', null, global);
goog.exportSymbol('proto.hyperspace.TrajectoryStepEvent', null, global);
goog.exportSymbol('proto.hyperspace.TraversalMode', null, global);
goog.exportSymbol('proto.hyperspace.TraverseRequest', null, global);
goog.exportSymbol('proto.hyperspace.TraverseResponse', null, global);
goog.exportSymbol('proto.hyperspace.UnfreezeCollectionRequest', null, global);
goog.exportSymbol('proto.hyperspace.UnlinkRequest', null, global);
goog.exportSymbol('proto.hyperspace.UpdatePayloadRequest', null, global);
goog.exportSymbol('proto.hyperspace.VacuumFilterQuery', null, global);
goog.exportSymbol('proto.hyperspace.VectorComponent', null, global);
goog.exportSymbol('proto.hyperspace.VectorData', null, global);
goog.exportSymbol('proto.hyperspace.VectorDeletedEvent', null, global);
goog.exportSymbol('proto.hyperspace.VectorInsertedEvent', null, global);
goog.exportSymbol('proto.hyperspace.VectorizeRequest', null, global);
goog.exportSymbol('proto.hyperspace.VectorizeResponse', null, global);
goog.exportSymbol('proto.hyperspace.VerifyGenerationRequest', null, global);
goog.exportSymbol('proto.hyperspace.VerifyGenerationResponse', null, global);
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.ReplicationRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.ReplicationRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.ReplicationRequest.displayName = 'proto.hyperspace.ReplicationRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.ReplicationLog = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, proto.hyperspace.ReplicationLog.oneofGroups_);
};
goog.inherits(proto.hyperspace.ReplicationLog, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.ReplicationLog.displayName = 'proto.hyperspace.ReplicationLog';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.InsertOp = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.InsertOp.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.InsertOp, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.InsertOp.displayName = 'proto.hyperspace.InsertOp';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.CreateCollectionOp = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.CreateCollectionOp, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.CreateCollectionOp.displayName = 'proto.hyperspace.CreateCollectionOp';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.DeleteCollectionOp = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.DeleteCollectionOp, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.DeleteCollectionOp.displayName = 'proto.hyperspace.DeleteCollectionOp';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.DeleteOp = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.DeleteOp, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.DeleteOp.displayName = 'proto.hyperspace.DeleteOp';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.QuantizationConfig = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.QuantizationConfig, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.QuantizationConfig.displayName = 'proto.hyperspace.QuantizationConfig';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.CreateCollectionRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.CreateCollectionRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.CreateCollectionRequest.displayName = 'proto.hyperspace.CreateCollectionRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.VectorComponent = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.VectorComponent, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.VectorComponent.displayName = 'proto.hyperspace.VectorComponent';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.MrlLayer = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.MrlLayer, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.MrlLayer.displayName = 'proto.hyperspace.MrlLayer';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.CollectionSchema = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.CollectionSchema.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.CollectionSchema, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.CollectionSchema.displayName = 'proto.hyperspace.CollectionSchema';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.CollectionComponent = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.CollectionComponent, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.CollectionComponent.displayName = 'proto.hyperspace.CollectionComponent';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.DeleteCollectionRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.DeleteCollectionRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.DeleteCollectionRequest.displayName = 'proto.hyperspace.DeleteCollectionRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.CollectionSummary = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.CollectionSummary, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.CollectionSummary.displayName = 'proto.hyperspace.CollectionSummary';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.ListCollectionsResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.ListCollectionsResponse.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.ListCollectionsResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.ListCollectionsResponse.displayName = 'proto.hyperspace.ListCollectionsResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.CollectionStatsRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.CollectionStatsRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.CollectionStatsRequest.displayName = 'proto.hyperspace.CollectionStatsRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.CollectionStatsResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.CollectionStatsResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.CollectionStatsResponse.displayName = 'proto.hyperspace.CollectionStatsResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.RebuildIndexRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.RebuildIndexRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.RebuildIndexRequest.displayName = 'proto.hyperspace.RebuildIndexRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.ConfigUpdate = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.ConfigUpdate, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.ConfigUpdate.displayName = 'proto.hyperspace.ConfigUpdate';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.VacuumFilterQuery = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.VacuumFilterQuery, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.VacuumFilterQuery.displayName = 'proto.hyperspace.VacuumFilterQuery';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.ReconsolidationRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.ReconsolidationRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.ReconsolidationRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.ReconsolidationRequest.displayName = 'proto.hyperspace.ReconsolidationRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.InsertRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.InsertRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.InsertRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.InsertRequest.displayName = 'proto.hyperspace.InsertRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.VectorData = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.VectorData.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.VectorData, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.VectorData.displayName = 'proto.hyperspace.VectorData';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.BatchInsertRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.BatchInsertRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.BatchInsertRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.BatchInsertRequest.displayName = 'proto.hyperspace.BatchInsertRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.InsertTextRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.InsertTextRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.InsertTextRequest.displayName = 'proto.hyperspace.InsertTextRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.VectorizeRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.VectorizeRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.VectorizeRequest.displayName = 'proto.hyperspace.VectorizeRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.VectorizeResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.VectorizeResponse.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.VectorizeResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.VectorizeResponse.displayName = 'proto.hyperspace.VectorizeResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.SearchTextRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.SearchTextRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.SearchTextRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.SearchTextRequest.displayName = 'proto.hyperspace.SearchTextRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.Bm25Options = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.Bm25Options, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.Bm25Options.displayName = 'proto.hyperspace.Bm25Options';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.InsertResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.InsertResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.InsertResponse.displayName = 'proto.hyperspace.InsertResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.DeleteRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.DeleteRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.DeleteRequest.displayName = 'proto.hyperspace.DeleteRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.DeleteResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.DeleteResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.DeleteResponse.displayName = 'proto.hyperspace.DeleteResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.GetPointsRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.GetPointsRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.GetPointsRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.GetPointsRequest.displayName = 'proto.hyperspace.GetPointsRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.GetPointsResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.GetPointsResponse.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.GetPointsResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.GetPointsResponse.displayName = 'proto.hyperspace.GetPointsResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.UpdatePayloadRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.UpdatePayloadRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.UpdatePayloadRequest.displayName = 'proto.hyperspace.UpdatePayloadRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.ScrollRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.ScrollRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.ScrollRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.ScrollRequest.displayName = 'proto.hyperspace.ScrollRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.ScrollResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.ScrollResponse.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.ScrollResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.ScrollResponse.displayName = 'proto.hyperspace.ScrollResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.CountRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.CountRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.CountRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.CountRequest.displayName = 'proto.hyperspace.CountRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.CountResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.CountResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.CountResponse.displayName = 'proto.hyperspace.CountResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.HealthCheckResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.HealthCheckResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.HealthCheckResponse.displayName = 'proto.hyperspace.HealthCheckResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.SearchRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.SearchRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.SearchRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.SearchRequest.displayName = 'proto.hyperspace.SearchRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.Filter = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, proto.hyperspace.Filter.oneofGroups_);
};
goog.inherits(proto.hyperspace.Filter, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.Filter.displayName = 'proto.hyperspace.Filter';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.FilterAnd = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.FilterAnd.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.FilterAnd, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.FilterAnd.displayName = 'proto.hyperspace.FilterAnd';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.FilterOr = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.FilterOr.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.FilterOr, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.FilterOr.displayName = 'proto.hyperspace.FilterOr';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.FilterNot = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.FilterNot, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.FilterNot.displayName = 'proto.hyperspace.FilterNot';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.Match = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.Match, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.Match.displayName = 'proto.hyperspace.Match';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.Prefix = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.Prefix, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.Prefix.displayName = 'proto.hyperspace.Prefix';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.Range = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.Range, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.Range.displayName = 'proto.hyperspace.Range';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.InCone = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.InCone.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.InCone, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.InCone.displayName = 'proto.hyperspace.InCone';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.InBox = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.InBox.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.InBox, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.InBox.displayName = 'proto.hyperspace.InBox';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.InBall = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.InBall.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.InBall, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.InBall.displayName = 'proto.hyperspace.InBall';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.SearchResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.SearchResponse.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.SearchResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.SearchResponse.displayName = 'proto.hyperspace.SearchResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.BatchSearchRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.BatchSearchRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.BatchSearchRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.BatchSearchRequest.displayName = 'proto.hyperspace.BatchSearchRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.BatchSearchResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.BatchSearchResponse.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.BatchSearchResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.BatchSearchResponse.displayName = 'proto.hyperspace.BatchSearchResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.SearchMultiCollectionRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.SearchMultiCollectionRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.SearchMultiCollectionRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.SearchMultiCollectionRequest.displayName = 'proto.hyperspace.SearchMultiCollectionRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.SearchMultiCollectionResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.SearchMultiCollectionResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.SearchMultiCollectionResponse.displayName = 'proto.hyperspace.SearchMultiCollectionResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.SearchResult = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.SearchResult, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.SearchResult.displayName = 'proto.hyperspace.SearchResult';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.GetNodeRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.GetNodeRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.GetNodeRequest.displayName = 'proto.hyperspace.GetNodeRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.GraphNode = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.GraphNode.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.GraphNode, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.GraphNode.displayName = 'proto.hyperspace.GraphNode';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.GetNeighborsRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.GetNeighborsRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.GetNeighborsRequest.displayName = 'proto.hyperspace.GetNeighborsRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.GetNeighborsResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.GetNeighborsResponse.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.GetNeighborsResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.GetNeighborsResponse.displayName = 'proto.hyperspace.GetNeighborsResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.TraverseRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.TraverseRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.TraverseRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.TraverseRequest.displayName = 'proto.hyperspace.TraverseRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.TraverseResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.TraverseResponse.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.TraverseResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.TraverseResponse.displayName = 'proto.hyperspace.TraverseResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.GetSubsumptionTreeRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.GetSubsumptionTreeRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.GetSubsumptionTreeRequest.displayName = 'proto.hyperspace.GetSubsumptionTreeRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.GetSubsumptionTreeResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.GetSubsumptionTreeResponse.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.GetSubsumptionTreeResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.GetSubsumptionTreeResponse.displayName = 'proto.hyperspace.GetSubsumptionTreeResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.FindSemanticClustersRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.FindSemanticClustersRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.FindSemanticClustersRequest.displayName = 'proto.hyperspace.FindSemanticClustersRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.GetConceptParentsRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.GetConceptParentsRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.GetConceptParentsRequest.displayName = 'proto.hyperspace.GetConceptParentsRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.GetConceptParentsResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.GetConceptParentsResponse.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.GetConceptParentsResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.GetConceptParentsResponse.displayName = 'proto.hyperspace.GetConceptParentsResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.GraphCluster = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.GraphCluster.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.GraphCluster, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.GraphCluster.displayName = 'proto.hyperspace.GraphCluster';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.FindSemanticClustersResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.FindSemanticClustersResponse.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.FindSemanticClustersResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.FindSemanticClustersResponse.displayName = 'proto.hyperspace.FindSemanticClustersResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.EdgeItem = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.EdgeItem, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.EdgeItem.displayName = 'proto.hyperspace.EdgeItem';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.LinkRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.LinkRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.LinkRequest.displayName = 'proto.hyperspace.LinkRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.LinkBatchRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.LinkBatchRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.LinkBatchRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.LinkBatchRequest.displayName = 'proto.hyperspace.LinkBatchRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.LinkBatchResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.LinkBatchResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.LinkBatchResponse.displayName = 'proto.hyperspace.LinkBatchResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.UnlinkRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.UnlinkRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.UnlinkRequest.displayName = 'proto.hyperspace.UnlinkRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.MetadataInductionRuleProto = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.MetadataInductionRuleProto, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.MetadataInductionRuleProto.displayName = 'proto.hyperspace.MetadataInductionRuleProto';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.InduceEdgesRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.InduceEdgesRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.InduceEdgesRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.InduceEdgesRequest.displayName = 'proto.hyperspace.InduceEdgesRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.InduceEdgesResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.InduceEdgesResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.InduceEdgesResponse.displayName = 'proto.hyperspace.InduceEdgesResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.MetadataValue = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, proto.hyperspace.MetadataValue.oneofGroups_);
};
goog.inherits(proto.hyperspace.MetadataValue, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.MetadataValue.displayName = 'proto.hyperspace.MetadataValue';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.EventSubscriptionRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.EventSubscriptionRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.EventSubscriptionRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.EventSubscriptionRequest.displayName = 'proto.hyperspace.EventSubscriptionRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.VectorInsertedEvent = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.VectorInsertedEvent, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.VectorInsertedEvent.displayName = 'proto.hyperspace.VectorInsertedEvent';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.TrajectoryStepEvent = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.TrajectoryStepEvent, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.TrajectoryStepEvent.displayName = 'proto.hyperspace.TrajectoryStepEvent';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.VectorDeletedEvent = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.VectorDeletedEvent, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.VectorDeletedEvent.displayName = 'proto.hyperspace.VectorDeletedEvent';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.EventMessage = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, proto.hyperspace.EventMessage.oneofGroups_);
};
goog.inherits(proto.hyperspace.EventMessage, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.EventMessage.displayName = 'proto.hyperspace.EventMessage';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.Empty = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.Empty, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.Empty.displayName = 'proto.hyperspace.Empty';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.StatusResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.StatusResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.StatusResponse.displayName = 'proto.hyperspace.StatusResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.MonitorRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.MonitorRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.MonitorRequest.displayName = 'proto.hyperspace.MonitorRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.SystemStats = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.SystemStats, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.SystemStats.displayName = 'proto.hyperspace.SystemStats';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.DigestRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.DigestRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.DigestRequest.displayName = 'proto.hyperspace.DigestRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.DigestResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.DigestResponse.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.DigestResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.DigestResponse.displayName = 'proto.hyperspace.DigestResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.SyncHandshakeRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.SyncHandshakeRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.SyncHandshakeRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.SyncHandshakeRequest.displayName = 'proto.hyperspace.SyncHandshakeRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.DiffBucket = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.DiffBucket, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.DiffBucket.displayName = 'proto.hyperspace.DiffBucket';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.SyncHandshakeResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.SyncHandshakeResponse.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.SyncHandshakeResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.SyncHandshakeResponse.displayName = 'proto.hyperspace.SyncHandshakeResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.SyncPullRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.SyncPullRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.SyncPullRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.SyncPullRequest.displayName = 'proto.hyperspace.SyncPullRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.SyncVectorData = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.SyncVectorData.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.SyncVectorData, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.SyncVectorData.displayName = 'proto.hyperspace.SyncVectorData';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.SyncPushResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.SyncPushResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.SyncPushResponse.displayName = 'proto.hyperspace.SyncPushResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.FreezeCollectionRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.FreezeCollectionRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.FreezeCollectionRequest.displayName = 'proto.hyperspace.FreezeCollectionRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.UnfreezeCollectionRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.UnfreezeCollectionRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.UnfreezeCollectionRequest.displayName = 'proto.hyperspace.UnfreezeCollectionRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.VerifyGenerationRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.VerifyGenerationRequest.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.VerifyGenerationRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.VerifyGenerationRequest.displayName = 'proto.hyperspace.VerifyGenerationRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.VerifyGenerationResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.VerifyGenerationResponse.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.VerifyGenerationResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.VerifyGenerationResponse.displayName = 'proto.hyperspace.VerifyGenerationResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.ExtensionRequest = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.ExtensionRequest, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.ExtensionRequest.displayName = 'proto.hyperspace.ExtensionRequest';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.ExtensionResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.ExtensionResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.ExtensionResponse.displayName = 'proto.hyperspace.ExtensionResponse';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.ExtensionProcedureInfo = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, null, null);
};
goog.inherits(proto.hyperspace.ExtensionProcedureInfo, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.ExtensionProcedureInfo.displayName = 'proto.hyperspace.ExtensionProcedureInfo';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.ExtensionInfo = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.ExtensionInfo.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.ExtensionInfo, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.ExtensionInfo.displayName = 'proto.hyperspace.ExtensionInfo';
}
/**
 * Generated by JsPbCodeGenerator.
 * @param {Array=} opt_data Optional initial data array, typically from a
 * server response, or constructed directly in Javascript. The array is used
 * in place and becomes part of the constructed object. It is not cloned.
 * If no data is provided, the constructed object will be empty, but still
 * valid.
 * @extends {jspb.Message}
 * @constructor
 */
proto.hyperspace.ListExtensionsResponse = function(opt_data) {
  jspb.Message.initialize(this, opt_data, 0, -1, proto.hyperspace.ListExtensionsResponse.repeatedFields_, null);
};
goog.inherits(proto.hyperspace.ListExtensionsResponse, jspb.Message);
if (goog.DEBUG && !COMPILED) {
  /**
   * @public
   * @override
   */
  proto.hyperspace.ListExtensionsResponse.displayName = 'proto.hyperspace.ListExtensionsResponse';
}



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.ReplicationRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.ReplicationRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.ReplicationRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ReplicationRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    lastLogicalClock: jspb.Message.getFieldWithDefault(msg, 1, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.ReplicationRequest}
 */
proto.hyperspace.ReplicationRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.ReplicationRequest;
  return proto.hyperspace.ReplicationRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.ReplicationRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.ReplicationRequest}
 */
proto.hyperspace.ReplicationRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setLastLogicalClock(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.ReplicationRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.ReplicationRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.ReplicationRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ReplicationRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getLastLogicalClock();
  if (f !== 0) {
    writer.writeUint64(
      1,
      f
    );
  }
};


/**
 * optional uint64 last_logical_clock = 1;
 * @return {number}
 */
proto.hyperspace.ReplicationRequest.prototype.getLastLogicalClock = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.ReplicationRequest} returns this
 */
proto.hyperspace.ReplicationRequest.prototype.setLastLogicalClock = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};



/**
 * Oneof group definitions for this message. Each group defines the field
 * numbers belonging to that group. When of these fields' value is set, all
 * other fields in the group are cleared. During deserialization, if multiple
 * fields are encountered for a group, only the last value seen will be kept.
 * @private {!Array<!Array<number>>}
 * @const
 */
proto.hyperspace.ReplicationLog.oneofGroups_ = [[4,5,6,7]];

/**
 * @enum {number}
 */
proto.hyperspace.ReplicationLog.OperationCase = {
  OPERATION_NOT_SET: 0,
  INSERT: 4,
  CREATE_COLLECTION: 5,
  DELETE_COLLECTION: 6,
  DELETE: 7
};

/**
 * @return {proto.hyperspace.ReplicationLog.OperationCase}
 */
proto.hyperspace.ReplicationLog.prototype.getOperationCase = function() {
  return /** @type {proto.hyperspace.ReplicationLog.OperationCase} */(jspb.Message.computeOneofCase(this, proto.hyperspace.ReplicationLog.oneofGroups_[0]));
};



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.ReplicationLog.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.ReplicationLog.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.ReplicationLog} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ReplicationLog.toObject = function(includeInstance, msg) {
  var f, obj = {
    logicalClock: jspb.Message.getFieldWithDefault(msg, 1, 0),
    originNodeId: jspb.Message.getFieldWithDefault(msg, 2, ""),
    collection: jspb.Message.getFieldWithDefault(msg, 3, ""),
    insert: (f = msg.getInsert()) && proto.hyperspace.InsertOp.toObject(includeInstance, f),
    createCollection: (f = msg.getCreateCollection()) && proto.hyperspace.CreateCollectionOp.toObject(includeInstance, f),
    deleteCollection: (f = msg.getDeleteCollection()) && proto.hyperspace.DeleteCollectionOp.toObject(includeInstance, f),
    pb_delete: (f = msg.getDelete()) && proto.hyperspace.DeleteOp.toObject(includeInstance, f)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.ReplicationLog}
 */
proto.hyperspace.ReplicationLog.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.ReplicationLog;
  return proto.hyperspace.ReplicationLog.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.ReplicationLog} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.ReplicationLog}
 */
proto.hyperspace.ReplicationLog.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setLogicalClock(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setOriginNodeId(value);
      break;
    case 3:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 4:
      var value = new proto.hyperspace.InsertOp;
      reader.readMessage(value,proto.hyperspace.InsertOp.deserializeBinaryFromReader);
      msg.setInsert(value);
      break;
    case 5:
      var value = new proto.hyperspace.CreateCollectionOp;
      reader.readMessage(value,proto.hyperspace.CreateCollectionOp.deserializeBinaryFromReader);
      msg.setCreateCollection(value);
      break;
    case 6:
      var value = new proto.hyperspace.DeleteCollectionOp;
      reader.readMessage(value,proto.hyperspace.DeleteCollectionOp.deserializeBinaryFromReader);
      msg.setDeleteCollection(value);
      break;
    case 7:
      var value = new proto.hyperspace.DeleteOp;
      reader.readMessage(value,proto.hyperspace.DeleteOp.deserializeBinaryFromReader);
      msg.setDelete(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.ReplicationLog.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.ReplicationLog.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.ReplicationLog} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ReplicationLog.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getLogicalClock();
  if (f !== 0) {
    writer.writeUint64(
      1,
      f
    );
  }
  f = message.getOriginNodeId();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      3,
      f
    );
  }
  f = message.getInsert();
  if (f != null) {
    writer.writeMessage(
      4,
      f,
      proto.hyperspace.InsertOp.serializeBinaryToWriter
    );
  }
  f = message.getCreateCollection();
  if (f != null) {
    writer.writeMessage(
      5,
      f,
      proto.hyperspace.CreateCollectionOp.serializeBinaryToWriter
    );
  }
  f = message.getDeleteCollection();
  if (f != null) {
    writer.writeMessage(
      6,
      f,
      proto.hyperspace.DeleteCollectionOp.serializeBinaryToWriter
    );
  }
  f = message.getDelete();
  if (f != null) {
    writer.writeMessage(
      7,
      f,
      proto.hyperspace.DeleteOp.serializeBinaryToWriter
    );
  }
};


/**
 * optional uint64 logical_clock = 1;
 * @return {number}
 */
proto.hyperspace.ReplicationLog.prototype.getLogicalClock = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.ReplicationLog} returns this
 */
proto.hyperspace.ReplicationLog.prototype.setLogicalClock = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};


/**
 * optional string origin_node_id = 2;
 * @return {string}
 */
proto.hyperspace.ReplicationLog.prototype.getOriginNodeId = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ReplicationLog} returns this
 */
proto.hyperspace.ReplicationLog.prototype.setOriginNodeId = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};


/**
 * optional string collection = 3;
 * @return {string}
 */
proto.hyperspace.ReplicationLog.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 3, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ReplicationLog} returns this
 */
proto.hyperspace.ReplicationLog.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 3, value);
};


/**
 * optional InsertOp insert = 4;
 * @return {?proto.hyperspace.InsertOp}
 */
proto.hyperspace.ReplicationLog.prototype.getInsert = function() {
  return /** @type{?proto.hyperspace.InsertOp} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.InsertOp, 4));
};


/**
 * @param {?proto.hyperspace.InsertOp|undefined} value
 * @return {!proto.hyperspace.ReplicationLog} returns this
*/
proto.hyperspace.ReplicationLog.prototype.setInsert = function(value) {
  return jspb.Message.setOneofWrapperField(this, 4, proto.hyperspace.ReplicationLog.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.ReplicationLog} returns this
 */
proto.hyperspace.ReplicationLog.prototype.clearInsert = function() {
  return this.setInsert(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.ReplicationLog.prototype.hasInsert = function() {
  return jspb.Message.getField(this, 4) != null;
};


/**
 * optional CreateCollectionOp create_collection = 5;
 * @return {?proto.hyperspace.CreateCollectionOp}
 */
proto.hyperspace.ReplicationLog.prototype.getCreateCollection = function() {
  return /** @type{?proto.hyperspace.CreateCollectionOp} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.CreateCollectionOp, 5));
};


/**
 * @param {?proto.hyperspace.CreateCollectionOp|undefined} value
 * @return {!proto.hyperspace.ReplicationLog} returns this
*/
proto.hyperspace.ReplicationLog.prototype.setCreateCollection = function(value) {
  return jspb.Message.setOneofWrapperField(this, 5, proto.hyperspace.ReplicationLog.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.ReplicationLog} returns this
 */
proto.hyperspace.ReplicationLog.prototype.clearCreateCollection = function() {
  return this.setCreateCollection(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.ReplicationLog.prototype.hasCreateCollection = function() {
  return jspb.Message.getField(this, 5) != null;
};


/**
 * optional DeleteCollectionOp delete_collection = 6;
 * @return {?proto.hyperspace.DeleteCollectionOp}
 */
proto.hyperspace.ReplicationLog.prototype.getDeleteCollection = function() {
  return /** @type{?proto.hyperspace.DeleteCollectionOp} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.DeleteCollectionOp, 6));
};


/**
 * @param {?proto.hyperspace.DeleteCollectionOp|undefined} value
 * @return {!proto.hyperspace.ReplicationLog} returns this
*/
proto.hyperspace.ReplicationLog.prototype.setDeleteCollection = function(value) {
  return jspb.Message.setOneofWrapperField(this, 6, proto.hyperspace.ReplicationLog.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.ReplicationLog} returns this
 */
proto.hyperspace.ReplicationLog.prototype.clearDeleteCollection = function() {
  return this.setDeleteCollection(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.ReplicationLog.prototype.hasDeleteCollection = function() {
  return jspb.Message.getField(this, 6) != null;
};


/**
 * optional DeleteOp delete = 7;
 * @return {?proto.hyperspace.DeleteOp}
 */
proto.hyperspace.ReplicationLog.prototype.getDelete = function() {
  return /** @type{?proto.hyperspace.DeleteOp} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.DeleteOp, 7));
};


/**
 * @param {?proto.hyperspace.DeleteOp|undefined} value
 * @return {!proto.hyperspace.ReplicationLog} returns this
*/
proto.hyperspace.ReplicationLog.prototype.setDelete = function(value) {
  return jspb.Message.setOneofWrapperField(this, 7, proto.hyperspace.ReplicationLog.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.ReplicationLog} returns this
 */
proto.hyperspace.ReplicationLog.prototype.clearDelete = function() {
  return this.setDelete(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.ReplicationLog.prototype.hasDelete = function() {
  return jspb.Message.getField(this, 7) != null;
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.InsertOp.repeatedFields_ = [2];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.InsertOp.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.InsertOp.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.InsertOp} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InsertOp.toObject = function(includeInstance, msg) {
  var f, obj = {
    id: jspb.Message.getFieldWithDefault(msg, 1, 0),
    vectorList: (f = jspb.Message.getRepeatedFloatingPointField(msg, 2)) == null ? undefined : f,
    metadataMap: (f = msg.getMetadataMap()) ? f.toObject(includeInstance, undefined) : [],
    typedMetadataMap: (f = msg.getTypedMetadataMap()) ? f.toObject(includeInstance, proto.hyperspace.MetadataValue.toObject) : []
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.InsertOp}
 */
proto.hyperspace.InsertOp.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.InsertOp;
  return proto.hyperspace.InsertOp.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.InsertOp} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.InsertOp}
 */
proto.hyperspace.InsertOp.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    case 2:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedDouble() : [reader.readDouble()]);
      for (var i = 0; i < values.length; i++) {
        msg.addVector(values[i]);
      }
      break;
    case 3:
      var value = msg.getMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readString, null, "", "");
         });
      break;
    case 4:
      var value = msg.getTypedMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readMessage, proto.hyperspace.MetadataValue.deserializeBinaryFromReader, "", new proto.hyperspace.MetadataValue());
         });
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.InsertOp.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.InsertOp.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.InsertOp} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InsertOp.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      1,
      f
    );
  }
  f = message.getVectorList();
  if (f.length > 0) {
    writer.writePackedDouble(
      2,
      f
    );
  }
  f = message.getMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(3, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeString);
  }
  f = message.getTypedMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(4, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeMessage, proto.hyperspace.MetadataValue.serializeBinaryToWriter);
  }
};


/**
 * optional uint32 id = 1;
 * @return {number}
 */
proto.hyperspace.InsertOp.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.InsertOp} returns this
 */
proto.hyperspace.InsertOp.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};


/**
 * repeated double vector = 2;
 * @return {!Array<number>}
 */
proto.hyperspace.InsertOp.prototype.getVectorList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 2));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.InsertOp} returns this
 */
proto.hyperspace.InsertOp.prototype.setVectorList = function(value) {
  return jspb.Message.setField(this, 2, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.InsertOp} returns this
 */
proto.hyperspace.InsertOp.prototype.addVector = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 2, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.InsertOp} returns this
 */
proto.hyperspace.InsertOp.prototype.clearVectorList = function() {
  return this.setVectorList([]);
};


/**
 * map<string, string> metadata = 3;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,string>}
 */
proto.hyperspace.InsertOp.prototype.getMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,string>} */ (
      jspb.Message.getMapField(this, 3, opt_noLazyCreate,
      null));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.InsertOp} returns this
 */
proto.hyperspace.InsertOp.prototype.clearMetadataMap = function() {
  this.getMetadataMap().clear();
  return this;};


/**
 * map<string, MetadataValue> typed_metadata = 4;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,!proto.hyperspace.MetadataValue>}
 */
proto.hyperspace.InsertOp.prototype.getTypedMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,!proto.hyperspace.MetadataValue>} */ (
      jspb.Message.getMapField(this, 4, opt_noLazyCreate,
      proto.hyperspace.MetadataValue));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.InsertOp} returns this
 */
proto.hyperspace.InsertOp.prototype.clearTypedMetadataMap = function() {
  this.getTypedMetadataMap().clear();
  return this;};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.CreateCollectionOp.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.CreateCollectionOp.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.CreateCollectionOp} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CreateCollectionOp.toObject = function(includeInstance, msg) {
  var f, obj = {
    schema: (f = msg.getSchema()) && proto.hyperspace.CollectionSchema.toObject(includeInstance, f)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.CreateCollectionOp}
 */
proto.hyperspace.CreateCollectionOp.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.CreateCollectionOp;
  return proto.hyperspace.CreateCollectionOp.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.CreateCollectionOp} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.CreateCollectionOp}
 */
proto.hyperspace.CreateCollectionOp.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 3:
      var value = new proto.hyperspace.CollectionSchema;
      reader.readMessage(value,proto.hyperspace.CollectionSchema.deserializeBinaryFromReader);
      msg.setSchema(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.CreateCollectionOp.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.CreateCollectionOp.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.CreateCollectionOp} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CreateCollectionOp.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getSchema();
  if (f != null) {
    writer.writeMessage(
      3,
      f,
      proto.hyperspace.CollectionSchema.serializeBinaryToWriter
    );
  }
};


/**
 * optional CollectionSchema schema = 3;
 * @return {?proto.hyperspace.CollectionSchema}
 */
proto.hyperspace.CreateCollectionOp.prototype.getSchema = function() {
  return /** @type{?proto.hyperspace.CollectionSchema} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.CollectionSchema, 3));
};


/**
 * @param {?proto.hyperspace.CollectionSchema|undefined} value
 * @return {!proto.hyperspace.CreateCollectionOp} returns this
*/
proto.hyperspace.CreateCollectionOp.prototype.setSchema = function(value) {
  return jspb.Message.setWrapperField(this, 3, value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.CreateCollectionOp} returns this
 */
proto.hyperspace.CreateCollectionOp.prototype.clearSchema = function() {
  return this.setSchema(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.CreateCollectionOp.prototype.hasSchema = function() {
  return jspb.Message.getField(this, 3) != null;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.DeleteCollectionOp.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.DeleteCollectionOp.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.DeleteCollectionOp} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DeleteCollectionOp.toObject = function(includeInstance, msg) {
  var f, obj = {

  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.DeleteCollectionOp}
 */
proto.hyperspace.DeleteCollectionOp.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.DeleteCollectionOp;
  return proto.hyperspace.DeleteCollectionOp.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.DeleteCollectionOp} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.DeleteCollectionOp}
 */
proto.hyperspace.DeleteCollectionOp.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.DeleteCollectionOp.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.DeleteCollectionOp.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.DeleteCollectionOp} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DeleteCollectionOp.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.DeleteOp.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.DeleteOp.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.DeleteOp} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DeleteOp.toObject = function(includeInstance, msg) {
  var f, obj = {
    id: jspb.Message.getFieldWithDefault(msg, 1, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.DeleteOp}
 */
proto.hyperspace.DeleteOp.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.DeleteOp;
  return proto.hyperspace.DeleteOp.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.DeleteOp} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.DeleteOp}
 */
proto.hyperspace.DeleteOp.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.DeleteOp.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.DeleteOp.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.DeleteOp} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DeleteOp.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      1,
      f
    );
  }
};


/**
 * optional uint32 id = 1;
 * @return {number}
 */
proto.hyperspace.DeleteOp.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.DeleteOp} returns this
 */
proto.hyperspace.DeleteOp.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.QuantizationConfig.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.QuantizationConfig.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.QuantizationConfig} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.QuantizationConfig.toObject = function(includeInstance, msg) {
  var f, obj = {
    mode: jspb.Message.getFieldWithDefault(msg, 1, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.QuantizationConfig}
 */
proto.hyperspace.QuantizationConfig.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.QuantizationConfig;
  return proto.hyperspace.QuantizationConfig.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.QuantizationConfig} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.QuantizationConfig}
 */
proto.hyperspace.QuantizationConfig.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {!proto.hyperspace.QuantizationMode} */ (reader.readEnum());
      msg.setMode(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.QuantizationConfig.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.QuantizationConfig.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.QuantizationConfig} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.QuantizationConfig.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getMode();
  if (f !== 0.0) {
    writer.writeEnum(
      1,
      f
    );
  }
};


/**
 * optional QuantizationMode mode = 1;
 * @return {!proto.hyperspace.QuantizationMode}
 */
proto.hyperspace.QuantizationConfig.prototype.getMode = function() {
  return /** @type {!proto.hyperspace.QuantizationMode} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {!proto.hyperspace.QuantizationMode} value
 * @return {!proto.hyperspace.QuantizationConfig} returns this
 */
proto.hyperspace.QuantizationConfig.prototype.setMode = function(value) {
  return jspb.Message.setProto3EnumField(this, 1, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.CreateCollectionRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.CreateCollectionRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.CreateCollectionRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CreateCollectionRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    name: jspb.Message.getFieldWithDefault(msg, 1, ""),
    schema: (f = msg.getSchema()) && proto.hyperspace.CollectionSchema.toObject(includeInstance, f)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.CreateCollectionRequest}
 */
proto.hyperspace.CreateCollectionRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.CreateCollectionRequest;
  return proto.hyperspace.CreateCollectionRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.CreateCollectionRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.CreateCollectionRequest}
 */
proto.hyperspace.CreateCollectionRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setName(value);
      break;
    case 5:
      var value = new proto.hyperspace.CollectionSchema;
      reader.readMessage(value,proto.hyperspace.CollectionSchema.deserializeBinaryFromReader);
      msg.setSchema(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.CreateCollectionRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.CreateCollectionRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.CreateCollectionRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CreateCollectionRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getName();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getSchema();
  if (f != null) {
    writer.writeMessage(
      5,
      f,
      proto.hyperspace.CollectionSchema.serializeBinaryToWriter
    );
  }
};


/**
 * optional string name = 1;
 * @return {string}
 */
proto.hyperspace.CreateCollectionRequest.prototype.getName = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.CreateCollectionRequest} returns this
 */
proto.hyperspace.CreateCollectionRequest.prototype.setName = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional CollectionSchema schema = 5;
 * @return {?proto.hyperspace.CollectionSchema}
 */
proto.hyperspace.CreateCollectionRequest.prototype.getSchema = function() {
  return /** @type{?proto.hyperspace.CollectionSchema} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.CollectionSchema, 5));
};


/**
 * @param {?proto.hyperspace.CollectionSchema|undefined} value
 * @return {!proto.hyperspace.CreateCollectionRequest} returns this
*/
proto.hyperspace.CreateCollectionRequest.prototype.setSchema = function(value) {
  return jspb.Message.setWrapperField(this, 5, value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.CreateCollectionRequest} returns this
 */
proto.hyperspace.CreateCollectionRequest.prototype.clearSchema = function() {
  return this.setSchema(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.CreateCollectionRequest.prototype.hasSchema = function() {
  return jspb.Message.getField(this, 5) != null;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.VectorComponent.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.VectorComponent.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.VectorComponent} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VectorComponent.toObject = function(includeInstance, msg) {
  var f, obj = {
    name: jspb.Message.getFieldWithDefault(msg, 1, ""),
    metric: jspb.Message.getFieldWithDefault(msg, 2, ""),
    fullDimension: jspb.Message.getFieldWithDefault(msg, 3, 0),
    weight: jspb.Message.getFloatingPointFieldWithDefault(msg, 4, 0.0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.VectorComponent}
 */
proto.hyperspace.VectorComponent.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.VectorComponent;
  return proto.hyperspace.VectorComponent.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.VectorComponent} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.VectorComponent}
 */
proto.hyperspace.VectorComponent.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setName(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setMetric(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setFullDimension(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readFloat());
      msg.setWeight(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.VectorComponent.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.VectorComponent.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.VectorComponent} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VectorComponent.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getName();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getMetric();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
  f = message.getFullDimension();
  if (f !== 0) {
    writer.writeUint32(
      3,
      f
    );
  }
  f = message.getWeight();
  if (f !== 0.0) {
    writer.writeFloat(
      4,
      f
    );
  }
};


/**
 * optional string name = 1;
 * @return {string}
 */
proto.hyperspace.VectorComponent.prototype.getName = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.VectorComponent} returns this
 */
proto.hyperspace.VectorComponent.prototype.setName = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional string metric = 2;
 * @return {string}
 */
proto.hyperspace.VectorComponent.prototype.getMetric = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.VectorComponent} returns this
 */
proto.hyperspace.VectorComponent.prototype.setMetric = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};


/**
 * optional uint32 full_dimension = 3;
 * @return {number}
 */
proto.hyperspace.VectorComponent.prototype.getFullDimension = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.VectorComponent} returns this
 */
proto.hyperspace.VectorComponent.prototype.setFullDimension = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};


/**
 * optional float weight = 4;
 * @return {number}
 */
proto.hyperspace.VectorComponent.prototype.getWeight = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 4, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.VectorComponent} returns this
 */
proto.hyperspace.VectorComponent.prototype.setWeight = function(value) {
  return jspb.Message.setProto3FloatField(this, 4, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.MrlLayer.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.MrlLayer.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.MrlLayer} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.MrlLayer.toObject = function(includeInstance, msg) {
  var f, obj = {
    componentName: jspb.Message.getFieldWithDefault(msg, 1, ""),
    cutoffDimension: jspb.Message.getFieldWithDefault(msg, 2, 0),
    storeInRam: jspb.Message.getBooleanFieldWithDefault(msg, 3, false),
    rerankTopK: jspb.Message.getFieldWithDefault(msg, 4, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.MrlLayer}
 */
proto.hyperspace.MrlLayer.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.MrlLayer;
  return proto.hyperspace.MrlLayer.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.MrlLayer} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.MrlLayer}
 */
proto.hyperspace.MrlLayer.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setComponentName(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setCutoffDimension(value);
      break;
    case 3:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setStoreInRam(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setRerankTopK(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.MrlLayer.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.MrlLayer.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.MrlLayer} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.MrlLayer.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getComponentName();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getCutoffDimension();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getStoreInRam();
  if (f) {
    writer.writeBool(
      3,
      f
    );
  }
  f = message.getRerankTopK();
  if (f !== 0) {
    writer.writeUint32(
      4,
      f
    );
  }
};


/**
 * optional string component_name = 1;
 * @return {string}
 */
proto.hyperspace.MrlLayer.prototype.getComponentName = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.MrlLayer} returns this
 */
proto.hyperspace.MrlLayer.prototype.setComponentName = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint32 cutoff_dimension = 2;
 * @return {number}
 */
proto.hyperspace.MrlLayer.prototype.getCutoffDimension = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.MrlLayer} returns this
 */
proto.hyperspace.MrlLayer.prototype.setCutoffDimension = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional bool store_in_ram = 3;
 * @return {boolean}
 */
proto.hyperspace.MrlLayer.prototype.getStoreInRam = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 3, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.MrlLayer} returns this
 */
proto.hyperspace.MrlLayer.prototype.setStoreInRam = function(value) {
  return jspb.Message.setProto3BooleanField(this, 3, value);
};


/**
 * optional uint32 rerank_top_k = 4;
 * @return {number}
 */
proto.hyperspace.MrlLayer.prototype.getRerankTopK = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 4, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.MrlLayer} returns this
 */
proto.hyperspace.MrlLayer.prototype.setRerankTopK = function(value) {
  return jspb.Message.setProto3IntField(this, 4, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.CollectionSchema.repeatedFields_ = [1,2];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.CollectionSchema.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.CollectionSchema.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.CollectionSchema} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CollectionSchema.toObject = function(includeInstance, msg) {
  var f, obj = {
    componentsList: jspb.Message.toObjectList(msg.getComponentsList(),
    proto.hyperspace.VectorComponent.toObject, includeInstance),
    cascadePipelineList: jspb.Message.toObjectList(msg.getCascadePipelineList(),
    proto.hyperspace.MrlLayer.toObject, includeInstance),
    encrypted: jspb.Message.getBooleanFieldWithDefault(msg, 3, false)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.CollectionSchema}
 */
proto.hyperspace.CollectionSchema.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.CollectionSchema;
  return proto.hyperspace.CollectionSchema.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.CollectionSchema} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.CollectionSchema}
 */
proto.hyperspace.CollectionSchema.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.VectorComponent;
      reader.readMessage(value,proto.hyperspace.VectorComponent.deserializeBinaryFromReader);
      msg.addComponents(value);
      break;
    case 2:
      var value = new proto.hyperspace.MrlLayer;
      reader.readMessage(value,proto.hyperspace.MrlLayer.deserializeBinaryFromReader);
      msg.addCascadePipeline(value);
      break;
    case 3:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setEncrypted(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.CollectionSchema.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.CollectionSchema.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.CollectionSchema} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CollectionSchema.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getComponentsList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      1,
      f,
      proto.hyperspace.VectorComponent.serializeBinaryToWriter
    );
  }
  f = message.getCascadePipelineList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      2,
      f,
      proto.hyperspace.MrlLayer.serializeBinaryToWriter
    );
  }
  f = /** @type {boolean} */ (jspb.Message.getField(message, 3));
  if (f != null) {
    writer.writeBool(
      3,
      f
    );
  }
};


/**
 * repeated VectorComponent components = 1;
 * @return {!Array<!proto.hyperspace.VectorComponent>}
 */
proto.hyperspace.CollectionSchema.prototype.getComponentsList = function() {
  return /** @type{!Array<!proto.hyperspace.VectorComponent>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.VectorComponent, 1));
};


/**
 * @param {!Array<!proto.hyperspace.VectorComponent>} value
 * @return {!proto.hyperspace.CollectionSchema} returns this
*/
proto.hyperspace.CollectionSchema.prototype.setComponentsList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 1, value);
};


/**
 * @param {!proto.hyperspace.VectorComponent=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.VectorComponent}
 */
proto.hyperspace.CollectionSchema.prototype.addComponents = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 1, opt_value, proto.hyperspace.VectorComponent, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.CollectionSchema} returns this
 */
proto.hyperspace.CollectionSchema.prototype.clearComponentsList = function() {
  return this.setComponentsList([]);
};


/**
 * repeated MrlLayer cascade_pipeline = 2;
 * @return {!Array<!proto.hyperspace.MrlLayer>}
 */
proto.hyperspace.CollectionSchema.prototype.getCascadePipelineList = function() {
  return /** @type{!Array<!proto.hyperspace.MrlLayer>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.MrlLayer, 2));
};


/**
 * @param {!Array<!proto.hyperspace.MrlLayer>} value
 * @return {!proto.hyperspace.CollectionSchema} returns this
*/
proto.hyperspace.CollectionSchema.prototype.setCascadePipelineList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 2, value);
};


/**
 * @param {!proto.hyperspace.MrlLayer=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.MrlLayer}
 */
proto.hyperspace.CollectionSchema.prototype.addCascadePipeline = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 2, opt_value, proto.hyperspace.MrlLayer, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.CollectionSchema} returns this
 */
proto.hyperspace.CollectionSchema.prototype.clearCascadePipelineList = function() {
  return this.setCascadePipelineList([]);
};


/**
 * optional bool encrypted = 3;
 * @return {boolean}
 */
proto.hyperspace.CollectionSchema.prototype.getEncrypted = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 3, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.CollectionSchema} returns this
 */
proto.hyperspace.CollectionSchema.prototype.setEncrypted = function(value) {
  return jspb.Message.setField(this, 3, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.CollectionSchema} returns this
 */
proto.hyperspace.CollectionSchema.prototype.clearEncrypted = function() {
  return jspb.Message.setField(this, 3, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.CollectionSchema.prototype.hasEncrypted = function() {
  return jspb.Message.getField(this, 3) != null;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.CollectionComponent.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.CollectionComponent.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.CollectionComponent} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CollectionComponent.toObject = function(includeInstance, msg) {
  var f, obj = {
    space: jspb.Message.getFieldWithDefault(msg, 1, ""),
    dimension: jspb.Message.getFieldWithDefault(msg, 2, 0),
    metric: jspb.Message.getFieldWithDefault(msg, 3, ""),
    weight: jspb.Message.getFloatingPointFieldWithDefault(msg, 4, 0.0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.CollectionComponent}
 */
proto.hyperspace.CollectionComponent.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.CollectionComponent;
  return proto.hyperspace.CollectionComponent.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.CollectionComponent} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.CollectionComponent}
 */
proto.hyperspace.CollectionComponent.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setSpace(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setDimension(value);
      break;
    case 3:
      var value = /** @type {string} */ (reader.readString());
      msg.setMetric(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readFloat());
      msg.setWeight(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.CollectionComponent.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.CollectionComponent.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.CollectionComponent} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CollectionComponent.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getSpace();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getDimension();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getMetric();
  if (f.length > 0) {
    writer.writeString(
      3,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 4));
  if (f != null) {
    writer.writeFloat(
      4,
      f
    );
  }
};


/**
 * optional string space = 1;
 * @return {string}
 */
proto.hyperspace.CollectionComponent.prototype.getSpace = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.CollectionComponent} returns this
 */
proto.hyperspace.CollectionComponent.prototype.setSpace = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint32 dimension = 2;
 * @return {number}
 */
proto.hyperspace.CollectionComponent.prototype.getDimension = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.CollectionComponent} returns this
 */
proto.hyperspace.CollectionComponent.prototype.setDimension = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional string metric = 3;
 * @return {string}
 */
proto.hyperspace.CollectionComponent.prototype.getMetric = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 3, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.CollectionComponent} returns this
 */
proto.hyperspace.CollectionComponent.prototype.setMetric = function(value) {
  return jspb.Message.setProto3StringField(this, 3, value);
};


/**
 * optional float weight = 4;
 * @return {number}
 */
proto.hyperspace.CollectionComponent.prototype.getWeight = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 4, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.CollectionComponent} returns this
 */
proto.hyperspace.CollectionComponent.prototype.setWeight = function(value) {
  return jspb.Message.setField(this, 4, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.CollectionComponent} returns this
 */
proto.hyperspace.CollectionComponent.prototype.clearWeight = function() {
  return jspb.Message.setField(this, 4, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.CollectionComponent.prototype.hasWeight = function() {
  return jspb.Message.getField(this, 4) != null;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.DeleteCollectionRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.DeleteCollectionRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.DeleteCollectionRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DeleteCollectionRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    name: jspb.Message.getFieldWithDefault(msg, 1, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.DeleteCollectionRequest}
 */
proto.hyperspace.DeleteCollectionRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.DeleteCollectionRequest;
  return proto.hyperspace.DeleteCollectionRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.DeleteCollectionRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.DeleteCollectionRequest}
 */
proto.hyperspace.DeleteCollectionRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setName(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.DeleteCollectionRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.DeleteCollectionRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.DeleteCollectionRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DeleteCollectionRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getName();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
};


/**
 * optional string name = 1;
 * @return {string}
 */
proto.hyperspace.DeleteCollectionRequest.prototype.getName = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.DeleteCollectionRequest} returns this
 */
proto.hyperspace.DeleteCollectionRequest.prototype.setName = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.CollectionSummary.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.CollectionSummary.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.CollectionSummary} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CollectionSummary.toObject = function(includeInstance, msg) {
  var f, obj = {
    name: jspb.Message.getFieldWithDefault(msg, 1, ""),
    count: jspb.Message.getFieldWithDefault(msg, 2, 0),
    schema: (f = msg.getSchema()) && proto.hyperspace.CollectionSchema.toObject(includeInstance, f),
    encrypted: jspb.Message.getBooleanFieldWithDefault(msg, 6, false)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.CollectionSummary}
 */
proto.hyperspace.CollectionSummary.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.CollectionSummary;
  return proto.hyperspace.CollectionSummary.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.CollectionSummary} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.CollectionSummary}
 */
proto.hyperspace.CollectionSummary.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setName(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setCount(value);
      break;
    case 5:
      var value = new proto.hyperspace.CollectionSchema;
      reader.readMessage(value,proto.hyperspace.CollectionSchema.deserializeBinaryFromReader);
      msg.setSchema(value);
      break;
    case 6:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setEncrypted(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.CollectionSummary.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.CollectionSummary.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.CollectionSummary} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CollectionSummary.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getName();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getCount();
  if (f !== 0) {
    writer.writeUint64(
      2,
      f
    );
  }
  f = message.getSchema();
  if (f != null) {
    writer.writeMessage(
      5,
      f,
      proto.hyperspace.CollectionSchema.serializeBinaryToWriter
    );
  }
  f = /** @type {boolean} */ (jspb.Message.getField(message, 6));
  if (f != null) {
    writer.writeBool(
      6,
      f
    );
  }
};


/**
 * optional string name = 1;
 * @return {string}
 */
proto.hyperspace.CollectionSummary.prototype.getName = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.CollectionSummary} returns this
 */
proto.hyperspace.CollectionSummary.prototype.setName = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint64 count = 2;
 * @return {number}
 */
proto.hyperspace.CollectionSummary.prototype.getCount = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.CollectionSummary} returns this
 */
proto.hyperspace.CollectionSummary.prototype.setCount = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional CollectionSchema schema = 5;
 * @return {?proto.hyperspace.CollectionSchema}
 */
proto.hyperspace.CollectionSummary.prototype.getSchema = function() {
  return /** @type{?proto.hyperspace.CollectionSchema} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.CollectionSchema, 5));
};


/**
 * @param {?proto.hyperspace.CollectionSchema|undefined} value
 * @return {!proto.hyperspace.CollectionSummary} returns this
*/
proto.hyperspace.CollectionSummary.prototype.setSchema = function(value) {
  return jspb.Message.setWrapperField(this, 5, value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.CollectionSummary} returns this
 */
proto.hyperspace.CollectionSummary.prototype.clearSchema = function() {
  return this.setSchema(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.CollectionSummary.prototype.hasSchema = function() {
  return jspb.Message.getField(this, 5) != null;
};


/**
 * optional bool encrypted = 6;
 * @return {boolean}
 */
proto.hyperspace.CollectionSummary.prototype.getEncrypted = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 6, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.CollectionSummary} returns this
 */
proto.hyperspace.CollectionSummary.prototype.setEncrypted = function(value) {
  return jspb.Message.setField(this, 6, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.CollectionSummary} returns this
 */
proto.hyperspace.CollectionSummary.prototype.clearEncrypted = function() {
  return jspb.Message.setField(this, 6, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.CollectionSummary.prototype.hasEncrypted = function() {
  return jspb.Message.getField(this, 6) != null;
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.ListCollectionsResponse.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.ListCollectionsResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.ListCollectionsResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.ListCollectionsResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ListCollectionsResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    collectionsList: jspb.Message.toObjectList(msg.getCollectionsList(),
    proto.hyperspace.CollectionSummary.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.ListCollectionsResponse}
 */
proto.hyperspace.ListCollectionsResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.ListCollectionsResponse;
  return proto.hyperspace.ListCollectionsResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.ListCollectionsResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.ListCollectionsResponse}
 */
proto.hyperspace.ListCollectionsResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.CollectionSummary;
      reader.readMessage(value,proto.hyperspace.CollectionSummary.deserializeBinaryFromReader);
      msg.addCollections(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.ListCollectionsResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.ListCollectionsResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.ListCollectionsResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ListCollectionsResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollectionsList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      1,
      f,
      proto.hyperspace.CollectionSummary.serializeBinaryToWriter
    );
  }
};


/**
 * repeated CollectionSummary collections = 1;
 * @return {!Array<!proto.hyperspace.CollectionSummary>}
 */
proto.hyperspace.ListCollectionsResponse.prototype.getCollectionsList = function() {
  return /** @type{!Array<!proto.hyperspace.CollectionSummary>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.CollectionSummary, 1));
};


/**
 * @param {!Array<!proto.hyperspace.CollectionSummary>} value
 * @return {!proto.hyperspace.ListCollectionsResponse} returns this
*/
proto.hyperspace.ListCollectionsResponse.prototype.setCollectionsList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 1, value);
};


/**
 * @param {!proto.hyperspace.CollectionSummary=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.CollectionSummary}
 */
proto.hyperspace.ListCollectionsResponse.prototype.addCollections = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 1, opt_value, proto.hyperspace.CollectionSummary, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.ListCollectionsResponse} returns this
 */
proto.hyperspace.ListCollectionsResponse.prototype.clearCollectionsList = function() {
  return this.setCollectionsList([]);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.CollectionStatsRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.CollectionStatsRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.CollectionStatsRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CollectionStatsRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    name: jspb.Message.getFieldWithDefault(msg, 1, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.CollectionStatsRequest}
 */
proto.hyperspace.CollectionStatsRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.CollectionStatsRequest;
  return proto.hyperspace.CollectionStatsRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.CollectionStatsRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.CollectionStatsRequest}
 */
proto.hyperspace.CollectionStatsRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setName(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.CollectionStatsRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.CollectionStatsRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.CollectionStatsRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CollectionStatsRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getName();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
};


/**
 * optional string name = 1;
 * @return {string}
 */
proto.hyperspace.CollectionStatsRequest.prototype.getName = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.CollectionStatsRequest} returns this
 */
proto.hyperspace.CollectionStatsRequest.prototype.setName = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.CollectionStatsResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.CollectionStatsResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.CollectionStatsResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CollectionStatsResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    count: jspb.Message.getFieldWithDefault(msg, 1, 0),
    indexingQueue: jspb.Message.getFieldWithDefault(msg, 4, 0),
    diskUsageBytes: jspb.Message.getFieldWithDefault(msg, 5, 0),
    ramUsageBytes: jspb.Message.getFieldWithDefault(msg, 6, 0),
    activeTasks: jspb.Message.getFieldWithDefault(msg, 7, 0),
    schema: (f = msg.getSchema()) && proto.hyperspace.CollectionSchema.toObject(includeInstance, f),
    encrypted: jspb.Message.getBooleanFieldWithDefault(msg, 9, false)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.CollectionStatsResponse}
 */
proto.hyperspace.CollectionStatsResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.CollectionStatsResponse;
  return proto.hyperspace.CollectionStatsResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.CollectionStatsResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.CollectionStatsResponse}
 */
proto.hyperspace.CollectionStatsResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setCount(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setIndexingQueue(value);
      break;
    case 5:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setDiskUsageBytes(value);
      break;
    case 6:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setRamUsageBytes(value);
      break;
    case 7:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setActiveTasks(value);
      break;
    case 8:
      var value = new proto.hyperspace.CollectionSchema;
      reader.readMessage(value,proto.hyperspace.CollectionSchema.deserializeBinaryFromReader);
      msg.setSchema(value);
      break;
    case 9:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setEncrypted(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.CollectionStatsResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.CollectionStatsResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.CollectionStatsResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CollectionStatsResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCount();
  if (f !== 0) {
    writer.writeUint64(
      1,
      f
    );
  }
  f = message.getIndexingQueue();
  if (f !== 0) {
    writer.writeUint64(
      4,
      f
    );
  }
  f = message.getDiskUsageBytes();
  if (f !== 0) {
    writer.writeUint64(
      5,
      f
    );
  }
  f = message.getRamUsageBytes();
  if (f !== 0) {
    writer.writeUint64(
      6,
      f
    );
  }
  f = message.getActiveTasks();
  if (f !== 0) {
    writer.writeUint64(
      7,
      f
    );
  }
  f = message.getSchema();
  if (f != null) {
    writer.writeMessage(
      8,
      f,
      proto.hyperspace.CollectionSchema.serializeBinaryToWriter
    );
  }
  f = /** @type {boolean} */ (jspb.Message.getField(message, 9));
  if (f != null) {
    writer.writeBool(
      9,
      f
    );
  }
};


/**
 * optional uint64 count = 1;
 * @return {number}
 */
proto.hyperspace.CollectionStatsResponse.prototype.getCount = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.CollectionStatsResponse} returns this
 */
proto.hyperspace.CollectionStatsResponse.prototype.setCount = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};


/**
 * optional uint64 indexing_queue = 4;
 * @return {number}
 */
proto.hyperspace.CollectionStatsResponse.prototype.getIndexingQueue = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 4, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.CollectionStatsResponse} returns this
 */
proto.hyperspace.CollectionStatsResponse.prototype.setIndexingQueue = function(value) {
  return jspb.Message.setProto3IntField(this, 4, value);
};


/**
 * optional uint64 disk_usage_bytes = 5;
 * @return {number}
 */
proto.hyperspace.CollectionStatsResponse.prototype.getDiskUsageBytes = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 5, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.CollectionStatsResponse} returns this
 */
proto.hyperspace.CollectionStatsResponse.prototype.setDiskUsageBytes = function(value) {
  return jspb.Message.setProto3IntField(this, 5, value);
};


/**
 * optional uint64 ram_usage_bytes = 6;
 * @return {number}
 */
proto.hyperspace.CollectionStatsResponse.prototype.getRamUsageBytes = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 6, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.CollectionStatsResponse} returns this
 */
proto.hyperspace.CollectionStatsResponse.prototype.setRamUsageBytes = function(value) {
  return jspb.Message.setProto3IntField(this, 6, value);
};


/**
 * optional uint64 active_tasks = 7;
 * @return {number}
 */
proto.hyperspace.CollectionStatsResponse.prototype.getActiveTasks = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 7, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.CollectionStatsResponse} returns this
 */
proto.hyperspace.CollectionStatsResponse.prototype.setActiveTasks = function(value) {
  return jspb.Message.setProto3IntField(this, 7, value);
};


/**
 * optional CollectionSchema schema = 8;
 * @return {?proto.hyperspace.CollectionSchema}
 */
proto.hyperspace.CollectionStatsResponse.prototype.getSchema = function() {
  return /** @type{?proto.hyperspace.CollectionSchema} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.CollectionSchema, 8));
};


/**
 * @param {?proto.hyperspace.CollectionSchema|undefined} value
 * @return {!proto.hyperspace.CollectionStatsResponse} returns this
*/
proto.hyperspace.CollectionStatsResponse.prototype.setSchema = function(value) {
  return jspb.Message.setWrapperField(this, 8, value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.CollectionStatsResponse} returns this
 */
proto.hyperspace.CollectionStatsResponse.prototype.clearSchema = function() {
  return this.setSchema(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.CollectionStatsResponse.prototype.hasSchema = function() {
  return jspb.Message.getField(this, 8) != null;
};


/**
 * optional bool encrypted = 9;
 * @return {boolean}
 */
proto.hyperspace.CollectionStatsResponse.prototype.getEncrypted = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 9, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.CollectionStatsResponse} returns this
 */
proto.hyperspace.CollectionStatsResponse.prototype.setEncrypted = function(value) {
  return jspb.Message.setField(this, 9, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.CollectionStatsResponse} returns this
 */
proto.hyperspace.CollectionStatsResponse.prototype.clearEncrypted = function() {
  return jspb.Message.setField(this, 9, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.CollectionStatsResponse.prototype.hasEncrypted = function() {
  return jspb.Message.getField(this, 9) != null;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.RebuildIndexRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.RebuildIndexRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.RebuildIndexRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.RebuildIndexRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    name: jspb.Message.getFieldWithDefault(msg, 1, ""),
    filterQuery: (f = msg.getFilterQuery()) && proto.hyperspace.VacuumFilterQuery.toObject(includeInstance, f)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.RebuildIndexRequest}
 */
proto.hyperspace.RebuildIndexRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.RebuildIndexRequest;
  return proto.hyperspace.RebuildIndexRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.RebuildIndexRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.RebuildIndexRequest}
 */
proto.hyperspace.RebuildIndexRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setName(value);
      break;
    case 2:
      var value = new proto.hyperspace.VacuumFilterQuery;
      reader.readMessage(value,proto.hyperspace.VacuumFilterQuery.deserializeBinaryFromReader);
      msg.setFilterQuery(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.RebuildIndexRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.RebuildIndexRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.RebuildIndexRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.RebuildIndexRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getName();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getFilterQuery();
  if (f != null) {
    writer.writeMessage(
      2,
      f,
      proto.hyperspace.VacuumFilterQuery.serializeBinaryToWriter
    );
  }
};


/**
 * optional string name = 1;
 * @return {string}
 */
proto.hyperspace.RebuildIndexRequest.prototype.getName = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.RebuildIndexRequest} returns this
 */
proto.hyperspace.RebuildIndexRequest.prototype.setName = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional VacuumFilterQuery filter_query = 2;
 * @return {?proto.hyperspace.VacuumFilterQuery}
 */
proto.hyperspace.RebuildIndexRequest.prototype.getFilterQuery = function() {
  return /** @type{?proto.hyperspace.VacuumFilterQuery} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.VacuumFilterQuery, 2));
};


/**
 * @param {?proto.hyperspace.VacuumFilterQuery|undefined} value
 * @return {!proto.hyperspace.RebuildIndexRequest} returns this
*/
proto.hyperspace.RebuildIndexRequest.prototype.setFilterQuery = function(value) {
  return jspb.Message.setWrapperField(this, 2, value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.RebuildIndexRequest} returns this
 */
proto.hyperspace.RebuildIndexRequest.prototype.clearFilterQuery = function() {
  return this.setFilterQuery(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.RebuildIndexRequest.prototype.hasFilterQuery = function() {
  return jspb.Message.getField(this, 2) != null;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.ConfigUpdate.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.ConfigUpdate.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.ConfigUpdate} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ConfigUpdate.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    efSearch: jspb.Message.getFieldWithDefault(msg, 2, 0),
    efConstruction: jspb.Message.getFieldWithDefault(msg, 3, 0),
    m: jspb.Message.getFieldWithDefault(msg, 4, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.ConfigUpdate}
 */
proto.hyperspace.ConfigUpdate.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.ConfigUpdate;
  return proto.hyperspace.ConfigUpdate.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.ConfigUpdate} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.ConfigUpdate}
 */
proto.hyperspace.ConfigUpdate.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setEfSearch(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setEfConstruction(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setM(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.ConfigUpdate.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.ConfigUpdate.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.ConfigUpdate} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ConfigUpdate.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 2));
  if (f != null) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 3));
  if (f != null) {
    writer.writeUint32(
      3,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 4));
  if (f != null) {
    writer.writeUint32(
      4,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.ConfigUpdate.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ConfigUpdate} returns this
 */
proto.hyperspace.ConfigUpdate.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint32 ef_search = 2;
 * @return {number}
 */
proto.hyperspace.ConfigUpdate.prototype.getEfSearch = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.ConfigUpdate} returns this
 */
proto.hyperspace.ConfigUpdate.prototype.setEfSearch = function(value) {
  return jspb.Message.setField(this, 2, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.ConfigUpdate} returns this
 */
proto.hyperspace.ConfigUpdate.prototype.clearEfSearch = function() {
  return jspb.Message.setField(this, 2, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.ConfigUpdate.prototype.hasEfSearch = function() {
  return jspb.Message.getField(this, 2) != null;
};


/**
 * optional uint32 ef_construction = 3;
 * @return {number}
 */
proto.hyperspace.ConfigUpdate.prototype.getEfConstruction = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.ConfigUpdate} returns this
 */
proto.hyperspace.ConfigUpdate.prototype.setEfConstruction = function(value) {
  return jspb.Message.setField(this, 3, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.ConfigUpdate} returns this
 */
proto.hyperspace.ConfigUpdate.prototype.clearEfConstruction = function() {
  return jspb.Message.setField(this, 3, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.ConfigUpdate.prototype.hasEfConstruction = function() {
  return jspb.Message.getField(this, 3) != null;
};


/**
 * optional uint32 m = 4;
 * @return {number}
 */
proto.hyperspace.ConfigUpdate.prototype.getM = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 4, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.ConfigUpdate} returns this
 */
proto.hyperspace.ConfigUpdate.prototype.setM = function(value) {
  return jspb.Message.setField(this, 4, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.ConfigUpdate} returns this
 */
proto.hyperspace.ConfigUpdate.prototype.clearM = function() {
  return jspb.Message.setField(this, 4, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.ConfigUpdate.prototype.hasM = function() {
  return jspb.Message.getField(this, 4) != null;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.VacuumFilterQuery.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.VacuumFilterQuery.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.VacuumFilterQuery} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VacuumFilterQuery.toObject = function(includeInstance, msg) {
  var f, obj = {
    key: jspb.Message.getFieldWithDefault(msg, 1, ""),
    op: jspb.Message.getFieldWithDefault(msg, 2, ""),
    value: jspb.Message.getFloatingPointFieldWithDefault(msg, 3, 0.0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.VacuumFilterQuery}
 */
proto.hyperspace.VacuumFilterQuery.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.VacuumFilterQuery;
  return proto.hyperspace.VacuumFilterQuery.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.VacuumFilterQuery} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.VacuumFilterQuery}
 */
proto.hyperspace.VacuumFilterQuery.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setKey(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setOp(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readDouble());
      msg.setValue(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.VacuumFilterQuery.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.VacuumFilterQuery.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.VacuumFilterQuery} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VacuumFilterQuery.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getKey();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getOp();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
  f = message.getValue();
  if (f !== 0.0) {
    writer.writeDouble(
      3,
      f
    );
  }
};


/**
 * optional string key = 1;
 * @return {string}
 */
proto.hyperspace.VacuumFilterQuery.prototype.getKey = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.VacuumFilterQuery} returns this
 */
proto.hyperspace.VacuumFilterQuery.prototype.setKey = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional string op = 2;
 * @return {string}
 */
proto.hyperspace.VacuumFilterQuery.prototype.getOp = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.VacuumFilterQuery} returns this
 */
proto.hyperspace.VacuumFilterQuery.prototype.setOp = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};


/**
 * optional double value = 3;
 * @return {number}
 */
proto.hyperspace.VacuumFilterQuery.prototype.getValue = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 3, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.VacuumFilterQuery} returns this
 */
proto.hyperspace.VacuumFilterQuery.prototype.setValue = function(value) {
  return jspb.Message.setProto3FloatField(this, 3, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.ReconsolidationRequest.repeatedFields_ = [2];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.ReconsolidationRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.ReconsolidationRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.ReconsolidationRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ReconsolidationRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    targetVectorList: (f = jspb.Message.getRepeatedFloatingPointField(msg, 2)) == null ? undefined : f,
    learningRate: jspb.Message.getFloatingPointFieldWithDefault(msg, 3, 0.0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.ReconsolidationRequest}
 */
proto.hyperspace.ReconsolidationRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.ReconsolidationRequest;
  return proto.hyperspace.ReconsolidationRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.ReconsolidationRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.ReconsolidationRequest}
 */
proto.hyperspace.ReconsolidationRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedDouble() : [reader.readDouble()]);
      for (var i = 0; i < values.length; i++) {
        msg.addTargetVector(values[i]);
      }
      break;
    case 3:
      var value = /** @type {number} */ (reader.readDouble());
      msg.setLearningRate(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.ReconsolidationRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.ReconsolidationRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.ReconsolidationRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ReconsolidationRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getTargetVectorList();
  if (f.length > 0) {
    writer.writePackedDouble(
      2,
      f
    );
  }
  f = message.getLearningRate();
  if (f !== 0.0) {
    writer.writeDouble(
      3,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.ReconsolidationRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ReconsolidationRequest} returns this
 */
proto.hyperspace.ReconsolidationRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * repeated double target_vector = 2;
 * @return {!Array<number>}
 */
proto.hyperspace.ReconsolidationRequest.prototype.getTargetVectorList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 2));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.ReconsolidationRequest} returns this
 */
proto.hyperspace.ReconsolidationRequest.prototype.setTargetVectorList = function(value) {
  return jspb.Message.setField(this, 2, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.ReconsolidationRequest} returns this
 */
proto.hyperspace.ReconsolidationRequest.prototype.addTargetVector = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 2, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.ReconsolidationRequest} returns this
 */
proto.hyperspace.ReconsolidationRequest.prototype.clearTargetVectorList = function() {
  return this.setTargetVectorList([]);
};


/**
 * optional double learning_rate = 3;
 * @return {number}
 */
proto.hyperspace.ReconsolidationRequest.prototype.getLearningRate = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 3, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.ReconsolidationRequest} returns this
 */
proto.hyperspace.ReconsolidationRequest.prototype.setLearningRate = function(value) {
  return jspb.Message.setProto3FloatField(this, 3, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.InsertRequest.repeatedFields_ = [2,10];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.InsertRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.InsertRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.InsertRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InsertRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    vectorList: (f = jspb.Message.getRepeatedFloatingPointField(msg, 2)) == null ? undefined : f,
    id: jspb.Message.getFieldWithDefault(msg, 3, 0),
    metadataMap: (f = msg.getMetadataMap()) ? f.toObject(includeInstance, undefined) : [],
    originNodeId: jspb.Message.getFieldWithDefault(msg, 5, ""),
    logicalClock: jspb.Message.getFieldWithDefault(msg, 6, 0),
    durability: jspb.Message.getFieldWithDefault(msg, 7, 0),
    typedMetadataMap: (f = msg.getTypedMetadataMap()) ? f.toObject(includeInstance, proto.hyperspace.MetadataValue.toObject) : [],
    payload: msg.getPayload_asB64(),
    vectorF32List: (f = jspb.Message.getRepeatedFloatingPointField(msg, 10)) == null ? undefined : f
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.InsertRequest}
 */
proto.hyperspace.InsertRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.InsertRequest;
  return proto.hyperspace.InsertRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.InsertRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.InsertRequest}
 */
proto.hyperspace.InsertRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedDouble() : [reader.readDouble()]);
      for (var i = 0; i < values.length; i++) {
        msg.addVector(values[i]);
      }
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    case 4:
      var value = msg.getMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readString, null, "", "");
         });
      break;
    case 5:
      var value = /** @type {string} */ (reader.readString());
      msg.setOriginNodeId(value);
      break;
    case 6:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setLogicalClock(value);
      break;
    case 7:
      var value = /** @type {!proto.hyperspace.DurabilityLevel} */ (reader.readEnum());
      msg.setDurability(value);
      break;
    case 8:
      var value = msg.getTypedMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readMessage, proto.hyperspace.MetadataValue.deserializeBinaryFromReader, "", new proto.hyperspace.MetadataValue());
         });
      break;
    case 9:
      var value = /** @type {!Uint8Array} */ (reader.readBytes());
      msg.setPayload(value);
      break;
    case 10:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedFloat() : [reader.readFloat()]);
      for (var i = 0; i < values.length; i++) {
        msg.addVectorF32(values[i]);
      }
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.InsertRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.InsertRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.InsertRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InsertRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getVectorList();
  if (f.length > 0) {
    writer.writePackedDouble(
      2,
      f
    );
  }
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      3,
      f
    );
  }
  f = message.getMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(4, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeString);
  }
  f = message.getOriginNodeId();
  if (f.length > 0) {
    writer.writeString(
      5,
      f
    );
  }
  f = message.getLogicalClock();
  if (f !== 0) {
    writer.writeUint64(
      6,
      f
    );
  }
  f = message.getDurability();
  if (f !== 0.0) {
    writer.writeEnum(
      7,
      f
    );
  }
  f = message.getTypedMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(8, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeMessage, proto.hyperspace.MetadataValue.serializeBinaryToWriter);
  }
  f = /** @type {!(string|Uint8Array)} */ (jspb.Message.getField(message, 9));
  if (f != null) {
    writer.writeBytes(
      9,
      f
    );
  }
  f = message.getVectorF32List();
  if (f.length > 0) {
    writer.writePackedFloat(
      10,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.InsertRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.InsertRequest} returns this
 */
proto.hyperspace.InsertRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * repeated double vector = 2;
 * @return {!Array<number>}
 */
proto.hyperspace.InsertRequest.prototype.getVectorList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 2));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.InsertRequest} returns this
 */
proto.hyperspace.InsertRequest.prototype.setVectorList = function(value) {
  return jspb.Message.setField(this, 2, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.InsertRequest} returns this
 */
proto.hyperspace.InsertRequest.prototype.addVector = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 2, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.InsertRequest} returns this
 */
proto.hyperspace.InsertRequest.prototype.clearVectorList = function() {
  return this.setVectorList([]);
};


/**
 * optional uint32 id = 3;
 * @return {number}
 */
proto.hyperspace.InsertRequest.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.InsertRequest} returns this
 */
proto.hyperspace.InsertRequest.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};


/**
 * map<string, string> metadata = 4;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,string>}
 */
proto.hyperspace.InsertRequest.prototype.getMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,string>} */ (
      jspb.Message.getMapField(this, 4, opt_noLazyCreate,
      null));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.InsertRequest} returns this
 */
proto.hyperspace.InsertRequest.prototype.clearMetadataMap = function() {
  this.getMetadataMap().clear();
  return this;};


/**
 * optional string origin_node_id = 5;
 * @return {string}
 */
proto.hyperspace.InsertRequest.prototype.getOriginNodeId = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 5, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.InsertRequest} returns this
 */
proto.hyperspace.InsertRequest.prototype.setOriginNodeId = function(value) {
  return jspb.Message.setProto3StringField(this, 5, value);
};


/**
 * optional uint64 logical_clock = 6;
 * @return {number}
 */
proto.hyperspace.InsertRequest.prototype.getLogicalClock = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 6, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.InsertRequest} returns this
 */
proto.hyperspace.InsertRequest.prototype.setLogicalClock = function(value) {
  return jspb.Message.setProto3IntField(this, 6, value);
};


/**
 * optional DurabilityLevel durability = 7;
 * @return {!proto.hyperspace.DurabilityLevel}
 */
proto.hyperspace.InsertRequest.prototype.getDurability = function() {
  return /** @type {!proto.hyperspace.DurabilityLevel} */ (jspb.Message.getFieldWithDefault(this, 7, 0));
};


/**
 * @param {!proto.hyperspace.DurabilityLevel} value
 * @return {!proto.hyperspace.InsertRequest} returns this
 */
proto.hyperspace.InsertRequest.prototype.setDurability = function(value) {
  return jspb.Message.setProto3EnumField(this, 7, value);
};


/**
 * map<string, MetadataValue> typed_metadata = 8;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,!proto.hyperspace.MetadataValue>}
 */
proto.hyperspace.InsertRequest.prototype.getTypedMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,!proto.hyperspace.MetadataValue>} */ (
      jspb.Message.getMapField(this, 8, opt_noLazyCreate,
      proto.hyperspace.MetadataValue));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.InsertRequest} returns this
 */
proto.hyperspace.InsertRequest.prototype.clearTypedMetadataMap = function() {
  this.getTypedMetadataMap().clear();
  return this;};


/**
 * optional bytes payload = 9;
 * @return {!(string|Uint8Array)}
 */
proto.hyperspace.InsertRequest.prototype.getPayload = function() {
  return /** @type {!(string|Uint8Array)} */ (jspb.Message.getFieldWithDefault(this, 9, ""));
};


/**
 * optional bytes payload = 9;
 * This is a type-conversion wrapper around `getPayload()`
 * @return {string}
 */
proto.hyperspace.InsertRequest.prototype.getPayload_asB64 = function() {
  return /** @type {string} */ (jspb.Message.bytesAsB64(
      this.getPayload()));
};


/**
 * optional bytes payload = 9;
 * Note that Uint8Array is not supported on all browsers.
 * @see http://caniuse.com/Uint8Array
 * This is a type-conversion wrapper around `getPayload()`
 * @return {!Uint8Array}
 */
proto.hyperspace.InsertRequest.prototype.getPayload_asU8 = function() {
  return /** @type {!Uint8Array} */ (jspb.Message.bytesAsU8(
      this.getPayload()));
};


/**
 * @param {!(string|Uint8Array)} value
 * @return {!proto.hyperspace.InsertRequest} returns this
 */
proto.hyperspace.InsertRequest.prototype.setPayload = function(value) {
  return jspb.Message.setField(this, 9, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.InsertRequest} returns this
 */
proto.hyperspace.InsertRequest.prototype.clearPayload = function() {
  return jspb.Message.setField(this, 9, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.InsertRequest.prototype.hasPayload = function() {
  return jspb.Message.getField(this, 9) != null;
};


/**
 * repeated float vector_f32 = 10;
 * @return {!Array<number>}
 */
proto.hyperspace.InsertRequest.prototype.getVectorF32List = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 10));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.InsertRequest} returns this
 */
proto.hyperspace.InsertRequest.prototype.setVectorF32List = function(value) {
  return jspb.Message.setField(this, 10, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.InsertRequest} returns this
 */
proto.hyperspace.InsertRequest.prototype.addVectorF32 = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 10, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.InsertRequest} returns this
 */
proto.hyperspace.InsertRequest.prototype.clearVectorF32List = function() {
  return this.setVectorF32List([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.VectorData.repeatedFields_ = [1,5];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.VectorData.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.VectorData.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.VectorData} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VectorData.toObject = function(includeInstance, msg) {
  var f, obj = {
    vectorList: (f = jspb.Message.getRepeatedFloatingPointField(msg, 1)) == null ? undefined : f,
    id: jspb.Message.getFieldWithDefault(msg, 2, 0),
    metadataMap: (f = msg.getMetadataMap()) ? f.toObject(includeInstance, undefined) : [],
    typedMetadataMap: (f = msg.getTypedMetadataMap()) ? f.toObject(includeInstance, proto.hyperspace.MetadataValue.toObject) : [],
    vectorF32List: (f = jspb.Message.getRepeatedFloatingPointField(msg, 5)) == null ? undefined : f
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.VectorData}
 */
proto.hyperspace.VectorData.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.VectorData;
  return proto.hyperspace.VectorData.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.VectorData} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.VectorData}
 */
proto.hyperspace.VectorData.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedDouble() : [reader.readDouble()]);
      for (var i = 0; i < values.length; i++) {
        msg.addVector(values[i]);
      }
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    case 3:
      var value = msg.getMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readString, null, "", "");
         });
      break;
    case 4:
      var value = msg.getTypedMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readMessage, proto.hyperspace.MetadataValue.deserializeBinaryFromReader, "", new proto.hyperspace.MetadataValue());
         });
      break;
    case 5:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedFloat() : [reader.readFloat()]);
      for (var i = 0; i < values.length; i++) {
        msg.addVectorF32(values[i]);
      }
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.VectorData.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.VectorData.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.VectorData} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VectorData.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getVectorList();
  if (f.length > 0) {
    writer.writePackedDouble(
      1,
      f
    );
  }
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(3, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeString);
  }
  f = message.getTypedMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(4, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeMessage, proto.hyperspace.MetadataValue.serializeBinaryToWriter);
  }
  f = message.getVectorF32List();
  if (f.length > 0) {
    writer.writePackedFloat(
      5,
      f
    );
  }
};


/**
 * repeated double vector = 1;
 * @return {!Array<number>}
 */
proto.hyperspace.VectorData.prototype.getVectorList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 1));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.VectorData} returns this
 */
proto.hyperspace.VectorData.prototype.setVectorList = function(value) {
  return jspb.Message.setField(this, 1, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.VectorData} returns this
 */
proto.hyperspace.VectorData.prototype.addVector = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 1, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.VectorData} returns this
 */
proto.hyperspace.VectorData.prototype.clearVectorList = function() {
  return this.setVectorList([]);
};


/**
 * optional uint32 id = 2;
 * @return {number}
 */
proto.hyperspace.VectorData.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.VectorData} returns this
 */
proto.hyperspace.VectorData.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * map<string, string> metadata = 3;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,string>}
 */
proto.hyperspace.VectorData.prototype.getMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,string>} */ (
      jspb.Message.getMapField(this, 3, opt_noLazyCreate,
      null));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.VectorData} returns this
 */
proto.hyperspace.VectorData.prototype.clearMetadataMap = function() {
  this.getMetadataMap().clear();
  return this;};


/**
 * map<string, MetadataValue> typed_metadata = 4;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,!proto.hyperspace.MetadataValue>}
 */
proto.hyperspace.VectorData.prototype.getTypedMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,!proto.hyperspace.MetadataValue>} */ (
      jspb.Message.getMapField(this, 4, opt_noLazyCreate,
      proto.hyperspace.MetadataValue));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.VectorData} returns this
 */
proto.hyperspace.VectorData.prototype.clearTypedMetadataMap = function() {
  this.getTypedMetadataMap().clear();
  return this;};


/**
 * repeated float vector_f32 = 5;
 * @return {!Array<number>}
 */
proto.hyperspace.VectorData.prototype.getVectorF32List = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 5));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.VectorData} returns this
 */
proto.hyperspace.VectorData.prototype.setVectorF32List = function(value) {
  return jspb.Message.setField(this, 5, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.VectorData} returns this
 */
proto.hyperspace.VectorData.prototype.addVectorF32 = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 5, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.VectorData} returns this
 */
proto.hyperspace.VectorData.prototype.clearVectorF32List = function() {
  return this.setVectorF32List([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.BatchInsertRequest.repeatedFields_ = [2];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.BatchInsertRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.BatchInsertRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.BatchInsertRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.BatchInsertRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    vectorsList: jspb.Message.toObjectList(msg.getVectorsList(),
    proto.hyperspace.VectorData.toObject, includeInstance),
    originNodeId: jspb.Message.getFieldWithDefault(msg, 3, ""),
    logicalClock: jspb.Message.getFieldWithDefault(msg, 4, 0),
    durability: jspb.Message.getFieldWithDefault(msg, 5, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.BatchInsertRequest}
 */
proto.hyperspace.BatchInsertRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.BatchInsertRequest;
  return proto.hyperspace.BatchInsertRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.BatchInsertRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.BatchInsertRequest}
 */
proto.hyperspace.BatchInsertRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = new proto.hyperspace.VectorData;
      reader.readMessage(value,proto.hyperspace.VectorData.deserializeBinaryFromReader);
      msg.addVectors(value);
      break;
    case 3:
      var value = /** @type {string} */ (reader.readString());
      msg.setOriginNodeId(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setLogicalClock(value);
      break;
    case 5:
      var value = /** @type {!proto.hyperspace.DurabilityLevel} */ (reader.readEnum());
      msg.setDurability(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.BatchInsertRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.BatchInsertRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.BatchInsertRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.BatchInsertRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getVectorsList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      2,
      f,
      proto.hyperspace.VectorData.serializeBinaryToWriter
    );
  }
  f = message.getOriginNodeId();
  if (f.length > 0) {
    writer.writeString(
      3,
      f
    );
  }
  f = message.getLogicalClock();
  if (f !== 0) {
    writer.writeUint64(
      4,
      f
    );
  }
  f = message.getDurability();
  if (f !== 0.0) {
    writer.writeEnum(
      5,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.BatchInsertRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.BatchInsertRequest} returns this
 */
proto.hyperspace.BatchInsertRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * repeated VectorData vectors = 2;
 * @return {!Array<!proto.hyperspace.VectorData>}
 */
proto.hyperspace.BatchInsertRequest.prototype.getVectorsList = function() {
  return /** @type{!Array<!proto.hyperspace.VectorData>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.VectorData, 2));
};


/**
 * @param {!Array<!proto.hyperspace.VectorData>} value
 * @return {!proto.hyperspace.BatchInsertRequest} returns this
*/
proto.hyperspace.BatchInsertRequest.prototype.setVectorsList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 2, value);
};


/**
 * @param {!proto.hyperspace.VectorData=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.VectorData}
 */
proto.hyperspace.BatchInsertRequest.prototype.addVectors = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 2, opt_value, proto.hyperspace.VectorData, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.BatchInsertRequest} returns this
 */
proto.hyperspace.BatchInsertRequest.prototype.clearVectorsList = function() {
  return this.setVectorsList([]);
};


/**
 * optional string origin_node_id = 3;
 * @return {string}
 */
proto.hyperspace.BatchInsertRequest.prototype.getOriginNodeId = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 3, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.BatchInsertRequest} returns this
 */
proto.hyperspace.BatchInsertRequest.prototype.setOriginNodeId = function(value) {
  return jspb.Message.setProto3StringField(this, 3, value);
};


/**
 * optional uint64 logical_clock = 4;
 * @return {number}
 */
proto.hyperspace.BatchInsertRequest.prototype.getLogicalClock = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 4, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.BatchInsertRequest} returns this
 */
proto.hyperspace.BatchInsertRequest.prototype.setLogicalClock = function(value) {
  return jspb.Message.setProto3IntField(this, 4, value);
};


/**
 * optional DurabilityLevel durability = 5;
 * @return {!proto.hyperspace.DurabilityLevel}
 */
proto.hyperspace.BatchInsertRequest.prototype.getDurability = function() {
  return /** @type {!proto.hyperspace.DurabilityLevel} */ (jspb.Message.getFieldWithDefault(this, 5, 0));
};


/**
 * @param {!proto.hyperspace.DurabilityLevel} value
 * @return {!proto.hyperspace.BatchInsertRequest} returns this
 */
proto.hyperspace.BatchInsertRequest.prototype.setDurability = function(value) {
  return jspb.Message.setProto3EnumField(this, 5, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.InsertTextRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.InsertTextRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.InsertTextRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InsertTextRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    id: jspb.Message.getFieldWithDefault(msg, 2, 0),
    text: jspb.Message.getFieldWithDefault(msg, 3, ""),
    metadataMap: (f = msg.getMetadataMap()) ? f.toObject(includeInstance, undefined) : [],
    durability: jspb.Message.getFieldWithDefault(msg, 5, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.InsertTextRequest}
 */
proto.hyperspace.InsertTextRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.InsertTextRequest;
  return proto.hyperspace.InsertTextRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.InsertTextRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.InsertTextRequest}
 */
proto.hyperspace.InsertTextRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    case 3:
      var value = /** @type {string} */ (reader.readString());
      msg.setText(value);
      break;
    case 4:
      var value = msg.getMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readString, null, "", "");
         });
      break;
    case 5:
      var value = /** @type {!proto.hyperspace.DurabilityLevel} */ (reader.readEnum());
      msg.setDurability(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.InsertTextRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.InsertTextRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.InsertTextRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InsertTextRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getText();
  if (f.length > 0) {
    writer.writeString(
      3,
      f
    );
  }
  f = message.getMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(4, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeString);
  }
  f = message.getDurability();
  if (f !== 0.0) {
    writer.writeEnum(
      5,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.InsertTextRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.InsertTextRequest} returns this
 */
proto.hyperspace.InsertTextRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint32 id = 2;
 * @return {number}
 */
proto.hyperspace.InsertTextRequest.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.InsertTextRequest} returns this
 */
proto.hyperspace.InsertTextRequest.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional string text = 3;
 * @return {string}
 */
proto.hyperspace.InsertTextRequest.prototype.getText = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 3, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.InsertTextRequest} returns this
 */
proto.hyperspace.InsertTextRequest.prototype.setText = function(value) {
  return jspb.Message.setProto3StringField(this, 3, value);
};


/**
 * map<string, string> metadata = 4;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,string>}
 */
proto.hyperspace.InsertTextRequest.prototype.getMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,string>} */ (
      jspb.Message.getMapField(this, 4, opt_noLazyCreate,
      null));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.InsertTextRequest} returns this
 */
proto.hyperspace.InsertTextRequest.prototype.clearMetadataMap = function() {
  this.getMetadataMap().clear();
  return this;};


/**
 * optional DurabilityLevel durability = 5;
 * @return {!proto.hyperspace.DurabilityLevel}
 */
proto.hyperspace.InsertTextRequest.prototype.getDurability = function() {
  return /** @type {!proto.hyperspace.DurabilityLevel} */ (jspb.Message.getFieldWithDefault(this, 5, 0));
};


/**
 * @param {!proto.hyperspace.DurabilityLevel} value
 * @return {!proto.hyperspace.InsertTextRequest} returns this
 */
proto.hyperspace.InsertTextRequest.prototype.setDurability = function(value) {
  return jspb.Message.setProto3EnumField(this, 5, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.VectorizeRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.VectorizeRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.VectorizeRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VectorizeRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    text: jspb.Message.getFieldWithDefault(msg, 1, ""),
    metric: jspb.Message.getFieldWithDefault(msg, 2, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.VectorizeRequest}
 */
proto.hyperspace.VectorizeRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.VectorizeRequest;
  return proto.hyperspace.VectorizeRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.VectorizeRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.VectorizeRequest}
 */
proto.hyperspace.VectorizeRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setText(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setMetric(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.VectorizeRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.VectorizeRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.VectorizeRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VectorizeRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getText();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getMetric();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
};


/**
 * optional string text = 1;
 * @return {string}
 */
proto.hyperspace.VectorizeRequest.prototype.getText = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.VectorizeRequest} returns this
 */
proto.hyperspace.VectorizeRequest.prototype.setText = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional string metric = 2;
 * @return {string}
 */
proto.hyperspace.VectorizeRequest.prototype.getMetric = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.VectorizeRequest} returns this
 */
proto.hyperspace.VectorizeRequest.prototype.setMetric = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.VectorizeResponse.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.VectorizeResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.VectorizeResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.VectorizeResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VectorizeResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    vectorList: (f = jspb.Message.getRepeatedFloatingPointField(msg, 1)) == null ? undefined : f
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.VectorizeResponse}
 */
proto.hyperspace.VectorizeResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.VectorizeResponse;
  return proto.hyperspace.VectorizeResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.VectorizeResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.VectorizeResponse}
 */
proto.hyperspace.VectorizeResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedDouble() : [reader.readDouble()]);
      for (var i = 0; i < values.length; i++) {
        msg.addVector(values[i]);
      }
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.VectorizeResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.VectorizeResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.VectorizeResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VectorizeResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getVectorList();
  if (f.length > 0) {
    writer.writePackedDouble(
      1,
      f
    );
  }
};


/**
 * repeated double vector = 1;
 * @return {!Array<number>}
 */
proto.hyperspace.VectorizeResponse.prototype.getVectorList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 1));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.VectorizeResponse} returns this
 */
proto.hyperspace.VectorizeResponse.prototype.setVectorList = function(value) {
  return jspb.Message.setField(this, 1, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.VectorizeResponse} returns this
 */
proto.hyperspace.VectorizeResponse.prototype.addVector = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 1, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.VectorizeResponse} returns this
 */
proto.hyperspace.VectorizeResponse.prototype.clearVectorList = function() {
  return this.setVectorList([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.SearchTextRequest.repeatedFields_ = [5];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.SearchTextRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.SearchTextRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.SearchTextRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SearchTextRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    text: jspb.Message.getFieldWithDefault(msg, 2, ""),
    topK: jspb.Message.getFieldWithDefault(msg, 3, 0),
    filterMap: (f = msg.getFilterMap()) ? f.toObject(includeInstance, undefined) : [],
    filtersList: jspb.Message.toObjectList(msg.getFiltersList(),
    proto.hyperspace.Filter.toObject, includeInstance),
    bm25Options: (f = msg.getBm25Options()) && proto.hyperspace.Bm25Options.toObject(includeInstance, f),
    hybridAlpha: jspb.Message.getFloatingPointFieldWithDefault(msg, 7, 0.0),
    includePayload: jspb.Message.getBooleanFieldWithDefault(msg, 8, false),
    componentWeightsMap: (f = msg.getComponentWeightsMap()) ? f.toObject(includeInstance, undefined) : [],
    efSearch: jspb.Message.getFieldWithDefault(msg, 10, 0),
    graphDepth: jspb.Message.getFieldWithDefault(msg, 11, 0),
    graphLimit: jspb.Message.getFieldWithDefault(msg, 12, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.SearchTextRequest}
 */
proto.hyperspace.SearchTextRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.SearchTextRequest;
  return proto.hyperspace.SearchTextRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.SearchTextRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.SearchTextRequest}
 */
proto.hyperspace.SearchTextRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setText(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setTopK(value);
      break;
    case 4:
      var value = msg.getFilterMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readString, null, "", "");
         });
      break;
    case 5:
      var value = new proto.hyperspace.Filter;
      reader.readMessage(value,proto.hyperspace.Filter.deserializeBinaryFromReader);
      msg.addFilters(value);
      break;
    case 6:
      var value = new proto.hyperspace.Bm25Options;
      reader.readMessage(value,proto.hyperspace.Bm25Options.deserializeBinaryFromReader);
      msg.setBm25Options(value);
      break;
    case 7:
      var value = /** @type {number} */ (reader.readFloat());
      msg.setHybridAlpha(value);
      break;
    case 8:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setIncludePayload(value);
      break;
    case 9:
      var value = msg.getComponentWeightsMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readFloat, null, "", 0.0);
         });
      break;
    case 10:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setEfSearch(value);
      break;
    case 11:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setGraphDepth(value);
      break;
    case 12:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setGraphLimit(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.SearchTextRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.SearchTextRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.SearchTextRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SearchTextRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getText();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
  f = message.getTopK();
  if (f !== 0) {
    writer.writeUint32(
      3,
      f
    );
  }
  f = message.getFilterMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(4, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeString);
  }
  f = message.getFiltersList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      5,
      f,
      proto.hyperspace.Filter.serializeBinaryToWriter
    );
  }
  f = message.getBm25Options();
  if (f != null) {
    writer.writeMessage(
      6,
      f,
      proto.hyperspace.Bm25Options.serializeBinaryToWriter
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 7));
  if (f != null) {
    writer.writeFloat(
      7,
      f
    );
  }
  f = message.getIncludePayload();
  if (f) {
    writer.writeBool(
      8,
      f
    );
  }
  f = message.getComponentWeightsMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(9, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeFloat);
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 10));
  if (f != null) {
    writer.writeUint32(
      10,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 11));
  if (f != null) {
    writer.writeUint32(
      11,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 12));
  if (f != null) {
    writer.writeUint32(
      12,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.SearchTextRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional string text = 2;
 * @return {string}
 */
proto.hyperspace.SearchTextRequest.prototype.getText = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.setText = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};


/**
 * optional uint32 top_k = 3;
 * @return {number}
 */
proto.hyperspace.SearchTextRequest.prototype.getTopK = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.setTopK = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};


/**
 * map<string, string> filter = 4;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,string>}
 */
proto.hyperspace.SearchTextRequest.prototype.getFilterMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,string>} */ (
      jspb.Message.getMapField(this, 4, opt_noLazyCreate,
      null));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.clearFilterMap = function() {
  this.getFilterMap().clear();
  return this;};


/**
 * repeated Filter filters = 5;
 * @return {!Array<!proto.hyperspace.Filter>}
 */
proto.hyperspace.SearchTextRequest.prototype.getFiltersList = function() {
  return /** @type{!Array<!proto.hyperspace.Filter>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.Filter, 5));
};


/**
 * @param {!Array<!proto.hyperspace.Filter>} value
 * @return {!proto.hyperspace.SearchTextRequest} returns this
*/
proto.hyperspace.SearchTextRequest.prototype.setFiltersList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 5, value);
};


/**
 * @param {!proto.hyperspace.Filter=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.Filter}
 */
proto.hyperspace.SearchTextRequest.prototype.addFilters = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 5, opt_value, proto.hyperspace.Filter, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.clearFiltersList = function() {
  return this.setFiltersList([]);
};


/**
 * optional Bm25Options bm25_options = 6;
 * @return {?proto.hyperspace.Bm25Options}
 */
proto.hyperspace.SearchTextRequest.prototype.getBm25Options = function() {
  return /** @type{?proto.hyperspace.Bm25Options} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.Bm25Options, 6));
};


/**
 * @param {?proto.hyperspace.Bm25Options|undefined} value
 * @return {!proto.hyperspace.SearchTextRequest} returns this
*/
proto.hyperspace.SearchTextRequest.prototype.setBm25Options = function(value) {
  return jspb.Message.setWrapperField(this, 6, value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.clearBm25Options = function() {
  return this.setBm25Options(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.SearchTextRequest.prototype.hasBm25Options = function() {
  return jspb.Message.getField(this, 6) != null;
};


/**
 * optional float hybrid_alpha = 7;
 * @return {number}
 */
proto.hyperspace.SearchTextRequest.prototype.getHybridAlpha = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 7, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.setHybridAlpha = function(value) {
  return jspb.Message.setField(this, 7, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.clearHybridAlpha = function() {
  return jspb.Message.setField(this, 7, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.SearchTextRequest.prototype.hasHybridAlpha = function() {
  return jspb.Message.getField(this, 7) != null;
};


/**
 * optional bool include_payload = 8;
 * @return {boolean}
 */
proto.hyperspace.SearchTextRequest.prototype.getIncludePayload = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 8, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.setIncludePayload = function(value) {
  return jspb.Message.setProto3BooleanField(this, 8, value);
};


/**
 * map<string, float> component_weights = 9;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,number>}
 */
proto.hyperspace.SearchTextRequest.prototype.getComponentWeightsMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,number>} */ (
      jspb.Message.getMapField(this, 9, opt_noLazyCreate,
      null));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.clearComponentWeightsMap = function() {
  this.getComponentWeightsMap().clear();
  return this;};


/**
 * optional uint32 ef_search = 10;
 * @return {number}
 */
proto.hyperspace.SearchTextRequest.prototype.getEfSearch = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 10, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.setEfSearch = function(value) {
  return jspb.Message.setField(this, 10, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.clearEfSearch = function() {
  return jspb.Message.setField(this, 10, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.SearchTextRequest.prototype.hasEfSearch = function() {
  return jspb.Message.getField(this, 10) != null;
};


/**
 * optional uint32 graph_depth = 11;
 * @return {number}
 */
proto.hyperspace.SearchTextRequest.prototype.getGraphDepth = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 11, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.setGraphDepth = function(value) {
  return jspb.Message.setField(this, 11, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.clearGraphDepth = function() {
  return jspb.Message.setField(this, 11, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.SearchTextRequest.prototype.hasGraphDepth = function() {
  return jspb.Message.getField(this, 11) != null;
};


/**
 * optional uint32 graph_limit = 12;
 * @return {number}
 */
proto.hyperspace.SearchTextRequest.prototype.getGraphLimit = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 12, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.setGraphLimit = function(value) {
  return jspb.Message.setField(this, 12, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.SearchTextRequest} returns this
 */
proto.hyperspace.SearchTextRequest.prototype.clearGraphLimit = function() {
  return jspb.Message.setField(this, 12, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.SearchTextRequest.prototype.hasGraphLimit = function() {
  return jspb.Message.getField(this, 12) != null;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.Bm25Options.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.Bm25Options.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.Bm25Options} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.Bm25Options.toObject = function(includeInstance, msg) {
  var f, obj = {
    method: jspb.Message.getFieldWithDefault(msg, 1, ""),
    k1: jspb.Message.getFloatingPointFieldWithDefault(msg, 2, 0.0),
    b: jspb.Message.getFloatingPointFieldWithDefault(msg, 3, 0.0),
    delta: jspb.Message.getFloatingPointFieldWithDefault(msg, 4, 0.0),
    language: jspb.Message.getFieldWithDefault(msg, 5, ""),
    ngrams: jspb.Message.getFieldWithDefault(msg, 6, 0),
    fusionMethod: jspb.Message.getFieldWithDefault(msg, 7, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.Bm25Options}
 */
proto.hyperspace.Bm25Options.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.Bm25Options;
  return proto.hyperspace.Bm25Options.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.Bm25Options} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.Bm25Options}
 */
proto.hyperspace.Bm25Options.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setMethod(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readFloat());
      msg.setK1(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readFloat());
      msg.setB(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readFloat());
      msg.setDelta(value);
      break;
    case 5:
      var value = /** @type {string} */ (reader.readString());
      msg.setLanguage(value);
      break;
    case 6:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setNgrams(value);
      break;
    case 7:
      var value = /** @type {string} */ (reader.readString());
      msg.setFusionMethod(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.Bm25Options.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.Bm25Options.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.Bm25Options} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.Bm25Options.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = /** @type {string} */ (jspb.Message.getField(message, 1));
  if (f != null) {
    writer.writeString(
      1,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 2));
  if (f != null) {
    writer.writeFloat(
      2,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 3));
  if (f != null) {
    writer.writeFloat(
      3,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 4));
  if (f != null) {
    writer.writeFloat(
      4,
      f
    );
  }
  f = /** @type {string} */ (jspb.Message.getField(message, 5));
  if (f != null) {
    writer.writeString(
      5,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 6));
  if (f != null) {
    writer.writeUint32(
      6,
      f
    );
  }
  f = /** @type {string} */ (jspb.Message.getField(message, 7));
  if (f != null) {
    writer.writeString(
      7,
      f
    );
  }
};


/**
 * optional string method = 1;
 * @return {string}
 */
proto.hyperspace.Bm25Options.prototype.getMethod = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.Bm25Options} returns this
 */
proto.hyperspace.Bm25Options.prototype.setMethod = function(value) {
  return jspb.Message.setField(this, 1, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.Bm25Options} returns this
 */
proto.hyperspace.Bm25Options.prototype.clearMethod = function() {
  return jspb.Message.setField(this, 1, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Bm25Options.prototype.hasMethod = function() {
  return jspb.Message.getField(this, 1) != null;
};


/**
 * optional float k1 = 2;
 * @return {number}
 */
proto.hyperspace.Bm25Options.prototype.getK1 = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 2, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.Bm25Options} returns this
 */
proto.hyperspace.Bm25Options.prototype.setK1 = function(value) {
  return jspb.Message.setField(this, 2, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.Bm25Options} returns this
 */
proto.hyperspace.Bm25Options.prototype.clearK1 = function() {
  return jspb.Message.setField(this, 2, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Bm25Options.prototype.hasK1 = function() {
  return jspb.Message.getField(this, 2) != null;
};


/**
 * optional float b = 3;
 * @return {number}
 */
proto.hyperspace.Bm25Options.prototype.getB = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 3, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.Bm25Options} returns this
 */
proto.hyperspace.Bm25Options.prototype.setB = function(value) {
  return jspb.Message.setField(this, 3, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.Bm25Options} returns this
 */
proto.hyperspace.Bm25Options.prototype.clearB = function() {
  return jspb.Message.setField(this, 3, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Bm25Options.prototype.hasB = function() {
  return jspb.Message.getField(this, 3) != null;
};


/**
 * optional float delta = 4;
 * @return {number}
 */
proto.hyperspace.Bm25Options.prototype.getDelta = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 4, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.Bm25Options} returns this
 */
proto.hyperspace.Bm25Options.prototype.setDelta = function(value) {
  return jspb.Message.setField(this, 4, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.Bm25Options} returns this
 */
proto.hyperspace.Bm25Options.prototype.clearDelta = function() {
  return jspb.Message.setField(this, 4, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Bm25Options.prototype.hasDelta = function() {
  return jspb.Message.getField(this, 4) != null;
};


/**
 * optional string language = 5;
 * @return {string}
 */
proto.hyperspace.Bm25Options.prototype.getLanguage = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 5, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.Bm25Options} returns this
 */
proto.hyperspace.Bm25Options.prototype.setLanguage = function(value) {
  return jspb.Message.setField(this, 5, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.Bm25Options} returns this
 */
proto.hyperspace.Bm25Options.prototype.clearLanguage = function() {
  return jspb.Message.setField(this, 5, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Bm25Options.prototype.hasLanguage = function() {
  return jspb.Message.getField(this, 5) != null;
};


/**
 * optional uint32 ngrams = 6;
 * @return {number}
 */
proto.hyperspace.Bm25Options.prototype.getNgrams = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 6, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.Bm25Options} returns this
 */
proto.hyperspace.Bm25Options.prototype.setNgrams = function(value) {
  return jspb.Message.setField(this, 6, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.Bm25Options} returns this
 */
proto.hyperspace.Bm25Options.prototype.clearNgrams = function() {
  return jspb.Message.setField(this, 6, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Bm25Options.prototype.hasNgrams = function() {
  return jspb.Message.getField(this, 6) != null;
};


/**
 * optional string fusion_method = 7;
 * @return {string}
 */
proto.hyperspace.Bm25Options.prototype.getFusionMethod = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 7, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.Bm25Options} returns this
 */
proto.hyperspace.Bm25Options.prototype.setFusionMethod = function(value) {
  return jspb.Message.setField(this, 7, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.Bm25Options} returns this
 */
proto.hyperspace.Bm25Options.prototype.clearFusionMethod = function() {
  return jspb.Message.setField(this, 7, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Bm25Options.prototype.hasFusionMethod = function() {
  return jspb.Message.getField(this, 7) != null;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.InsertResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.InsertResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.InsertResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InsertResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    success: jspb.Message.getBooleanFieldWithDefault(msg, 1, false)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.InsertResponse}
 */
proto.hyperspace.InsertResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.InsertResponse;
  return proto.hyperspace.InsertResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.InsertResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.InsertResponse}
 */
proto.hyperspace.InsertResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setSuccess(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.InsertResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.InsertResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.InsertResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InsertResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getSuccess();
  if (f) {
    writer.writeBool(
      1,
      f
    );
  }
};


/**
 * optional bool success = 1;
 * @return {boolean}
 */
proto.hyperspace.InsertResponse.prototype.getSuccess = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 1, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.InsertResponse} returns this
 */
proto.hyperspace.InsertResponse.prototype.setSuccess = function(value) {
  return jspb.Message.setProto3BooleanField(this, 1, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.DeleteRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.DeleteRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.DeleteRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DeleteRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    id: jspb.Message.getFieldWithDefault(msg, 2, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.DeleteRequest}
 */
proto.hyperspace.DeleteRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.DeleteRequest;
  return proto.hyperspace.DeleteRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.DeleteRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.DeleteRequest}
 */
proto.hyperspace.DeleteRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.DeleteRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.DeleteRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.DeleteRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DeleteRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.DeleteRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.DeleteRequest} returns this
 */
proto.hyperspace.DeleteRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint32 id = 2;
 * @return {number}
 */
proto.hyperspace.DeleteRequest.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.DeleteRequest} returns this
 */
proto.hyperspace.DeleteRequest.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.DeleteResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.DeleteResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.DeleteResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DeleteResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    success: jspb.Message.getBooleanFieldWithDefault(msg, 1, false)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.DeleteResponse}
 */
proto.hyperspace.DeleteResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.DeleteResponse;
  return proto.hyperspace.DeleteResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.DeleteResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.DeleteResponse}
 */
proto.hyperspace.DeleteResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setSuccess(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.DeleteResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.DeleteResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.DeleteResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DeleteResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getSuccess();
  if (f) {
    writer.writeBool(
      1,
      f
    );
  }
};


/**
 * optional bool success = 1;
 * @return {boolean}
 */
proto.hyperspace.DeleteResponse.prototype.getSuccess = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 1, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.DeleteResponse} returns this
 */
proto.hyperspace.DeleteResponse.prototype.setSuccess = function(value) {
  return jspb.Message.setProto3BooleanField(this, 1, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.GetPointsRequest.repeatedFields_ = [2];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.GetPointsRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.GetPointsRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.GetPointsRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetPointsRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    idsList: (f = jspb.Message.getRepeatedField(msg, 2)) == null ? undefined : f
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.GetPointsRequest}
 */
proto.hyperspace.GetPointsRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.GetPointsRequest;
  return proto.hyperspace.GetPointsRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.GetPointsRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.GetPointsRequest}
 */
proto.hyperspace.GetPointsRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedUint32() : [reader.readUint32()]);
      for (var i = 0; i < values.length; i++) {
        msg.addIds(values[i]);
      }
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.GetPointsRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.GetPointsRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.GetPointsRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetPointsRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getIdsList();
  if (f.length > 0) {
    writer.writePackedUint32(
      2,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.GetPointsRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.GetPointsRequest} returns this
 */
proto.hyperspace.GetPointsRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * repeated uint32 ids = 2;
 * @return {!Array<number>}
 */
proto.hyperspace.GetPointsRequest.prototype.getIdsList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedField(this, 2));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.GetPointsRequest} returns this
 */
proto.hyperspace.GetPointsRequest.prototype.setIdsList = function(value) {
  return jspb.Message.setField(this, 2, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.GetPointsRequest} returns this
 */
proto.hyperspace.GetPointsRequest.prototype.addIds = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 2, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.GetPointsRequest} returns this
 */
proto.hyperspace.GetPointsRequest.prototype.clearIdsList = function() {
  return this.setIdsList([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.GetPointsResponse.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.GetPointsResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.GetPointsResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.GetPointsResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetPointsResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    pointsList: jspb.Message.toObjectList(msg.getPointsList(),
    proto.hyperspace.VectorData.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.GetPointsResponse}
 */
proto.hyperspace.GetPointsResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.GetPointsResponse;
  return proto.hyperspace.GetPointsResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.GetPointsResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.GetPointsResponse}
 */
proto.hyperspace.GetPointsResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.VectorData;
      reader.readMessage(value,proto.hyperspace.VectorData.deserializeBinaryFromReader);
      msg.addPoints(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.GetPointsResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.GetPointsResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.GetPointsResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetPointsResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getPointsList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      1,
      f,
      proto.hyperspace.VectorData.serializeBinaryToWriter
    );
  }
};


/**
 * repeated VectorData points = 1;
 * @return {!Array<!proto.hyperspace.VectorData>}
 */
proto.hyperspace.GetPointsResponse.prototype.getPointsList = function() {
  return /** @type{!Array<!proto.hyperspace.VectorData>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.VectorData, 1));
};


/**
 * @param {!Array<!proto.hyperspace.VectorData>} value
 * @return {!proto.hyperspace.GetPointsResponse} returns this
*/
proto.hyperspace.GetPointsResponse.prototype.setPointsList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 1, value);
};


/**
 * @param {!proto.hyperspace.VectorData=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.VectorData}
 */
proto.hyperspace.GetPointsResponse.prototype.addPoints = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 1, opt_value, proto.hyperspace.VectorData, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.GetPointsResponse} returns this
 */
proto.hyperspace.GetPointsResponse.prototype.clearPointsList = function() {
  return this.setPointsList([]);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.UpdatePayloadRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.UpdatePayloadRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.UpdatePayloadRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.UpdatePayloadRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    id: jspb.Message.getFieldWithDefault(msg, 2, 0),
    metadataMap: (f = msg.getMetadataMap()) ? f.toObject(includeInstance, undefined) : [],
    typedMetadataMap: (f = msg.getTypedMetadataMap()) ? f.toObject(includeInstance, proto.hyperspace.MetadataValue.toObject) : []
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.UpdatePayloadRequest}
 */
proto.hyperspace.UpdatePayloadRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.UpdatePayloadRequest;
  return proto.hyperspace.UpdatePayloadRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.UpdatePayloadRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.UpdatePayloadRequest}
 */
proto.hyperspace.UpdatePayloadRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    case 3:
      var value = msg.getMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readString, null, "", "");
         });
      break;
    case 4:
      var value = msg.getTypedMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readMessage, proto.hyperspace.MetadataValue.deserializeBinaryFromReader, "", new proto.hyperspace.MetadataValue());
         });
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.UpdatePayloadRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.UpdatePayloadRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.UpdatePayloadRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.UpdatePayloadRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(3, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeString);
  }
  f = message.getTypedMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(4, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeMessage, proto.hyperspace.MetadataValue.serializeBinaryToWriter);
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.UpdatePayloadRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.UpdatePayloadRequest} returns this
 */
proto.hyperspace.UpdatePayloadRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint32 id = 2;
 * @return {number}
 */
proto.hyperspace.UpdatePayloadRequest.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.UpdatePayloadRequest} returns this
 */
proto.hyperspace.UpdatePayloadRequest.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * map<string, string> metadata = 3;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,string>}
 */
proto.hyperspace.UpdatePayloadRequest.prototype.getMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,string>} */ (
      jspb.Message.getMapField(this, 3, opt_noLazyCreate,
      null));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.UpdatePayloadRequest} returns this
 */
proto.hyperspace.UpdatePayloadRequest.prototype.clearMetadataMap = function() {
  this.getMetadataMap().clear();
  return this;};


/**
 * map<string, MetadataValue> typed_metadata = 4;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,!proto.hyperspace.MetadataValue>}
 */
proto.hyperspace.UpdatePayloadRequest.prototype.getTypedMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,!proto.hyperspace.MetadataValue>} */ (
      jspb.Message.getMapField(this, 4, opt_noLazyCreate,
      proto.hyperspace.MetadataValue));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.UpdatePayloadRequest} returns this
 */
proto.hyperspace.UpdatePayloadRequest.prototype.clearTypedMetadataMap = function() {
  this.getTypedMetadataMap().clear();
  return this;};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.ScrollRequest.repeatedFields_ = [4];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.ScrollRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.ScrollRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.ScrollRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ScrollRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    limit: jspb.Message.getFieldWithDefault(msg, 2, 0),
    offset: jspb.Message.getFieldWithDefault(msg, 3, 0),
    filtersList: jspb.Message.toObjectList(msg.getFiltersList(),
    proto.hyperspace.Filter.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.ScrollRequest}
 */
proto.hyperspace.ScrollRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.ScrollRequest;
  return proto.hyperspace.ScrollRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.ScrollRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.ScrollRequest}
 */
proto.hyperspace.ScrollRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setLimit(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setOffset(value);
      break;
    case 4:
      var value = new proto.hyperspace.Filter;
      reader.readMessage(value,proto.hyperspace.Filter.deserializeBinaryFromReader);
      msg.addFilters(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.ScrollRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.ScrollRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.ScrollRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ScrollRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getLimit();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getOffset();
  if (f !== 0) {
    writer.writeUint32(
      3,
      f
    );
  }
  f = message.getFiltersList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      4,
      f,
      proto.hyperspace.Filter.serializeBinaryToWriter
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.ScrollRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ScrollRequest} returns this
 */
proto.hyperspace.ScrollRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint32 limit = 2;
 * @return {number}
 */
proto.hyperspace.ScrollRequest.prototype.getLimit = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.ScrollRequest} returns this
 */
proto.hyperspace.ScrollRequest.prototype.setLimit = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional uint32 offset = 3;
 * @return {number}
 */
proto.hyperspace.ScrollRequest.prototype.getOffset = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.ScrollRequest} returns this
 */
proto.hyperspace.ScrollRequest.prototype.setOffset = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};


/**
 * repeated Filter filters = 4;
 * @return {!Array<!proto.hyperspace.Filter>}
 */
proto.hyperspace.ScrollRequest.prototype.getFiltersList = function() {
  return /** @type{!Array<!proto.hyperspace.Filter>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.Filter, 4));
};


/**
 * @param {!Array<!proto.hyperspace.Filter>} value
 * @return {!proto.hyperspace.ScrollRequest} returns this
*/
proto.hyperspace.ScrollRequest.prototype.setFiltersList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 4, value);
};


/**
 * @param {!proto.hyperspace.Filter=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.Filter}
 */
proto.hyperspace.ScrollRequest.prototype.addFilters = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 4, opt_value, proto.hyperspace.Filter, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.ScrollRequest} returns this
 */
proto.hyperspace.ScrollRequest.prototype.clearFiltersList = function() {
  return this.setFiltersList([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.ScrollResponse.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.ScrollResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.ScrollResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.ScrollResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ScrollResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    pointsList: jspb.Message.toObjectList(msg.getPointsList(),
    proto.hyperspace.VectorData.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.ScrollResponse}
 */
proto.hyperspace.ScrollResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.ScrollResponse;
  return proto.hyperspace.ScrollResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.ScrollResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.ScrollResponse}
 */
proto.hyperspace.ScrollResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.VectorData;
      reader.readMessage(value,proto.hyperspace.VectorData.deserializeBinaryFromReader);
      msg.addPoints(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.ScrollResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.ScrollResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.ScrollResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ScrollResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getPointsList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      1,
      f,
      proto.hyperspace.VectorData.serializeBinaryToWriter
    );
  }
};


/**
 * repeated VectorData points = 1;
 * @return {!Array<!proto.hyperspace.VectorData>}
 */
proto.hyperspace.ScrollResponse.prototype.getPointsList = function() {
  return /** @type{!Array<!proto.hyperspace.VectorData>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.VectorData, 1));
};


/**
 * @param {!Array<!proto.hyperspace.VectorData>} value
 * @return {!proto.hyperspace.ScrollResponse} returns this
*/
proto.hyperspace.ScrollResponse.prototype.setPointsList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 1, value);
};


/**
 * @param {!proto.hyperspace.VectorData=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.VectorData}
 */
proto.hyperspace.ScrollResponse.prototype.addPoints = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 1, opt_value, proto.hyperspace.VectorData, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.ScrollResponse} returns this
 */
proto.hyperspace.ScrollResponse.prototype.clearPointsList = function() {
  return this.setPointsList([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.CountRequest.repeatedFields_ = [2];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.CountRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.CountRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.CountRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CountRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    filtersList: jspb.Message.toObjectList(msg.getFiltersList(),
    proto.hyperspace.Filter.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.CountRequest}
 */
proto.hyperspace.CountRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.CountRequest;
  return proto.hyperspace.CountRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.CountRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.CountRequest}
 */
proto.hyperspace.CountRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = new proto.hyperspace.Filter;
      reader.readMessage(value,proto.hyperspace.Filter.deserializeBinaryFromReader);
      msg.addFilters(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.CountRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.CountRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.CountRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CountRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getFiltersList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      2,
      f,
      proto.hyperspace.Filter.serializeBinaryToWriter
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.CountRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.CountRequest} returns this
 */
proto.hyperspace.CountRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * repeated Filter filters = 2;
 * @return {!Array<!proto.hyperspace.Filter>}
 */
proto.hyperspace.CountRequest.prototype.getFiltersList = function() {
  return /** @type{!Array<!proto.hyperspace.Filter>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.Filter, 2));
};


/**
 * @param {!Array<!proto.hyperspace.Filter>} value
 * @return {!proto.hyperspace.CountRequest} returns this
*/
proto.hyperspace.CountRequest.prototype.setFiltersList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 2, value);
};


/**
 * @param {!proto.hyperspace.Filter=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.Filter}
 */
proto.hyperspace.CountRequest.prototype.addFilters = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 2, opt_value, proto.hyperspace.Filter, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.CountRequest} returns this
 */
proto.hyperspace.CountRequest.prototype.clearFiltersList = function() {
  return this.setFiltersList([]);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.CountResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.CountResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.CountResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CountResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    count: jspb.Message.getFieldWithDefault(msg, 1, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.CountResponse}
 */
proto.hyperspace.CountResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.CountResponse;
  return proto.hyperspace.CountResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.CountResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.CountResponse}
 */
proto.hyperspace.CountResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setCount(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.CountResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.CountResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.CountResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.CountResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCount();
  if (f !== 0) {
    writer.writeUint64(
      1,
      f
    );
  }
};


/**
 * optional uint64 count = 1;
 * @return {number}
 */
proto.hyperspace.CountResponse.prototype.getCount = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.CountResponse} returns this
 */
proto.hyperspace.CountResponse.prototype.setCount = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.HealthCheckResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.HealthCheckResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.HealthCheckResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.HealthCheckResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    status: jspb.Message.getFieldWithDefault(msg, 1, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.HealthCheckResponse}
 */
proto.hyperspace.HealthCheckResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.HealthCheckResponse;
  return proto.hyperspace.HealthCheckResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.HealthCheckResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.HealthCheckResponse}
 */
proto.hyperspace.HealthCheckResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setStatus(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.HealthCheckResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.HealthCheckResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.HealthCheckResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.HealthCheckResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getStatus();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
};


/**
 * optional string status = 1;
 * @return {string}
 */
proto.hyperspace.HealthCheckResponse.prototype.getStatus = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.HealthCheckResponse} returns this
 */
proto.hyperspace.HealthCheckResponse.prototype.setStatus = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.SearchRequest.repeatedFields_ = [2,5,14];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.SearchRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.SearchRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.SearchRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SearchRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    vectorList: (f = jspb.Message.getRepeatedFloatingPointField(msg, 2)) == null ? undefined : f,
    topK: jspb.Message.getFieldWithDefault(msg, 3, 0),
    filterMap: (f = msg.getFilterMap()) ? f.toObject(includeInstance, undefined) : [],
    filtersList: jspb.Message.toObjectList(msg.getFiltersList(),
    proto.hyperspace.Filter.toObject, includeInstance),
    hybridQuery: jspb.Message.getFieldWithDefault(msg, 6, ""),
    hybridAlpha: jspb.Message.getFloatingPointFieldWithDefault(msg, 7, 0.0),
    useWasserstein: jspb.Message.getBooleanFieldWithDefault(msg, 8, false),
    bm25Options: (f = msg.getBm25Options()) && proto.hyperspace.Bm25Options.toObject(includeInstance, f),
    mrlDimension: jspb.Message.getFieldWithDefault(msg, 10, 0),
    includePayload: jspb.Message.getBooleanFieldWithDefault(msg, 11, false),
    componentWeightsMap: (f = msg.getComponentWeightsMap()) ? f.toObject(includeInstance, undefined) : [],
    useWave: jspb.Message.getBooleanFieldWithDefault(msg, 13, false),
    vectorF32List: (f = jspb.Message.getRepeatedFloatingPointField(msg, 14)) == null ? undefined : f,
    efSearch: jspb.Message.getFieldWithDefault(msg, 15, 0),
    graphDepth: jspb.Message.getFieldWithDefault(msg, 16, 0),
    graphLimit: jspb.Message.getFieldWithDefault(msg, 17, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.SearchRequest}
 */
proto.hyperspace.SearchRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.SearchRequest;
  return proto.hyperspace.SearchRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.SearchRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.SearchRequest}
 */
proto.hyperspace.SearchRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedDouble() : [reader.readDouble()]);
      for (var i = 0; i < values.length; i++) {
        msg.addVector(values[i]);
      }
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setTopK(value);
      break;
    case 4:
      var value = msg.getFilterMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readString, null, "", "");
         });
      break;
    case 5:
      var value = new proto.hyperspace.Filter;
      reader.readMessage(value,proto.hyperspace.Filter.deserializeBinaryFromReader);
      msg.addFilters(value);
      break;
    case 6:
      var value = /** @type {string} */ (reader.readString());
      msg.setHybridQuery(value);
      break;
    case 7:
      var value = /** @type {number} */ (reader.readFloat());
      msg.setHybridAlpha(value);
      break;
    case 8:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setUseWasserstein(value);
      break;
    case 9:
      var value = new proto.hyperspace.Bm25Options;
      reader.readMessage(value,proto.hyperspace.Bm25Options.deserializeBinaryFromReader);
      msg.setBm25Options(value);
      break;
    case 10:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setMrlDimension(value);
      break;
    case 11:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setIncludePayload(value);
      break;
    case 12:
      var value = msg.getComponentWeightsMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readFloat, null, "", 0.0);
         });
      break;
    case 13:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setUseWave(value);
      break;
    case 14:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedFloat() : [reader.readFloat()]);
      for (var i = 0; i < values.length; i++) {
        msg.addVectorF32(values[i]);
      }
      break;
    case 15:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setEfSearch(value);
      break;
    case 16:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setGraphDepth(value);
      break;
    case 17:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setGraphLimit(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.SearchRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.SearchRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.SearchRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SearchRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getVectorList();
  if (f.length > 0) {
    writer.writePackedDouble(
      2,
      f
    );
  }
  f = message.getTopK();
  if (f !== 0) {
    writer.writeUint32(
      3,
      f
    );
  }
  f = message.getFilterMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(4, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeString);
  }
  f = message.getFiltersList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      5,
      f,
      proto.hyperspace.Filter.serializeBinaryToWriter
    );
  }
  f = /** @type {string} */ (jspb.Message.getField(message, 6));
  if (f != null) {
    writer.writeString(
      6,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 7));
  if (f != null) {
    writer.writeFloat(
      7,
      f
    );
  }
  f = message.getUseWasserstein();
  if (f) {
    writer.writeBool(
      8,
      f
    );
  }
  f = message.getBm25Options();
  if (f != null) {
    writer.writeMessage(
      9,
      f,
      proto.hyperspace.Bm25Options.serializeBinaryToWriter
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 10));
  if (f != null) {
    writer.writeUint32(
      10,
      f
    );
  }
  f = message.getIncludePayload();
  if (f) {
    writer.writeBool(
      11,
      f
    );
  }
  f = message.getComponentWeightsMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(12, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeFloat);
  }
  f = message.getUseWave();
  if (f) {
    writer.writeBool(
      13,
      f
    );
  }
  f = message.getVectorF32List();
  if (f.length > 0) {
    writer.writePackedFloat(
      14,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 15));
  if (f != null) {
    writer.writeUint32(
      15,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 16));
  if (f != null) {
    writer.writeUint32(
      16,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 17));
  if (f != null) {
    writer.writeUint32(
      17,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.SearchRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * repeated double vector = 2;
 * @return {!Array<number>}
 */
proto.hyperspace.SearchRequest.prototype.getVectorList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 2));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.setVectorList = function(value) {
  return jspb.Message.setField(this, 2, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.addVector = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 2, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.clearVectorList = function() {
  return this.setVectorList([]);
};


/**
 * optional uint32 top_k = 3;
 * @return {number}
 */
proto.hyperspace.SearchRequest.prototype.getTopK = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.setTopK = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};


/**
 * map<string, string> filter = 4;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,string>}
 */
proto.hyperspace.SearchRequest.prototype.getFilterMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,string>} */ (
      jspb.Message.getMapField(this, 4, opt_noLazyCreate,
      null));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.clearFilterMap = function() {
  this.getFilterMap().clear();
  return this;};


/**
 * repeated Filter filters = 5;
 * @return {!Array<!proto.hyperspace.Filter>}
 */
proto.hyperspace.SearchRequest.prototype.getFiltersList = function() {
  return /** @type{!Array<!proto.hyperspace.Filter>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.Filter, 5));
};


/**
 * @param {!Array<!proto.hyperspace.Filter>} value
 * @return {!proto.hyperspace.SearchRequest} returns this
*/
proto.hyperspace.SearchRequest.prototype.setFiltersList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 5, value);
};


/**
 * @param {!proto.hyperspace.Filter=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.Filter}
 */
proto.hyperspace.SearchRequest.prototype.addFilters = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 5, opt_value, proto.hyperspace.Filter, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.clearFiltersList = function() {
  return this.setFiltersList([]);
};


/**
 * optional string hybrid_query = 6;
 * @return {string}
 */
proto.hyperspace.SearchRequest.prototype.getHybridQuery = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 6, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.setHybridQuery = function(value) {
  return jspb.Message.setField(this, 6, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.clearHybridQuery = function() {
  return jspb.Message.setField(this, 6, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.SearchRequest.prototype.hasHybridQuery = function() {
  return jspb.Message.getField(this, 6) != null;
};


/**
 * optional float hybrid_alpha = 7;
 * @return {number}
 */
proto.hyperspace.SearchRequest.prototype.getHybridAlpha = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 7, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.setHybridAlpha = function(value) {
  return jspb.Message.setField(this, 7, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.clearHybridAlpha = function() {
  return jspb.Message.setField(this, 7, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.SearchRequest.prototype.hasHybridAlpha = function() {
  return jspb.Message.getField(this, 7) != null;
};


/**
 * optional bool use_wasserstein = 8;
 * @return {boolean}
 */
proto.hyperspace.SearchRequest.prototype.getUseWasserstein = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 8, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.setUseWasserstein = function(value) {
  return jspb.Message.setProto3BooleanField(this, 8, value);
};


/**
 * optional Bm25Options bm25_options = 9;
 * @return {?proto.hyperspace.Bm25Options}
 */
proto.hyperspace.SearchRequest.prototype.getBm25Options = function() {
  return /** @type{?proto.hyperspace.Bm25Options} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.Bm25Options, 9));
};


/**
 * @param {?proto.hyperspace.Bm25Options|undefined} value
 * @return {!proto.hyperspace.SearchRequest} returns this
*/
proto.hyperspace.SearchRequest.prototype.setBm25Options = function(value) {
  return jspb.Message.setWrapperField(this, 9, value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.clearBm25Options = function() {
  return this.setBm25Options(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.SearchRequest.prototype.hasBm25Options = function() {
  return jspb.Message.getField(this, 9) != null;
};


/**
 * optional uint32 mrl_dimension = 10;
 * @return {number}
 */
proto.hyperspace.SearchRequest.prototype.getMrlDimension = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 10, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.setMrlDimension = function(value) {
  return jspb.Message.setField(this, 10, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.clearMrlDimension = function() {
  return jspb.Message.setField(this, 10, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.SearchRequest.prototype.hasMrlDimension = function() {
  return jspb.Message.getField(this, 10) != null;
};


/**
 * optional bool include_payload = 11;
 * @return {boolean}
 */
proto.hyperspace.SearchRequest.prototype.getIncludePayload = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 11, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.setIncludePayload = function(value) {
  return jspb.Message.setProto3BooleanField(this, 11, value);
};


/**
 * map<string, float> component_weights = 12;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,number>}
 */
proto.hyperspace.SearchRequest.prototype.getComponentWeightsMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,number>} */ (
      jspb.Message.getMapField(this, 12, opt_noLazyCreate,
      null));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.clearComponentWeightsMap = function() {
  this.getComponentWeightsMap().clear();
  return this;};


/**
 * optional bool use_wave = 13;
 * @return {boolean}
 */
proto.hyperspace.SearchRequest.prototype.getUseWave = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 13, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.setUseWave = function(value) {
  return jspb.Message.setProto3BooleanField(this, 13, value);
};


/**
 * repeated float vector_f32 = 14;
 * @return {!Array<number>}
 */
proto.hyperspace.SearchRequest.prototype.getVectorF32List = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 14));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.setVectorF32List = function(value) {
  return jspb.Message.setField(this, 14, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.addVectorF32 = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 14, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.clearVectorF32List = function() {
  return this.setVectorF32List([]);
};


/**
 * optional uint32 ef_search = 15;
 * @return {number}
 */
proto.hyperspace.SearchRequest.prototype.getEfSearch = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 15, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.setEfSearch = function(value) {
  return jspb.Message.setField(this, 15, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.clearEfSearch = function() {
  return jspb.Message.setField(this, 15, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.SearchRequest.prototype.hasEfSearch = function() {
  return jspb.Message.getField(this, 15) != null;
};


/**
 * optional uint32 graph_depth = 16;
 * @return {number}
 */
proto.hyperspace.SearchRequest.prototype.getGraphDepth = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 16, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.setGraphDepth = function(value) {
  return jspb.Message.setField(this, 16, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.clearGraphDepth = function() {
  return jspb.Message.setField(this, 16, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.SearchRequest.prototype.hasGraphDepth = function() {
  return jspb.Message.getField(this, 16) != null;
};


/**
 * optional uint32 graph_limit = 17;
 * @return {number}
 */
proto.hyperspace.SearchRequest.prototype.getGraphLimit = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 17, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.setGraphLimit = function(value) {
  return jspb.Message.setField(this, 17, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.SearchRequest} returns this
 */
proto.hyperspace.SearchRequest.prototype.clearGraphLimit = function() {
  return jspb.Message.setField(this, 17, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.SearchRequest.prototype.hasGraphLimit = function() {
  return jspb.Message.getField(this, 17) != null;
};



/**
 * Oneof group definitions for this message. Each group defines the field
 * numbers belonging to that group. When of these fields' value is set, all
 * other fields in the group are cleared. During deserialization, if multiple
 * fields are encountered for a group, only the last value seen will be kept.
 * @private {!Array<!Array<number>>}
 * @const
 */
proto.hyperspace.Filter.oneofGroups_ = [[1,2,3,4,5,6,7,8,9]];

/**
 * @enum {number}
 */
proto.hyperspace.Filter.ConditionCase = {
  CONDITION_NOT_SET: 0,
  MATCH: 1,
  RANGE: 2,
  IN_CONE: 3,
  IN_BOX: 4,
  IN_BALL: 5,
  AND_OP: 6,
  OR_OP: 7,
  NOT_OP: 8,
  PREFIX: 9
};

/**
 * @return {proto.hyperspace.Filter.ConditionCase}
 */
proto.hyperspace.Filter.prototype.getConditionCase = function() {
  return /** @type {proto.hyperspace.Filter.ConditionCase} */(jspb.Message.computeOneofCase(this, proto.hyperspace.Filter.oneofGroups_[0]));
};



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.Filter.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.Filter.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.Filter} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.Filter.toObject = function(includeInstance, msg) {
  var f, obj = {
    match: (f = msg.getMatch()) && proto.hyperspace.Match.toObject(includeInstance, f),
    range: (f = msg.getRange()) && proto.hyperspace.Range.toObject(includeInstance, f),
    inCone: (f = msg.getInCone()) && proto.hyperspace.InCone.toObject(includeInstance, f),
    inBox: (f = msg.getInBox()) && proto.hyperspace.InBox.toObject(includeInstance, f),
    inBall: (f = msg.getInBall()) && proto.hyperspace.InBall.toObject(includeInstance, f),
    andOp: (f = msg.getAndOp()) && proto.hyperspace.FilterAnd.toObject(includeInstance, f),
    orOp: (f = msg.getOrOp()) && proto.hyperspace.FilterOr.toObject(includeInstance, f),
    notOp: (f = msg.getNotOp()) && proto.hyperspace.FilterNot.toObject(includeInstance, f),
    prefix: (f = msg.getPrefix()) && proto.hyperspace.Prefix.toObject(includeInstance, f)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.Filter}
 */
proto.hyperspace.Filter.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.Filter;
  return proto.hyperspace.Filter.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.Filter} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.Filter}
 */
proto.hyperspace.Filter.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.Match;
      reader.readMessage(value,proto.hyperspace.Match.deserializeBinaryFromReader);
      msg.setMatch(value);
      break;
    case 2:
      var value = new proto.hyperspace.Range;
      reader.readMessage(value,proto.hyperspace.Range.deserializeBinaryFromReader);
      msg.setRange(value);
      break;
    case 3:
      var value = new proto.hyperspace.InCone;
      reader.readMessage(value,proto.hyperspace.InCone.deserializeBinaryFromReader);
      msg.setInCone(value);
      break;
    case 4:
      var value = new proto.hyperspace.InBox;
      reader.readMessage(value,proto.hyperspace.InBox.deserializeBinaryFromReader);
      msg.setInBox(value);
      break;
    case 5:
      var value = new proto.hyperspace.InBall;
      reader.readMessage(value,proto.hyperspace.InBall.deserializeBinaryFromReader);
      msg.setInBall(value);
      break;
    case 6:
      var value = new proto.hyperspace.FilterAnd;
      reader.readMessage(value,proto.hyperspace.FilterAnd.deserializeBinaryFromReader);
      msg.setAndOp(value);
      break;
    case 7:
      var value = new proto.hyperspace.FilterOr;
      reader.readMessage(value,proto.hyperspace.FilterOr.deserializeBinaryFromReader);
      msg.setOrOp(value);
      break;
    case 8:
      var value = new proto.hyperspace.FilterNot;
      reader.readMessage(value,proto.hyperspace.FilterNot.deserializeBinaryFromReader);
      msg.setNotOp(value);
      break;
    case 9:
      var value = new proto.hyperspace.Prefix;
      reader.readMessage(value,proto.hyperspace.Prefix.deserializeBinaryFromReader);
      msg.setPrefix(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.Filter.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.Filter.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.Filter} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.Filter.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getMatch();
  if (f != null) {
    writer.writeMessage(
      1,
      f,
      proto.hyperspace.Match.serializeBinaryToWriter
    );
  }
  f = message.getRange();
  if (f != null) {
    writer.writeMessage(
      2,
      f,
      proto.hyperspace.Range.serializeBinaryToWriter
    );
  }
  f = message.getInCone();
  if (f != null) {
    writer.writeMessage(
      3,
      f,
      proto.hyperspace.InCone.serializeBinaryToWriter
    );
  }
  f = message.getInBox();
  if (f != null) {
    writer.writeMessage(
      4,
      f,
      proto.hyperspace.InBox.serializeBinaryToWriter
    );
  }
  f = message.getInBall();
  if (f != null) {
    writer.writeMessage(
      5,
      f,
      proto.hyperspace.InBall.serializeBinaryToWriter
    );
  }
  f = message.getAndOp();
  if (f != null) {
    writer.writeMessage(
      6,
      f,
      proto.hyperspace.FilterAnd.serializeBinaryToWriter
    );
  }
  f = message.getOrOp();
  if (f != null) {
    writer.writeMessage(
      7,
      f,
      proto.hyperspace.FilterOr.serializeBinaryToWriter
    );
  }
  f = message.getNotOp();
  if (f != null) {
    writer.writeMessage(
      8,
      f,
      proto.hyperspace.FilterNot.serializeBinaryToWriter
    );
  }
  f = message.getPrefix();
  if (f != null) {
    writer.writeMessage(
      9,
      f,
      proto.hyperspace.Prefix.serializeBinaryToWriter
    );
  }
};


/**
 * optional Match match = 1;
 * @return {?proto.hyperspace.Match}
 */
proto.hyperspace.Filter.prototype.getMatch = function() {
  return /** @type{?proto.hyperspace.Match} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.Match, 1));
};


/**
 * @param {?proto.hyperspace.Match|undefined} value
 * @return {!proto.hyperspace.Filter} returns this
*/
proto.hyperspace.Filter.prototype.setMatch = function(value) {
  return jspb.Message.setOneofWrapperField(this, 1, proto.hyperspace.Filter.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.Filter} returns this
 */
proto.hyperspace.Filter.prototype.clearMatch = function() {
  return this.setMatch(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Filter.prototype.hasMatch = function() {
  return jspb.Message.getField(this, 1) != null;
};


/**
 * optional Range range = 2;
 * @return {?proto.hyperspace.Range}
 */
proto.hyperspace.Filter.prototype.getRange = function() {
  return /** @type{?proto.hyperspace.Range} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.Range, 2));
};


/**
 * @param {?proto.hyperspace.Range|undefined} value
 * @return {!proto.hyperspace.Filter} returns this
*/
proto.hyperspace.Filter.prototype.setRange = function(value) {
  return jspb.Message.setOneofWrapperField(this, 2, proto.hyperspace.Filter.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.Filter} returns this
 */
proto.hyperspace.Filter.prototype.clearRange = function() {
  return this.setRange(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Filter.prototype.hasRange = function() {
  return jspb.Message.getField(this, 2) != null;
};


/**
 * optional InCone in_cone = 3;
 * @return {?proto.hyperspace.InCone}
 */
proto.hyperspace.Filter.prototype.getInCone = function() {
  return /** @type{?proto.hyperspace.InCone} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.InCone, 3));
};


/**
 * @param {?proto.hyperspace.InCone|undefined} value
 * @return {!proto.hyperspace.Filter} returns this
*/
proto.hyperspace.Filter.prototype.setInCone = function(value) {
  return jspb.Message.setOneofWrapperField(this, 3, proto.hyperspace.Filter.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.Filter} returns this
 */
proto.hyperspace.Filter.prototype.clearInCone = function() {
  return this.setInCone(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Filter.prototype.hasInCone = function() {
  return jspb.Message.getField(this, 3) != null;
};


/**
 * optional InBox in_box = 4;
 * @return {?proto.hyperspace.InBox}
 */
proto.hyperspace.Filter.prototype.getInBox = function() {
  return /** @type{?proto.hyperspace.InBox} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.InBox, 4));
};


/**
 * @param {?proto.hyperspace.InBox|undefined} value
 * @return {!proto.hyperspace.Filter} returns this
*/
proto.hyperspace.Filter.prototype.setInBox = function(value) {
  return jspb.Message.setOneofWrapperField(this, 4, proto.hyperspace.Filter.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.Filter} returns this
 */
proto.hyperspace.Filter.prototype.clearInBox = function() {
  return this.setInBox(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Filter.prototype.hasInBox = function() {
  return jspb.Message.getField(this, 4) != null;
};


/**
 * optional InBall in_ball = 5;
 * @return {?proto.hyperspace.InBall}
 */
proto.hyperspace.Filter.prototype.getInBall = function() {
  return /** @type{?proto.hyperspace.InBall} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.InBall, 5));
};


/**
 * @param {?proto.hyperspace.InBall|undefined} value
 * @return {!proto.hyperspace.Filter} returns this
*/
proto.hyperspace.Filter.prototype.setInBall = function(value) {
  return jspb.Message.setOneofWrapperField(this, 5, proto.hyperspace.Filter.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.Filter} returns this
 */
proto.hyperspace.Filter.prototype.clearInBall = function() {
  return this.setInBall(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Filter.prototype.hasInBall = function() {
  return jspb.Message.getField(this, 5) != null;
};


/**
 * optional FilterAnd and_op = 6;
 * @return {?proto.hyperspace.FilterAnd}
 */
proto.hyperspace.Filter.prototype.getAndOp = function() {
  return /** @type{?proto.hyperspace.FilterAnd} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.FilterAnd, 6));
};


/**
 * @param {?proto.hyperspace.FilterAnd|undefined} value
 * @return {!proto.hyperspace.Filter} returns this
*/
proto.hyperspace.Filter.prototype.setAndOp = function(value) {
  return jspb.Message.setOneofWrapperField(this, 6, proto.hyperspace.Filter.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.Filter} returns this
 */
proto.hyperspace.Filter.prototype.clearAndOp = function() {
  return this.setAndOp(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Filter.prototype.hasAndOp = function() {
  return jspb.Message.getField(this, 6) != null;
};


/**
 * optional FilterOr or_op = 7;
 * @return {?proto.hyperspace.FilterOr}
 */
proto.hyperspace.Filter.prototype.getOrOp = function() {
  return /** @type{?proto.hyperspace.FilterOr} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.FilterOr, 7));
};


/**
 * @param {?proto.hyperspace.FilterOr|undefined} value
 * @return {!proto.hyperspace.Filter} returns this
*/
proto.hyperspace.Filter.prototype.setOrOp = function(value) {
  return jspb.Message.setOneofWrapperField(this, 7, proto.hyperspace.Filter.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.Filter} returns this
 */
proto.hyperspace.Filter.prototype.clearOrOp = function() {
  return this.setOrOp(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Filter.prototype.hasOrOp = function() {
  return jspb.Message.getField(this, 7) != null;
};


/**
 * optional FilterNot not_op = 8;
 * @return {?proto.hyperspace.FilterNot}
 */
proto.hyperspace.Filter.prototype.getNotOp = function() {
  return /** @type{?proto.hyperspace.FilterNot} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.FilterNot, 8));
};


/**
 * @param {?proto.hyperspace.FilterNot|undefined} value
 * @return {!proto.hyperspace.Filter} returns this
*/
proto.hyperspace.Filter.prototype.setNotOp = function(value) {
  return jspb.Message.setOneofWrapperField(this, 8, proto.hyperspace.Filter.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.Filter} returns this
 */
proto.hyperspace.Filter.prototype.clearNotOp = function() {
  return this.setNotOp(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Filter.prototype.hasNotOp = function() {
  return jspb.Message.getField(this, 8) != null;
};


/**
 * optional Prefix prefix = 9;
 * @return {?proto.hyperspace.Prefix}
 */
proto.hyperspace.Filter.prototype.getPrefix = function() {
  return /** @type{?proto.hyperspace.Prefix} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.Prefix, 9));
};


/**
 * @param {?proto.hyperspace.Prefix|undefined} value
 * @return {!proto.hyperspace.Filter} returns this
*/
proto.hyperspace.Filter.prototype.setPrefix = function(value) {
  return jspb.Message.setOneofWrapperField(this, 9, proto.hyperspace.Filter.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.Filter} returns this
 */
proto.hyperspace.Filter.prototype.clearPrefix = function() {
  return this.setPrefix(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Filter.prototype.hasPrefix = function() {
  return jspb.Message.getField(this, 9) != null;
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.FilterAnd.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.FilterAnd.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.FilterAnd.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.FilterAnd} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.FilterAnd.toObject = function(includeInstance, msg) {
  var f, obj = {
    conditionsList: jspb.Message.toObjectList(msg.getConditionsList(),
    proto.hyperspace.Filter.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.FilterAnd}
 */
proto.hyperspace.FilterAnd.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.FilterAnd;
  return proto.hyperspace.FilterAnd.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.FilterAnd} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.FilterAnd}
 */
proto.hyperspace.FilterAnd.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.Filter;
      reader.readMessage(value,proto.hyperspace.Filter.deserializeBinaryFromReader);
      msg.addConditions(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.FilterAnd.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.FilterAnd.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.FilterAnd} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.FilterAnd.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getConditionsList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      1,
      f,
      proto.hyperspace.Filter.serializeBinaryToWriter
    );
  }
};


/**
 * repeated Filter conditions = 1;
 * @return {!Array<!proto.hyperspace.Filter>}
 */
proto.hyperspace.FilterAnd.prototype.getConditionsList = function() {
  return /** @type{!Array<!proto.hyperspace.Filter>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.Filter, 1));
};


/**
 * @param {!Array<!proto.hyperspace.Filter>} value
 * @return {!proto.hyperspace.FilterAnd} returns this
*/
proto.hyperspace.FilterAnd.prototype.setConditionsList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 1, value);
};


/**
 * @param {!proto.hyperspace.Filter=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.Filter}
 */
proto.hyperspace.FilterAnd.prototype.addConditions = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 1, opt_value, proto.hyperspace.Filter, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.FilterAnd} returns this
 */
proto.hyperspace.FilterAnd.prototype.clearConditionsList = function() {
  return this.setConditionsList([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.FilterOr.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.FilterOr.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.FilterOr.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.FilterOr} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.FilterOr.toObject = function(includeInstance, msg) {
  var f, obj = {
    conditionsList: jspb.Message.toObjectList(msg.getConditionsList(),
    proto.hyperspace.Filter.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.FilterOr}
 */
proto.hyperspace.FilterOr.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.FilterOr;
  return proto.hyperspace.FilterOr.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.FilterOr} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.FilterOr}
 */
proto.hyperspace.FilterOr.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.Filter;
      reader.readMessage(value,proto.hyperspace.Filter.deserializeBinaryFromReader);
      msg.addConditions(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.FilterOr.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.FilterOr.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.FilterOr} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.FilterOr.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getConditionsList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      1,
      f,
      proto.hyperspace.Filter.serializeBinaryToWriter
    );
  }
};


/**
 * repeated Filter conditions = 1;
 * @return {!Array<!proto.hyperspace.Filter>}
 */
proto.hyperspace.FilterOr.prototype.getConditionsList = function() {
  return /** @type{!Array<!proto.hyperspace.Filter>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.Filter, 1));
};


/**
 * @param {!Array<!proto.hyperspace.Filter>} value
 * @return {!proto.hyperspace.FilterOr} returns this
*/
proto.hyperspace.FilterOr.prototype.setConditionsList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 1, value);
};


/**
 * @param {!proto.hyperspace.Filter=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.Filter}
 */
proto.hyperspace.FilterOr.prototype.addConditions = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 1, opt_value, proto.hyperspace.Filter, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.FilterOr} returns this
 */
proto.hyperspace.FilterOr.prototype.clearConditionsList = function() {
  return this.setConditionsList([]);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.FilterNot.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.FilterNot.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.FilterNot} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.FilterNot.toObject = function(includeInstance, msg) {
  var f, obj = {
    condition: (f = msg.getCondition()) && proto.hyperspace.Filter.toObject(includeInstance, f)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.FilterNot}
 */
proto.hyperspace.FilterNot.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.FilterNot;
  return proto.hyperspace.FilterNot.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.FilterNot} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.FilterNot}
 */
proto.hyperspace.FilterNot.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.Filter;
      reader.readMessage(value,proto.hyperspace.Filter.deserializeBinaryFromReader);
      msg.setCondition(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.FilterNot.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.FilterNot.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.FilterNot} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.FilterNot.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCondition();
  if (f != null) {
    writer.writeMessage(
      1,
      f,
      proto.hyperspace.Filter.serializeBinaryToWriter
    );
  }
};


/**
 * optional Filter condition = 1;
 * @return {?proto.hyperspace.Filter}
 */
proto.hyperspace.FilterNot.prototype.getCondition = function() {
  return /** @type{?proto.hyperspace.Filter} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.Filter, 1));
};


/**
 * @param {?proto.hyperspace.Filter|undefined} value
 * @return {!proto.hyperspace.FilterNot} returns this
*/
proto.hyperspace.FilterNot.prototype.setCondition = function(value) {
  return jspb.Message.setWrapperField(this, 1, value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.FilterNot} returns this
 */
proto.hyperspace.FilterNot.prototype.clearCondition = function() {
  return this.setCondition(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.FilterNot.prototype.hasCondition = function() {
  return jspb.Message.getField(this, 1) != null;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.Match.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.Match.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.Match} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.Match.toObject = function(includeInstance, msg) {
  var f, obj = {
    key: jspb.Message.getFieldWithDefault(msg, 1, ""),
    value: jspb.Message.getFieldWithDefault(msg, 2, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.Match}
 */
proto.hyperspace.Match.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.Match;
  return proto.hyperspace.Match.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.Match} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.Match}
 */
proto.hyperspace.Match.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setKey(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setValue(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.Match.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.Match.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.Match} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.Match.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getKey();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getValue();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
};


/**
 * optional string key = 1;
 * @return {string}
 */
proto.hyperspace.Match.prototype.getKey = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.Match} returns this
 */
proto.hyperspace.Match.prototype.setKey = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional string value = 2;
 * @return {string}
 */
proto.hyperspace.Match.prototype.getValue = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.Match} returns this
 */
proto.hyperspace.Match.prototype.setValue = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.Prefix.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.Prefix.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.Prefix} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.Prefix.toObject = function(includeInstance, msg) {
  var f, obj = {
    key: jspb.Message.getFieldWithDefault(msg, 1, ""),
    prefix: jspb.Message.getFieldWithDefault(msg, 2, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.Prefix}
 */
proto.hyperspace.Prefix.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.Prefix;
  return proto.hyperspace.Prefix.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.Prefix} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.Prefix}
 */
proto.hyperspace.Prefix.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setKey(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setPrefix(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.Prefix.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.Prefix.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.Prefix} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.Prefix.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getKey();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getPrefix();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
};


/**
 * optional string key = 1;
 * @return {string}
 */
proto.hyperspace.Prefix.prototype.getKey = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.Prefix} returns this
 */
proto.hyperspace.Prefix.prototype.setKey = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional string prefix = 2;
 * @return {string}
 */
proto.hyperspace.Prefix.prototype.getPrefix = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.Prefix} returns this
 */
proto.hyperspace.Prefix.prototype.setPrefix = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.Range.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.Range.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.Range} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.Range.toObject = function(includeInstance, msg) {
  var f, obj = {
    key: jspb.Message.getFieldWithDefault(msg, 1, ""),
    gte: jspb.Message.getFieldWithDefault(msg, 2, 0),
    lte: jspb.Message.getFieldWithDefault(msg, 3, 0),
    gteF64: jspb.Message.getFloatingPointFieldWithDefault(msg, 4, 0.0),
    lteF64: jspb.Message.getFloatingPointFieldWithDefault(msg, 5, 0.0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.Range}
 */
proto.hyperspace.Range.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.Range;
  return proto.hyperspace.Range.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.Range} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.Range}
 */
proto.hyperspace.Range.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setKey(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readInt64());
      msg.setGte(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readInt64());
      msg.setLte(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readDouble());
      msg.setGteF64(value);
      break;
    case 5:
      var value = /** @type {number} */ (reader.readDouble());
      msg.setLteF64(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.Range.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.Range.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.Range} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.Range.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getKey();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 2));
  if (f != null) {
    writer.writeInt64(
      2,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 3));
  if (f != null) {
    writer.writeInt64(
      3,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 4));
  if (f != null) {
    writer.writeDouble(
      4,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 5));
  if (f != null) {
    writer.writeDouble(
      5,
      f
    );
  }
};


/**
 * optional string key = 1;
 * @return {string}
 */
proto.hyperspace.Range.prototype.getKey = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.Range} returns this
 */
proto.hyperspace.Range.prototype.setKey = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional int64 gte = 2;
 * @return {number}
 */
proto.hyperspace.Range.prototype.getGte = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.Range} returns this
 */
proto.hyperspace.Range.prototype.setGte = function(value) {
  return jspb.Message.setField(this, 2, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.Range} returns this
 */
proto.hyperspace.Range.prototype.clearGte = function() {
  return jspb.Message.setField(this, 2, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Range.prototype.hasGte = function() {
  return jspb.Message.getField(this, 2) != null;
};


/**
 * optional int64 lte = 3;
 * @return {number}
 */
proto.hyperspace.Range.prototype.getLte = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.Range} returns this
 */
proto.hyperspace.Range.prototype.setLte = function(value) {
  return jspb.Message.setField(this, 3, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.Range} returns this
 */
proto.hyperspace.Range.prototype.clearLte = function() {
  return jspb.Message.setField(this, 3, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Range.prototype.hasLte = function() {
  return jspb.Message.getField(this, 3) != null;
};


/**
 * optional double gte_f64 = 4;
 * @return {number}
 */
proto.hyperspace.Range.prototype.getGteF64 = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 4, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.Range} returns this
 */
proto.hyperspace.Range.prototype.setGteF64 = function(value) {
  return jspb.Message.setField(this, 4, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.Range} returns this
 */
proto.hyperspace.Range.prototype.clearGteF64 = function() {
  return jspb.Message.setField(this, 4, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Range.prototype.hasGteF64 = function() {
  return jspb.Message.getField(this, 4) != null;
};


/**
 * optional double lte_f64 = 5;
 * @return {number}
 */
proto.hyperspace.Range.prototype.getLteF64 = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 5, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.Range} returns this
 */
proto.hyperspace.Range.prototype.setLteF64 = function(value) {
  return jspb.Message.setField(this, 5, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.Range} returns this
 */
proto.hyperspace.Range.prototype.clearLteF64 = function() {
  return jspb.Message.setField(this, 5, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.Range.prototype.hasLteF64 = function() {
  return jspb.Message.getField(this, 5) != null;
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.InCone.repeatedFields_ = [1,2];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.InCone.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.InCone.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.InCone} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InCone.toObject = function(includeInstance, msg) {
  var f, obj = {
    axesList: (f = jspb.Message.getRepeatedFloatingPointField(msg, 1)) == null ? undefined : f,
    aperturesList: (f = jspb.Message.getRepeatedFloatingPointField(msg, 2)) == null ? undefined : f,
    cen: jspb.Message.getFloatingPointFieldWithDefault(msg, 3, 0.0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.InCone}
 */
proto.hyperspace.InCone.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.InCone;
  return proto.hyperspace.InCone.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.InCone} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.InCone}
 */
proto.hyperspace.InCone.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedDouble() : [reader.readDouble()]);
      for (var i = 0; i < values.length; i++) {
        msg.addAxes(values[i]);
      }
      break;
    case 2:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedDouble() : [reader.readDouble()]);
      for (var i = 0; i < values.length; i++) {
        msg.addApertures(values[i]);
      }
      break;
    case 3:
      var value = /** @type {number} */ (reader.readDouble());
      msg.setCen(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.InCone.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.InCone.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.InCone} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InCone.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getAxesList();
  if (f.length > 0) {
    writer.writePackedDouble(
      1,
      f
    );
  }
  f = message.getAperturesList();
  if (f.length > 0) {
    writer.writePackedDouble(
      2,
      f
    );
  }
  f = message.getCen();
  if (f !== 0.0) {
    writer.writeDouble(
      3,
      f
    );
  }
};


/**
 * repeated double axes = 1;
 * @return {!Array<number>}
 */
proto.hyperspace.InCone.prototype.getAxesList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 1));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.InCone} returns this
 */
proto.hyperspace.InCone.prototype.setAxesList = function(value) {
  return jspb.Message.setField(this, 1, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.InCone} returns this
 */
proto.hyperspace.InCone.prototype.addAxes = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 1, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.InCone} returns this
 */
proto.hyperspace.InCone.prototype.clearAxesList = function() {
  return this.setAxesList([]);
};


/**
 * repeated double apertures = 2;
 * @return {!Array<number>}
 */
proto.hyperspace.InCone.prototype.getAperturesList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 2));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.InCone} returns this
 */
proto.hyperspace.InCone.prototype.setAperturesList = function(value) {
  return jspb.Message.setField(this, 2, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.InCone} returns this
 */
proto.hyperspace.InCone.prototype.addApertures = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 2, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.InCone} returns this
 */
proto.hyperspace.InCone.prototype.clearAperturesList = function() {
  return this.setAperturesList([]);
};


/**
 * optional double cen = 3;
 * @return {number}
 */
proto.hyperspace.InCone.prototype.getCen = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 3, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.InCone} returns this
 */
proto.hyperspace.InCone.prototype.setCen = function(value) {
  return jspb.Message.setProto3FloatField(this, 3, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.InBox.repeatedFields_ = [1,2];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.InBox.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.InBox.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.InBox} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InBox.toObject = function(includeInstance, msg) {
  var f, obj = {
    minBoundsList: (f = jspb.Message.getRepeatedFloatingPointField(msg, 1)) == null ? undefined : f,
    maxBoundsList: (f = jspb.Message.getRepeatedFloatingPointField(msg, 2)) == null ? undefined : f
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.InBox}
 */
proto.hyperspace.InBox.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.InBox;
  return proto.hyperspace.InBox.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.InBox} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.InBox}
 */
proto.hyperspace.InBox.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedDouble() : [reader.readDouble()]);
      for (var i = 0; i < values.length; i++) {
        msg.addMinBounds(values[i]);
      }
      break;
    case 2:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedDouble() : [reader.readDouble()]);
      for (var i = 0; i < values.length; i++) {
        msg.addMaxBounds(values[i]);
      }
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.InBox.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.InBox.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.InBox} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InBox.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getMinBoundsList();
  if (f.length > 0) {
    writer.writePackedDouble(
      1,
      f
    );
  }
  f = message.getMaxBoundsList();
  if (f.length > 0) {
    writer.writePackedDouble(
      2,
      f
    );
  }
};


/**
 * repeated double min_bounds = 1;
 * @return {!Array<number>}
 */
proto.hyperspace.InBox.prototype.getMinBoundsList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 1));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.InBox} returns this
 */
proto.hyperspace.InBox.prototype.setMinBoundsList = function(value) {
  return jspb.Message.setField(this, 1, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.InBox} returns this
 */
proto.hyperspace.InBox.prototype.addMinBounds = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 1, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.InBox} returns this
 */
proto.hyperspace.InBox.prototype.clearMinBoundsList = function() {
  return this.setMinBoundsList([]);
};


/**
 * repeated double max_bounds = 2;
 * @return {!Array<number>}
 */
proto.hyperspace.InBox.prototype.getMaxBoundsList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 2));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.InBox} returns this
 */
proto.hyperspace.InBox.prototype.setMaxBoundsList = function(value) {
  return jspb.Message.setField(this, 2, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.InBox} returns this
 */
proto.hyperspace.InBox.prototype.addMaxBounds = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 2, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.InBox} returns this
 */
proto.hyperspace.InBox.prototype.clearMaxBoundsList = function() {
  return this.setMaxBoundsList([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.InBall.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.InBall.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.InBall.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.InBall} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InBall.toObject = function(includeInstance, msg) {
  var f, obj = {
    centerList: (f = jspb.Message.getRepeatedFloatingPointField(msg, 1)) == null ? undefined : f,
    radius: jspb.Message.getFloatingPointFieldWithDefault(msg, 2, 0.0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.InBall}
 */
proto.hyperspace.InBall.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.InBall;
  return proto.hyperspace.InBall.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.InBall} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.InBall}
 */
proto.hyperspace.InBall.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedDouble() : [reader.readDouble()]);
      for (var i = 0; i < values.length; i++) {
        msg.addCenter(values[i]);
      }
      break;
    case 2:
      var value = /** @type {number} */ (reader.readDouble());
      msg.setRadius(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.InBall.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.InBall.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.InBall} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InBall.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCenterList();
  if (f.length > 0) {
    writer.writePackedDouble(
      1,
      f
    );
  }
  f = message.getRadius();
  if (f !== 0.0) {
    writer.writeDouble(
      2,
      f
    );
  }
};


/**
 * repeated double center = 1;
 * @return {!Array<number>}
 */
proto.hyperspace.InBall.prototype.getCenterList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 1));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.InBall} returns this
 */
proto.hyperspace.InBall.prototype.setCenterList = function(value) {
  return jspb.Message.setField(this, 1, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.InBall} returns this
 */
proto.hyperspace.InBall.prototype.addCenter = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 1, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.InBall} returns this
 */
proto.hyperspace.InBall.prototype.clearCenterList = function() {
  return this.setCenterList([]);
};


/**
 * optional double radius = 2;
 * @return {number}
 */
proto.hyperspace.InBall.prototype.getRadius = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 2, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.InBall} returns this
 */
proto.hyperspace.InBall.prototype.setRadius = function(value) {
  return jspb.Message.setProto3FloatField(this, 2, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.SearchResponse.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.SearchResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.SearchResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.SearchResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SearchResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    resultsList: jspb.Message.toObjectList(msg.getResultsList(),
    proto.hyperspace.SearchResult.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.SearchResponse}
 */
proto.hyperspace.SearchResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.SearchResponse;
  return proto.hyperspace.SearchResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.SearchResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.SearchResponse}
 */
proto.hyperspace.SearchResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.SearchResult;
      reader.readMessage(value,proto.hyperspace.SearchResult.deserializeBinaryFromReader);
      msg.addResults(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.SearchResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.SearchResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.SearchResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SearchResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getResultsList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      1,
      f,
      proto.hyperspace.SearchResult.serializeBinaryToWriter
    );
  }
};


/**
 * repeated SearchResult results = 1;
 * @return {!Array<!proto.hyperspace.SearchResult>}
 */
proto.hyperspace.SearchResponse.prototype.getResultsList = function() {
  return /** @type{!Array<!proto.hyperspace.SearchResult>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.SearchResult, 1));
};


/**
 * @param {!Array<!proto.hyperspace.SearchResult>} value
 * @return {!proto.hyperspace.SearchResponse} returns this
*/
proto.hyperspace.SearchResponse.prototype.setResultsList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 1, value);
};


/**
 * @param {!proto.hyperspace.SearchResult=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.SearchResult}
 */
proto.hyperspace.SearchResponse.prototype.addResults = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 1, opt_value, proto.hyperspace.SearchResult, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.SearchResponse} returns this
 */
proto.hyperspace.SearchResponse.prototype.clearResultsList = function() {
  return this.setResultsList([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.BatchSearchRequest.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.BatchSearchRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.BatchSearchRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.BatchSearchRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.BatchSearchRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    searchesList: jspb.Message.toObjectList(msg.getSearchesList(),
    proto.hyperspace.SearchRequest.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.BatchSearchRequest}
 */
proto.hyperspace.BatchSearchRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.BatchSearchRequest;
  return proto.hyperspace.BatchSearchRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.BatchSearchRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.BatchSearchRequest}
 */
proto.hyperspace.BatchSearchRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.SearchRequest;
      reader.readMessage(value,proto.hyperspace.SearchRequest.deserializeBinaryFromReader);
      msg.addSearches(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.BatchSearchRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.BatchSearchRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.BatchSearchRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.BatchSearchRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getSearchesList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      1,
      f,
      proto.hyperspace.SearchRequest.serializeBinaryToWriter
    );
  }
};


/**
 * repeated SearchRequest searches = 1;
 * @return {!Array<!proto.hyperspace.SearchRequest>}
 */
proto.hyperspace.BatchSearchRequest.prototype.getSearchesList = function() {
  return /** @type{!Array<!proto.hyperspace.SearchRequest>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.SearchRequest, 1));
};


/**
 * @param {!Array<!proto.hyperspace.SearchRequest>} value
 * @return {!proto.hyperspace.BatchSearchRequest} returns this
*/
proto.hyperspace.BatchSearchRequest.prototype.setSearchesList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 1, value);
};


/**
 * @param {!proto.hyperspace.SearchRequest=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.SearchRequest}
 */
proto.hyperspace.BatchSearchRequest.prototype.addSearches = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 1, opt_value, proto.hyperspace.SearchRequest, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.BatchSearchRequest} returns this
 */
proto.hyperspace.BatchSearchRequest.prototype.clearSearchesList = function() {
  return this.setSearchesList([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.BatchSearchResponse.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.BatchSearchResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.BatchSearchResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.BatchSearchResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.BatchSearchResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    responsesList: jspb.Message.toObjectList(msg.getResponsesList(),
    proto.hyperspace.SearchResponse.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.BatchSearchResponse}
 */
proto.hyperspace.BatchSearchResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.BatchSearchResponse;
  return proto.hyperspace.BatchSearchResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.BatchSearchResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.BatchSearchResponse}
 */
proto.hyperspace.BatchSearchResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.SearchResponse;
      reader.readMessage(value,proto.hyperspace.SearchResponse.deserializeBinaryFromReader);
      msg.addResponses(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.BatchSearchResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.BatchSearchResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.BatchSearchResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.BatchSearchResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getResponsesList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      1,
      f,
      proto.hyperspace.SearchResponse.serializeBinaryToWriter
    );
  }
};


/**
 * repeated SearchResponse responses = 1;
 * @return {!Array<!proto.hyperspace.SearchResponse>}
 */
proto.hyperspace.BatchSearchResponse.prototype.getResponsesList = function() {
  return /** @type{!Array<!proto.hyperspace.SearchResponse>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.SearchResponse, 1));
};


/**
 * @param {!Array<!proto.hyperspace.SearchResponse>} value
 * @return {!proto.hyperspace.BatchSearchResponse} returns this
*/
proto.hyperspace.BatchSearchResponse.prototype.setResponsesList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 1, value);
};


/**
 * @param {!proto.hyperspace.SearchResponse=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.SearchResponse}
 */
proto.hyperspace.BatchSearchResponse.prototype.addResponses = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 1, opt_value, proto.hyperspace.SearchResponse, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.BatchSearchResponse} returns this
 */
proto.hyperspace.BatchSearchResponse.prototype.clearResponsesList = function() {
  return this.setResponsesList([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.SearchMultiCollectionRequest.repeatedFields_ = [1,2,4];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.SearchMultiCollectionRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.SearchMultiCollectionRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SearchMultiCollectionRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collectionsList: (f = jspb.Message.getRepeatedField(msg, 1)) == null ? undefined : f,
    vectorList: (f = jspb.Message.getRepeatedFloatingPointField(msg, 2)) == null ? undefined : f,
    topK: jspb.Message.getFieldWithDefault(msg, 3, 0),
    vectorF32List: (f = jspb.Message.getRepeatedFloatingPointField(msg, 4)) == null ? undefined : f,
    efSearch: jspb.Message.getFieldWithDefault(msg, 5, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.SearchMultiCollectionRequest}
 */
proto.hyperspace.SearchMultiCollectionRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.SearchMultiCollectionRequest;
  return proto.hyperspace.SearchMultiCollectionRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.SearchMultiCollectionRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.SearchMultiCollectionRequest}
 */
proto.hyperspace.SearchMultiCollectionRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.addCollections(value);
      break;
    case 2:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedDouble() : [reader.readDouble()]);
      for (var i = 0; i < values.length; i++) {
        msg.addVector(values[i]);
      }
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setTopK(value);
      break;
    case 4:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedFloat() : [reader.readFloat()]);
      for (var i = 0; i < values.length; i++) {
        msg.addVectorF32(values[i]);
      }
      break;
    case 5:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setEfSearch(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.SearchMultiCollectionRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.SearchMultiCollectionRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SearchMultiCollectionRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollectionsList();
  if (f.length > 0) {
    writer.writeRepeatedString(
      1,
      f
    );
  }
  f = message.getVectorList();
  if (f.length > 0) {
    writer.writePackedDouble(
      2,
      f
    );
  }
  f = message.getTopK();
  if (f !== 0) {
    writer.writeUint32(
      3,
      f
    );
  }
  f = message.getVectorF32List();
  if (f.length > 0) {
    writer.writePackedFloat(
      4,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 5));
  if (f != null) {
    writer.writeUint32(
      5,
      f
    );
  }
};


/**
 * repeated string collections = 1;
 * @return {!Array<string>}
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.getCollectionsList = function() {
  return /** @type {!Array<string>} */ (jspb.Message.getRepeatedField(this, 1));
};


/**
 * @param {!Array<string>} value
 * @return {!proto.hyperspace.SearchMultiCollectionRequest} returns this
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.setCollectionsList = function(value) {
  return jspb.Message.setField(this, 1, value || []);
};


/**
 * @param {string} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.SearchMultiCollectionRequest} returns this
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.addCollections = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 1, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.SearchMultiCollectionRequest} returns this
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.clearCollectionsList = function() {
  return this.setCollectionsList([]);
};


/**
 * repeated double vector = 2;
 * @return {!Array<number>}
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.getVectorList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 2));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.SearchMultiCollectionRequest} returns this
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.setVectorList = function(value) {
  return jspb.Message.setField(this, 2, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.SearchMultiCollectionRequest} returns this
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.addVector = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 2, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.SearchMultiCollectionRequest} returns this
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.clearVectorList = function() {
  return this.setVectorList([]);
};


/**
 * optional uint32 top_k = 3;
 * @return {number}
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.getTopK = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SearchMultiCollectionRequest} returns this
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.setTopK = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};


/**
 * repeated float vector_f32 = 4;
 * @return {!Array<number>}
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.getVectorF32List = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 4));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.SearchMultiCollectionRequest} returns this
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.setVectorF32List = function(value) {
  return jspb.Message.setField(this, 4, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.SearchMultiCollectionRequest} returns this
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.addVectorF32 = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 4, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.SearchMultiCollectionRequest} returns this
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.clearVectorF32List = function() {
  return this.setVectorF32List([]);
};


/**
 * optional uint32 ef_search = 5;
 * @return {number}
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.getEfSearch = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 5, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SearchMultiCollectionRequest} returns this
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.setEfSearch = function(value) {
  return jspb.Message.setField(this, 5, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.SearchMultiCollectionRequest} returns this
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.clearEfSearch = function() {
  return jspb.Message.setField(this, 5, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.SearchMultiCollectionRequest.prototype.hasEfSearch = function() {
  return jspb.Message.getField(this, 5) != null;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.SearchMultiCollectionResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.SearchMultiCollectionResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.SearchMultiCollectionResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SearchMultiCollectionResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    responsesMap: (f = msg.getResponsesMap()) ? f.toObject(includeInstance, proto.hyperspace.SearchResponse.toObject) : []
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.SearchMultiCollectionResponse}
 */
proto.hyperspace.SearchMultiCollectionResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.SearchMultiCollectionResponse;
  return proto.hyperspace.SearchMultiCollectionResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.SearchMultiCollectionResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.SearchMultiCollectionResponse}
 */
proto.hyperspace.SearchMultiCollectionResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = msg.getResponsesMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readMessage, proto.hyperspace.SearchResponse.deserializeBinaryFromReader, "", new proto.hyperspace.SearchResponse());
         });
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.SearchMultiCollectionResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.SearchMultiCollectionResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.SearchMultiCollectionResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SearchMultiCollectionResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getResponsesMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(1, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeMessage, proto.hyperspace.SearchResponse.serializeBinaryToWriter);
  }
};


/**
 * map<string, SearchResponse> responses = 1;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,!proto.hyperspace.SearchResponse>}
 */
proto.hyperspace.SearchMultiCollectionResponse.prototype.getResponsesMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,!proto.hyperspace.SearchResponse>} */ (
      jspb.Message.getMapField(this, 1, opt_noLazyCreate,
      proto.hyperspace.SearchResponse));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.SearchMultiCollectionResponse} returns this
 */
proto.hyperspace.SearchMultiCollectionResponse.prototype.clearResponsesMap = function() {
  this.getResponsesMap().clear();
  return this;};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.SearchResult.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.SearchResult.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.SearchResult} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SearchResult.toObject = function(includeInstance, msg) {
  var f, obj = {
    id: jspb.Message.getFieldWithDefault(msg, 1, 0),
    distance: jspb.Message.getFloatingPointFieldWithDefault(msg, 2, 0.0),
    metadataMap: (f = msg.getMetadataMap()) ? f.toObject(includeInstance, undefined) : [],
    typedMetadataMap: (f = msg.getTypedMetadataMap()) ? f.toObject(includeInstance, proto.hyperspace.MetadataValue.toObject) : [],
    payload: msg.getPayload_asB64()
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.SearchResult}
 */
proto.hyperspace.SearchResult.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.SearchResult;
  return proto.hyperspace.SearchResult.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.SearchResult} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.SearchResult}
 */
proto.hyperspace.SearchResult.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readDouble());
      msg.setDistance(value);
      break;
    case 3:
      var value = msg.getMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readString, null, "", "");
         });
      break;
    case 4:
      var value = msg.getTypedMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readMessage, proto.hyperspace.MetadataValue.deserializeBinaryFromReader, "", new proto.hyperspace.MetadataValue());
         });
      break;
    case 5:
      var value = /** @type {!Uint8Array} */ (reader.readBytes());
      msg.setPayload(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.SearchResult.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.SearchResult.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.SearchResult} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SearchResult.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      1,
      f
    );
  }
  f = message.getDistance();
  if (f !== 0.0) {
    writer.writeDouble(
      2,
      f
    );
  }
  f = message.getMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(3, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeString);
  }
  f = message.getTypedMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(4, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeMessage, proto.hyperspace.MetadataValue.serializeBinaryToWriter);
  }
  f = /** @type {!(string|Uint8Array)} */ (jspb.Message.getField(message, 5));
  if (f != null) {
    writer.writeBytes(
      5,
      f
    );
  }
};


/**
 * optional uint32 id = 1;
 * @return {number}
 */
proto.hyperspace.SearchResult.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SearchResult} returns this
 */
proto.hyperspace.SearchResult.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};


/**
 * optional double distance = 2;
 * @return {number}
 */
proto.hyperspace.SearchResult.prototype.getDistance = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 2, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SearchResult} returns this
 */
proto.hyperspace.SearchResult.prototype.setDistance = function(value) {
  return jspb.Message.setProto3FloatField(this, 2, value);
};


/**
 * map<string, string> metadata = 3;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,string>}
 */
proto.hyperspace.SearchResult.prototype.getMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,string>} */ (
      jspb.Message.getMapField(this, 3, opt_noLazyCreate,
      null));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.SearchResult} returns this
 */
proto.hyperspace.SearchResult.prototype.clearMetadataMap = function() {
  this.getMetadataMap().clear();
  return this;};


/**
 * map<string, MetadataValue> typed_metadata = 4;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,!proto.hyperspace.MetadataValue>}
 */
proto.hyperspace.SearchResult.prototype.getTypedMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,!proto.hyperspace.MetadataValue>} */ (
      jspb.Message.getMapField(this, 4, opt_noLazyCreate,
      proto.hyperspace.MetadataValue));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.SearchResult} returns this
 */
proto.hyperspace.SearchResult.prototype.clearTypedMetadataMap = function() {
  this.getTypedMetadataMap().clear();
  return this;};


/**
 * optional bytes payload = 5;
 * @return {!(string|Uint8Array)}
 */
proto.hyperspace.SearchResult.prototype.getPayload = function() {
  return /** @type {!(string|Uint8Array)} */ (jspb.Message.getFieldWithDefault(this, 5, ""));
};


/**
 * optional bytes payload = 5;
 * This is a type-conversion wrapper around `getPayload()`
 * @return {string}
 */
proto.hyperspace.SearchResult.prototype.getPayload_asB64 = function() {
  return /** @type {string} */ (jspb.Message.bytesAsB64(
      this.getPayload()));
};


/**
 * optional bytes payload = 5;
 * Note that Uint8Array is not supported on all browsers.
 * @see http://caniuse.com/Uint8Array
 * This is a type-conversion wrapper around `getPayload()`
 * @return {!Uint8Array}
 */
proto.hyperspace.SearchResult.prototype.getPayload_asU8 = function() {
  return /** @type {!Uint8Array} */ (jspb.Message.bytesAsU8(
      this.getPayload()));
};


/**
 * @param {!(string|Uint8Array)} value
 * @return {!proto.hyperspace.SearchResult} returns this
 */
proto.hyperspace.SearchResult.prototype.setPayload = function(value) {
  return jspb.Message.setField(this, 5, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.SearchResult} returns this
 */
proto.hyperspace.SearchResult.prototype.clearPayload = function() {
  return jspb.Message.setField(this, 5, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.SearchResult.prototype.hasPayload = function() {
  return jspb.Message.getField(this, 5) != null;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.GetNodeRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.GetNodeRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.GetNodeRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetNodeRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    id: jspb.Message.getFieldWithDefault(msg, 2, 0),
    layer: jspb.Message.getFieldWithDefault(msg, 3, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.GetNodeRequest}
 */
proto.hyperspace.GetNodeRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.GetNodeRequest;
  return proto.hyperspace.GetNodeRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.GetNodeRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.GetNodeRequest}
 */
proto.hyperspace.GetNodeRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setLayer(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.GetNodeRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.GetNodeRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.GetNodeRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetNodeRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getLayer();
  if (f !== 0) {
    writer.writeUint32(
      3,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.GetNodeRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.GetNodeRequest} returns this
 */
proto.hyperspace.GetNodeRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint32 id = 2;
 * @return {number}
 */
proto.hyperspace.GetNodeRequest.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.GetNodeRequest} returns this
 */
proto.hyperspace.GetNodeRequest.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional uint32 layer = 3;
 * @return {number}
 */
proto.hyperspace.GetNodeRequest.prototype.getLayer = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.GetNodeRequest} returns this
 */
proto.hyperspace.GetNodeRequest.prototype.setLayer = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.GraphNode.repeatedFields_ = [3,6];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.GraphNode.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.GraphNode.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.GraphNode} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GraphNode.toObject = function(includeInstance, msg) {
  var f, obj = {
    id: jspb.Message.getFieldWithDefault(msg, 1, 0),
    layer: jspb.Message.getFieldWithDefault(msg, 2, 0),
    neighborsList: (f = jspb.Message.getRepeatedField(msg, 3)) == null ? undefined : f,
    metadataMap: (f = msg.getMetadataMap()) ? f.toObject(includeInstance, undefined) : [],
    typedMetadataMap: (f = msg.getTypedMetadataMap()) ? f.toObject(includeInstance, proto.hyperspace.MetadataValue.toObject) : [],
    edgeTypesList: (f = jspb.Message.getRepeatedField(msg, 6)) == null ? undefined : f
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.GraphNode}
 */
proto.hyperspace.GraphNode.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.GraphNode;
  return proto.hyperspace.GraphNode.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.GraphNode} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.GraphNode}
 */
proto.hyperspace.GraphNode.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setLayer(value);
      break;
    case 3:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedUint32() : [reader.readUint32()]);
      for (var i = 0; i < values.length; i++) {
        msg.addNeighbors(values[i]);
      }
      break;
    case 4:
      var value = msg.getMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readString, null, "", "");
         });
      break;
    case 5:
      var value = msg.getTypedMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readMessage, proto.hyperspace.MetadataValue.deserializeBinaryFromReader, "", new proto.hyperspace.MetadataValue());
         });
      break;
    case 6:
      var values = /** @type {!Array<!proto.hyperspace.EdgeType>} */ (reader.isDelimited() ? reader.readPackedEnum() : [reader.readEnum()]);
      for (var i = 0; i < values.length; i++) {
        msg.addEdgeTypes(values[i]);
      }
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.GraphNode.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.GraphNode.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.GraphNode} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GraphNode.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      1,
      f
    );
  }
  f = message.getLayer();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getNeighborsList();
  if (f.length > 0) {
    writer.writePackedUint32(
      3,
      f
    );
  }
  f = message.getMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(4, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeString);
  }
  f = message.getTypedMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(5, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeMessage, proto.hyperspace.MetadataValue.serializeBinaryToWriter);
  }
  f = message.getEdgeTypesList();
  if (f.length > 0) {
    writer.writePackedEnum(
      6,
      f
    );
  }
};


/**
 * optional uint32 id = 1;
 * @return {number}
 */
proto.hyperspace.GraphNode.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.GraphNode} returns this
 */
proto.hyperspace.GraphNode.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};


/**
 * optional uint32 layer = 2;
 * @return {number}
 */
proto.hyperspace.GraphNode.prototype.getLayer = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.GraphNode} returns this
 */
proto.hyperspace.GraphNode.prototype.setLayer = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * repeated uint32 neighbors = 3;
 * @return {!Array<number>}
 */
proto.hyperspace.GraphNode.prototype.getNeighborsList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedField(this, 3));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.GraphNode} returns this
 */
proto.hyperspace.GraphNode.prototype.setNeighborsList = function(value) {
  return jspb.Message.setField(this, 3, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.GraphNode} returns this
 */
proto.hyperspace.GraphNode.prototype.addNeighbors = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 3, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.GraphNode} returns this
 */
proto.hyperspace.GraphNode.prototype.clearNeighborsList = function() {
  return this.setNeighborsList([]);
};


/**
 * map<string, string> metadata = 4;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,string>}
 */
proto.hyperspace.GraphNode.prototype.getMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,string>} */ (
      jspb.Message.getMapField(this, 4, opt_noLazyCreate,
      null));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.GraphNode} returns this
 */
proto.hyperspace.GraphNode.prototype.clearMetadataMap = function() {
  this.getMetadataMap().clear();
  return this;};


/**
 * map<string, MetadataValue> typed_metadata = 5;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,!proto.hyperspace.MetadataValue>}
 */
proto.hyperspace.GraphNode.prototype.getTypedMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,!proto.hyperspace.MetadataValue>} */ (
      jspb.Message.getMapField(this, 5, opt_noLazyCreate,
      proto.hyperspace.MetadataValue));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.GraphNode} returns this
 */
proto.hyperspace.GraphNode.prototype.clearTypedMetadataMap = function() {
  this.getTypedMetadataMap().clear();
  return this;};


/**
 * repeated EdgeType edge_types = 6;
 * @return {!Array<!proto.hyperspace.EdgeType>}
 */
proto.hyperspace.GraphNode.prototype.getEdgeTypesList = function() {
  return /** @type {!Array<!proto.hyperspace.EdgeType>} */ (jspb.Message.getRepeatedField(this, 6));
};


/**
 * @param {!Array<!proto.hyperspace.EdgeType>} value
 * @return {!proto.hyperspace.GraphNode} returns this
 */
proto.hyperspace.GraphNode.prototype.setEdgeTypesList = function(value) {
  return jspb.Message.setField(this, 6, value || []);
};


/**
 * @param {!proto.hyperspace.EdgeType} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.GraphNode} returns this
 */
proto.hyperspace.GraphNode.prototype.addEdgeTypes = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 6, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.GraphNode} returns this
 */
proto.hyperspace.GraphNode.prototype.clearEdgeTypesList = function() {
  return this.setEdgeTypesList([]);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.GetNeighborsRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.GetNeighborsRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.GetNeighborsRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetNeighborsRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    id: jspb.Message.getFieldWithDefault(msg, 2, 0),
    layer: jspb.Message.getFieldWithDefault(msg, 3, 0),
    limit: jspb.Message.getFieldWithDefault(msg, 4, 0),
    offset: jspb.Message.getFieldWithDefault(msg, 5, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.GetNeighborsRequest}
 */
proto.hyperspace.GetNeighborsRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.GetNeighborsRequest;
  return proto.hyperspace.GetNeighborsRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.GetNeighborsRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.GetNeighborsRequest}
 */
proto.hyperspace.GetNeighborsRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setLayer(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setLimit(value);
      break;
    case 5:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setOffset(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.GetNeighborsRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.GetNeighborsRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.GetNeighborsRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetNeighborsRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getLayer();
  if (f !== 0) {
    writer.writeUint32(
      3,
      f
    );
  }
  f = message.getLimit();
  if (f !== 0) {
    writer.writeUint32(
      4,
      f
    );
  }
  f = message.getOffset();
  if (f !== 0) {
    writer.writeUint32(
      5,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.GetNeighborsRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.GetNeighborsRequest} returns this
 */
proto.hyperspace.GetNeighborsRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint32 id = 2;
 * @return {number}
 */
proto.hyperspace.GetNeighborsRequest.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.GetNeighborsRequest} returns this
 */
proto.hyperspace.GetNeighborsRequest.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional uint32 layer = 3;
 * @return {number}
 */
proto.hyperspace.GetNeighborsRequest.prototype.getLayer = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.GetNeighborsRequest} returns this
 */
proto.hyperspace.GetNeighborsRequest.prototype.setLayer = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};


/**
 * optional uint32 limit = 4;
 * @return {number}
 */
proto.hyperspace.GetNeighborsRequest.prototype.getLimit = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 4, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.GetNeighborsRequest} returns this
 */
proto.hyperspace.GetNeighborsRequest.prototype.setLimit = function(value) {
  return jspb.Message.setProto3IntField(this, 4, value);
};


/**
 * optional uint32 offset = 5;
 * @return {number}
 */
proto.hyperspace.GetNeighborsRequest.prototype.getOffset = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 5, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.GetNeighborsRequest} returns this
 */
proto.hyperspace.GetNeighborsRequest.prototype.setOffset = function(value) {
  return jspb.Message.setProto3IntField(this, 5, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.GetNeighborsResponse.repeatedFields_ = [1,2];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.GetNeighborsResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.GetNeighborsResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.GetNeighborsResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetNeighborsResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    neighborsList: jspb.Message.toObjectList(msg.getNeighborsList(),
    proto.hyperspace.GraphNode.toObject, includeInstance),
    edgeWeightsList: (f = jspb.Message.getRepeatedFloatingPointField(msg, 2)) == null ? undefined : f
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.GetNeighborsResponse}
 */
proto.hyperspace.GetNeighborsResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.GetNeighborsResponse;
  return proto.hyperspace.GetNeighborsResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.GetNeighborsResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.GetNeighborsResponse}
 */
proto.hyperspace.GetNeighborsResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.GraphNode;
      reader.readMessage(value,proto.hyperspace.GraphNode.deserializeBinaryFromReader);
      msg.addNeighbors(value);
      break;
    case 2:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedDouble() : [reader.readDouble()]);
      for (var i = 0; i < values.length; i++) {
        msg.addEdgeWeights(values[i]);
      }
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.GetNeighborsResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.GetNeighborsResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.GetNeighborsResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetNeighborsResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getNeighborsList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      1,
      f,
      proto.hyperspace.GraphNode.serializeBinaryToWriter
    );
  }
  f = message.getEdgeWeightsList();
  if (f.length > 0) {
    writer.writePackedDouble(
      2,
      f
    );
  }
};


/**
 * repeated GraphNode neighbors = 1;
 * @return {!Array<!proto.hyperspace.GraphNode>}
 */
proto.hyperspace.GetNeighborsResponse.prototype.getNeighborsList = function() {
  return /** @type{!Array<!proto.hyperspace.GraphNode>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.GraphNode, 1));
};


/**
 * @param {!Array<!proto.hyperspace.GraphNode>} value
 * @return {!proto.hyperspace.GetNeighborsResponse} returns this
*/
proto.hyperspace.GetNeighborsResponse.prototype.setNeighborsList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 1, value);
};


/**
 * @param {!proto.hyperspace.GraphNode=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.GraphNode}
 */
proto.hyperspace.GetNeighborsResponse.prototype.addNeighbors = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 1, opt_value, proto.hyperspace.GraphNode, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.GetNeighborsResponse} returns this
 */
proto.hyperspace.GetNeighborsResponse.prototype.clearNeighborsList = function() {
  return this.setNeighborsList([]);
};


/**
 * repeated double edge_weights = 2;
 * @return {!Array<number>}
 */
proto.hyperspace.GetNeighborsResponse.prototype.getEdgeWeightsList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 2));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.GetNeighborsResponse} returns this
 */
proto.hyperspace.GetNeighborsResponse.prototype.setEdgeWeightsList = function(value) {
  return jspb.Message.setField(this, 2, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.GetNeighborsResponse} returns this
 */
proto.hyperspace.GetNeighborsResponse.prototype.addEdgeWeights = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 2, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.GetNeighborsResponse} returns this
 */
proto.hyperspace.GetNeighborsResponse.prototype.clearEdgeWeightsList = function() {
  return this.setEdgeWeightsList([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.TraverseRequest.repeatedFields_ = [7];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.TraverseRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.TraverseRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.TraverseRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.TraverseRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    startId: jspb.Message.getFieldWithDefault(msg, 2, 0),
    maxDepth: jspb.Message.getFieldWithDefault(msg, 3, 0),
    maxNodes: jspb.Message.getFieldWithDefault(msg, 4, 0),
    layer: jspb.Message.getFieldWithDefault(msg, 5, 0),
    filterMap: (f = msg.getFilterMap()) ? f.toObject(includeInstance, undefined) : [],
    filtersList: jspb.Message.toObjectList(msg.getFiltersList(),
    proto.hyperspace.Filter.toObject, includeInstance),
    traversalMode: jspb.Message.getFieldWithDefault(msg, 8, 0),
    breadthLimit: jspb.Message.getFieldWithDefault(msg, 9, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.TraverseRequest}
 */
proto.hyperspace.TraverseRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.TraverseRequest;
  return proto.hyperspace.TraverseRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.TraverseRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.TraverseRequest}
 */
proto.hyperspace.TraverseRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setStartId(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setMaxDepth(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setMaxNodes(value);
      break;
    case 5:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setLayer(value);
      break;
    case 6:
      var value = msg.getFilterMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readString, null, "", "");
         });
      break;
    case 7:
      var value = new proto.hyperspace.Filter;
      reader.readMessage(value,proto.hyperspace.Filter.deserializeBinaryFromReader);
      msg.addFilters(value);
      break;
    case 8:
      var value = /** @type {!proto.hyperspace.TraversalMode} */ (reader.readEnum());
      msg.setTraversalMode(value);
      break;
    case 9:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setBreadthLimit(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.TraverseRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.TraverseRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.TraverseRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.TraverseRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getStartId();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getMaxDepth();
  if (f !== 0) {
    writer.writeUint32(
      3,
      f
    );
  }
  f = message.getMaxNodes();
  if (f !== 0) {
    writer.writeUint32(
      4,
      f
    );
  }
  f = message.getLayer();
  if (f !== 0) {
    writer.writeUint32(
      5,
      f
    );
  }
  f = message.getFilterMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(6, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeString);
  }
  f = message.getFiltersList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      7,
      f,
      proto.hyperspace.Filter.serializeBinaryToWriter
    );
  }
  f = message.getTraversalMode();
  if (f !== 0.0) {
    writer.writeEnum(
      8,
      f
    );
  }
  f = message.getBreadthLimit();
  if (f !== 0) {
    writer.writeUint32(
      9,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.TraverseRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.TraverseRequest} returns this
 */
proto.hyperspace.TraverseRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint32 start_id = 2;
 * @return {number}
 */
proto.hyperspace.TraverseRequest.prototype.getStartId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.TraverseRequest} returns this
 */
proto.hyperspace.TraverseRequest.prototype.setStartId = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional uint32 max_depth = 3;
 * @return {number}
 */
proto.hyperspace.TraverseRequest.prototype.getMaxDepth = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.TraverseRequest} returns this
 */
proto.hyperspace.TraverseRequest.prototype.setMaxDepth = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};


/**
 * optional uint32 max_nodes = 4;
 * @return {number}
 */
proto.hyperspace.TraverseRequest.prototype.getMaxNodes = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 4, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.TraverseRequest} returns this
 */
proto.hyperspace.TraverseRequest.prototype.setMaxNodes = function(value) {
  return jspb.Message.setProto3IntField(this, 4, value);
};


/**
 * optional uint32 layer = 5;
 * @return {number}
 */
proto.hyperspace.TraverseRequest.prototype.getLayer = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 5, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.TraverseRequest} returns this
 */
proto.hyperspace.TraverseRequest.prototype.setLayer = function(value) {
  return jspb.Message.setProto3IntField(this, 5, value);
};


/**
 * map<string, string> filter = 6;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,string>}
 */
proto.hyperspace.TraverseRequest.prototype.getFilterMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,string>} */ (
      jspb.Message.getMapField(this, 6, opt_noLazyCreate,
      null));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.TraverseRequest} returns this
 */
proto.hyperspace.TraverseRequest.prototype.clearFilterMap = function() {
  this.getFilterMap().clear();
  return this;};


/**
 * repeated Filter filters = 7;
 * @return {!Array<!proto.hyperspace.Filter>}
 */
proto.hyperspace.TraverseRequest.prototype.getFiltersList = function() {
  return /** @type{!Array<!proto.hyperspace.Filter>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.Filter, 7));
};


/**
 * @param {!Array<!proto.hyperspace.Filter>} value
 * @return {!proto.hyperspace.TraverseRequest} returns this
*/
proto.hyperspace.TraverseRequest.prototype.setFiltersList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 7, value);
};


/**
 * @param {!proto.hyperspace.Filter=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.Filter}
 */
proto.hyperspace.TraverseRequest.prototype.addFilters = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 7, opt_value, proto.hyperspace.Filter, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.TraverseRequest} returns this
 */
proto.hyperspace.TraverseRequest.prototype.clearFiltersList = function() {
  return this.setFiltersList([]);
};


/**
 * optional TraversalMode traversal_mode = 8;
 * @return {!proto.hyperspace.TraversalMode}
 */
proto.hyperspace.TraverseRequest.prototype.getTraversalMode = function() {
  return /** @type {!proto.hyperspace.TraversalMode} */ (jspb.Message.getFieldWithDefault(this, 8, 0));
};


/**
 * @param {!proto.hyperspace.TraversalMode} value
 * @return {!proto.hyperspace.TraverseRequest} returns this
 */
proto.hyperspace.TraverseRequest.prototype.setTraversalMode = function(value) {
  return jspb.Message.setProto3EnumField(this, 8, value);
};


/**
 * optional uint32 breadth_limit = 9;
 * @return {number}
 */
proto.hyperspace.TraverseRequest.prototype.getBreadthLimit = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 9, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.TraverseRequest} returns this
 */
proto.hyperspace.TraverseRequest.prototype.setBreadthLimit = function(value) {
  return jspb.Message.setProto3IntField(this, 9, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.TraverseResponse.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.TraverseResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.TraverseResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.TraverseResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.TraverseResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    nodesList: jspb.Message.toObjectList(msg.getNodesList(),
    proto.hyperspace.GraphNode.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.TraverseResponse}
 */
proto.hyperspace.TraverseResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.TraverseResponse;
  return proto.hyperspace.TraverseResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.TraverseResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.TraverseResponse}
 */
proto.hyperspace.TraverseResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.GraphNode;
      reader.readMessage(value,proto.hyperspace.GraphNode.deserializeBinaryFromReader);
      msg.addNodes(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.TraverseResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.TraverseResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.TraverseResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.TraverseResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getNodesList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      1,
      f,
      proto.hyperspace.GraphNode.serializeBinaryToWriter
    );
  }
};


/**
 * repeated GraphNode nodes = 1;
 * @return {!Array<!proto.hyperspace.GraphNode>}
 */
proto.hyperspace.TraverseResponse.prototype.getNodesList = function() {
  return /** @type{!Array<!proto.hyperspace.GraphNode>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.GraphNode, 1));
};


/**
 * @param {!Array<!proto.hyperspace.GraphNode>} value
 * @return {!proto.hyperspace.TraverseResponse} returns this
*/
proto.hyperspace.TraverseResponse.prototype.setNodesList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 1, value);
};


/**
 * @param {!proto.hyperspace.GraphNode=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.GraphNode}
 */
proto.hyperspace.TraverseResponse.prototype.addNodes = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 1, opt_value, proto.hyperspace.GraphNode, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.TraverseResponse} returns this
 */
proto.hyperspace.TraverseResponse.prototype.clearNodesList = function() {
  return this.setNodesList([]);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.GetSubsumptionTreeRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.GetSubsumptionTreeRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.GetSubsumptionTreeRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetSubsumptionTreeRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    rootId: jspb.Message.getFieldWithDefault(msg, 2, 0),
    maxDepth: jspb.Message.getFieldWithDefault(msg, 3, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.GetSubsumptionTreeRequest}
 */
proto.hyperspace.GetSubsumptionTreeRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.GetSubsumptionTreeRequest;
  return proto.hyperspace.GetSubsumptionTreeRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.GetSubsumptionTreeRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.GetSubsumptionTreeRequest}
 */
proto.hyperspace.GetSubsumptionTreeRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setRootId(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setMaxDepth(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.GetSubsumptionTreeRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.GetSubsumptionTreeRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.GetSubsumptionTreeRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetSubsumptionTreeRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getRootId();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getMaxDepth();
  if (f !== 0) {
    writer.writeUint32(
      3,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.GetSubsumptionTreeRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.GetSubsumptionTreeRequest} returns this
 */
proto.hyperspace.GetSubsumptionTreeRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint32 root_id = 2;
 * @return {number}
 */
proto.hyperspace.GetSubsumptionTreeRequest.prototype.getRootId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.GetSubsumptionTreeRequest} returns this
 */
proto.hyperspace.GetSubsumptionTreeRequest.prototype.setRootId = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional uint32 max_depth = 3;
 * @return {number}
 */
proto.hyperspace.GetSubsumptionTreeRequest.prototype.getMaxDepth = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.GetSubsumptionTreeRequest} returns this
 */
proto.hyperspace.GetSubsumptionTreeRequest.prototype.setMaxDepth = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.GetSubsumptionTreeResponse.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.GetSubsumptionTreeResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.GetSubsumptionTreeResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.GetSubsumptionTreeResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetSubsumptionTreeResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    nodesList: jspb.Message.toObjectList(msg.getNodesList(),
    proto.hyperspace.GraphNode.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.GetSubsumptionTreeResponse}
 */
proto.hyperspace.GetSubsumptionTreeResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.GetSubsumptionTreeResponse;
  return proto.hyperspace.GetSubsumptionTreeResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.GetSubsumptionTreeResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.GetSubsumptionTreeResponse}
 */
proto.hyperspace.GetSubsumptionTreeResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.GraphNode;
      reader.readMessage(value,proto.hyperspace.GraphNode.deserializeBinaryFromReader);
      msg.addNodes(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.GetSubsumptionTreeResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.GetSubsumptionTreeResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.GetSubsumptionTreeResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetSubsumptionTreeResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getNodesList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      1,
      f,
      proto.hyperspace.GraphNode.serializeBinaryToWriter
    );
  }
};


/**
 * repeated GraphNode nodes = 1;
 * @return {!Array<!proto.hyperspace.GraphNode>}
 */
proto.hyperspace.GetSubsumptionTreeResponse.prototype.getNodesList = function() {
  return /** @type{!Array<!proto.hyperspace.GraphNode>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.GraphNode, 1));
};


/**
 * @param {!Array<!proto.hyperspace.GraphNode>} value
 * @return {!proto.hyperspace.GetSubsumptionTreeResponse} returns this
*/
proto.hyperspace.GetSubsumptionTreeResponse.prototype.setNodesList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 1, value);
};


/**
 * @param {!proto.hyperspace.GraphNode=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.GraphNode}
 */
proto.hyperspace.GetSubsumptionTreeResponse.prototype.addNodes = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 1, opt_value, proto.hyperspace.GraphNode, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.GetSubsumptionTreeResponse} returns this
 */
proto.hyperspace.GetSubsumptionTreeResponse.prototype.clearNodesList = function() {
  return this.setNodesList([]);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.FindSemanticClustersRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.FindSemanticClustersRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.FindSemanticClustersRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.FindSemanticClustersRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    layer: jspb.Message.getFieldWithDefault(msg, 2, 0),
    minClusterSize: jspb.Message.getFieldWithDefault(msg, 3, 0),
    maxClusters: jspb.Message.getFieldWithDefault(msg, 4, 0),
    maxNodes: jspb.Message.getFieldWithDefault(msg, 5, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.FindSemanticClustersRequest}
 */
proto.hyperspace.FindSemanticClustersRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.FindSemanticClustersRequest;
  return proto.hyperspace.FindSemanticClustersRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.FindSemanticClustersRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.FindSemanticClustersRequest}
 */
proto.hyperspace.FindSemanticClustersRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setLayer(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setMinClusterSize(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setMaxClusters(value);
      break;
    case 5:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setMaxNodes(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.FindSemanticClustersRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.FindSemanticClustersRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.FindSemanticClustersRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.FindSemanticClustersRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getLayer();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getMinClusterSize();
  if (f !== 0) {
    writer.writeUint32(
      3,
      f
    );
  }
  f = message.getMaxClusters();
  if (f !== 0) {
    writer.writeUint32(
      4,
      f
    );
  }
  f = message.getMaxNodes();
  if (f !== 0) {
    writer.writeUint32(
      5,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.FindSemanticClustersRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.FindSemanticClustersRequest} returns this
 */
proto.hyperspace.FindSemanticClustersRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint32 layer = 2;
 * @return {number}
 */
proto.hyperspace.FindSemanticClustersRequest.prototype.getLayer = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.FindSemanticClustersRequest} returns this
 */
proto.hyperspace.FindSemanticClustersRequest.prototype.setLayer = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional uint32 min_cluster_size = 3;
 * @return {number}
 */
proto.hyperspace.FindSemanticClustersRequest.prototype.getMinClusterSize = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.FindSemanticClustersRequest} returns this
 */
proto.hyperspace.FindSemanticClustersRequest.prototype.setMinClusterSize = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};


/**
 * optional uint32 max_clusters = 4;
 * @return {number}
 */
proto.hyperspace.FindSemanticClustersRequest.prototype.getMaxClusters = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 4, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.FindSemanticClustersRequest} returns this
 */
proto.hyperspace.FindSemanticClustersRequest.prototype.setMaxClusters = function(value) {
  return jspb.Message.setProto3IntField(this, 4, value);
};


/**
 * optional uint32 max_nodes = 5;
 * @return {number}
 */
proto.hyperspace.FindSemanticClustersRequest.prototype.getMaxNodes = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 5, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.FindSemanticClustersRequest} returns this
 */
proto.hyperspace.FindSemanticClustersRequest.prototype.setMaxNodes = function(value) {
  return jspb.Message.setProto3IntField(this, 5, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.GetConceptParentsRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.GetConceptParentsRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.GetConceptParentsRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetConceptParentsRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    id: jspb.Message.getFieldWithDefault(msg, 2, 0),
    layer: jspb.Message.getFieldWithDefault(msg, 3, 0),
    limit: jspb.Message.getFieldWithDefault(msg, 4, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.GetConceptParentsRequest}
 */
proto.hyperspace.GetConceptParentsRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.GetConceptParentsRequest;
  return proto.hyperspace.GetConceptParentsRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.GetConceptParentsRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.GetConceptParentsRequest}
 */
proto.hyperspace.GetConceptParentsRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setLayer(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setLimit(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.GetConceptParentsRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.GetConceptParentsRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.GetConceptParentsRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetConceptParentsRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getLayer();
  if (f !== 0) {
    writer.writeUint32(
      3,
      f
    );
  }
  f = message.getLimit();
  if (f !== 0) {
    writer.writeUint32(
      4,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.GetConceptParentsRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.GetConceptParentsRequest} returns this
 */
proto.hyperspace.GetConceptParentsRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint32 id = 2;
 * @return {number}
 */
proto.hyperspace.GetConceptParentsRequest.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.GetConceptParentsRequest} returns this
 */
proto.hyperspace.GetConceptParentsRequest.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional uint32 layer = 3;
 * @return {number}
 */
proto.hyperspace.GetConceptParentsRequest.prototype.getLayer = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.GetConceptParentsRequest} returns this
 */
proto.hyperspace.GetConceptParentsRequest.prototype.setLayer = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};


/**
 * optional uint32 limit = 4;
 * @return {number}
 */
proto.hyperspace.GetConceptParentsRequest.prototype.getLimit = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 4, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.GetConceptParentsRequest} returns this
 */
proto.hyperspace.GetConceptParentsRequest.prototype.setLimit = function(value) {
  return jspb.Message.setProto3IntField(this, 4, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.GetConceptParentsResponse.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.GetConceptParentsResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.GetConceptParentsResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.GetConceptParentsResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetConceptParentsResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    parentsList: jspb.Message.toObjectList(msg.getParentsList(),
    proto.hyperspace.GraphNode.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.GetConceptParentsResponse}
 */
proto.hyperspace.GetConceptParentsResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.GetConceptParentsResponse;
  return proto.hyperspace.GetConceptParentsResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.GetConceptParentsResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.GetConceptParentsResponse}
 */
proto.hyperspace.GetConceptParentsResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.GraphNode;
      reader.readMessage(value,proto.hyperspace.GraphNode.deserializeBinaryFromReader);
      msg.addParents(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.GetConceptParentsResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.GetConceptParentsResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.GetConceptParentsResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GetConceptParentsResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getParentsList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      1,
      f,
      proto.hyperspace.GraphNode.serializeBinaryToWriter
    );
  }
};


/**
 * repeated GraphNode parents = 1;
 * @return {!Array<!proto.hyperspace.GraphNode>}
 */
proto.hyperspace.GetConceptParentsResponse.prototype.getParentsList = function() {
  return /** @type{!Array<!proto.hyperspace.GraphNode>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.GraphNode, 1));
};


/**
 * @param {!Array<!proto.hyperspace.GraphNode>} value
 * @return {!proto.hyperspace.GetConceptParentsResponse} returns this
*/
proto.hyperspace.GetConceptParentsResponse.prototype.setParentsList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 1, value);
};


/**
 * @param {!proto.hyperspace.GraphNode=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.GraphNode}
 */
proto.hyperspace.GetConceptParentsResponse.prototype.addParents = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 1, opt_value, proto.hyperspace.GraphNode, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.GetConceptParentsResponse} returns this
 */
proto.hyperspace.GetConceptParentsResponse.prototype.clearParentsList = function() {
  return this.setParentsList([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.GraphCluster.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.GraphCluster.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.GraphCluster.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.GraphCluster} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GraphCluster.toObject = function(includeInstance, msg) {
  var f, obj = {
    nodeIdsList: (f = jspb.Message.getRepeatedField(msg, 1)) == null ? undefined : f
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.GraphCluster}
 */
proto.hyperspace.GraphCluster.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.GraphCluster;
  return proto.hyperspace.GraphCluster.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.GraphCluster} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.GraphCluster}
 */
proto.hyperspace.GraphCluster.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedUint32() : [reader.readUint32()]);
      for (var i = 0; i < values.length; i++) {
        msg.addNodeIds(values[i]);
      }
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.GraphCluster.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.GraphCluster.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.GraphCluster} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.GraphCluster.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getNodeIdsList();
  if (f.length > 0) {
    writer.writePackedUint32(
      1,
      f
    );
  }
};


/**
 * repeated uint32 node_ids = 1;
 * @return {!Array<number>}
 */
proto.hyperspace.GraphCluster.prototype.getNodeIdsList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedField(this, 1));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.GraphCluster} returns this
 */
proto.hyperspace.GraphCluster.prototype.setNodeIdsList = function(value) {
  return jspb.Message.setField(this, 1, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.GraphCluster} returns this
 */
proto.hyperspace.GraphCluster.prototype.addNodeIds = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 1, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.GraphCluster} returns this
 */
proto.hyperspace.GraphCluster.prototype.clearNodeIdsList = function() {
  return this.setNodeIdsList([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.FindSemanticClustersResponse.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.FindSemanticClustersResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.FindSemanticClustersResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.FindSemanticClustersResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.FindSemanticClustersResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    clustersList: jspb.Message.toObjectList(msg.getClustersList(),
    proto.hyperspace.GraphCluster.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.FindSemanticClustersResponse}
 */
proto.hyperspace.FindSemanticClustersResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.FindSemanticClustersResponse;
  return proto.hyperspace.FindSemanticClustersResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.FindSemanticClustersResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.FindSemanticClustersResponse}
 */
proto.hyperspace.FindSemanticClustersResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.GraphCluster;
      reader.readMessage(value,proto.hyperspace.GraphCluster.deserializeBinaryFromReader);
      msg.addClusters(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.FindSemanticClustersResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.FindSemanticClustersResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.FindSemanticClustersResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.FindSemanticClustersResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getClustersList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      1,
      f,
      proto.hyperspace.GraphCluster.serializeBinaryToWriter
    );
  }
};


/**
 * repeated GraphCluster clusters = 1;
 * @return {!Array<!proto.hyperspace.GraphCluster>}
 */
proto.hyperspace.FindSemanticClustersResponse.prototype.getClustersList = function() {
  return /** @type{!Array<!proto.hyperspace.GraphCluster>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.GraphCluster, 1));
};


/**
 * @param {!Array<!proto.hyperspace.GraphCluster>} value
 * @return {!proto.hyperspace.FindSemanticClustersResponse} returns this
*/
proto.hyperspace.FindSemanticClustersResponse.prototype.setClustersList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 1, value);
};


/**
 * @param {!proto.hyperspace.GraphCluster=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.GraphCluster}
 */
proto.hyperspace.FindSemanticClustersResponse.prototype.addClusters = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 1, opt_value, proto.hyperspace.GraphCluster, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.FindSemanticClustersResponse} returns this
 */
proto.hyperspace.FindSemanticClustersResponse.prototype.clearClustersList = function() {
  return this.setClustersList([]);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.EdgeItem.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.EdgeItem.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.EdgeItem} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.EdgeItem.toObject = function(includeInstance, msg) {
  var f, obj = {
    sourceId: jspb.Message.getFieldWithDefault(msg, 1, 0),
    targetId: jspb.Message.getFieldWithDefault(msg, 2, 0),
    relation: jspb.Message.getFieldWithDefault(msg, 3, ""),
    weight: jspb.Message.getFloatingPointFieldWithDefault(msg, 4, 0.0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.EdgeItem}
 */
proto.hyperspace.EdgeItem.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.EdgeItem;
  return proto.hyperspace.EdgeItem.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.EdgeItem} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.EdgeItem}
 */
proto.hyperspace.EdgeItem.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setSourceId(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setTargetId(value);
      break;
    case 3:
      var value = /** @type {string} */ (reader.readString());
      msg.setRelation(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readFloat());
      msg.setWeight(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.EdgeItem.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.EdgeItem.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.EdgeItem} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.EdgeItem.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getSourceId();
  if (f !== 0) {
    writer.writeUint32(
      1,
      f
    );
  }
  f = message.getTargetId();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getRelation();
  if (f.length > 0) {
    writer.writeString(
      3,
      f
    );
  }
  f = message.getWeight();
  if (f !== 0.0) {
    writer.writeFloat(
      4,
      f
    );
  }
};


/**
 * optional uint32 source_id = 1;
 * @return {number}
 */
proto.hyperspace.EdgeItem.prototype.getSourceId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.EdgeItem} returns this
 */
proto.hyperspace.EdgeItem.prototype.setSourceId = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};


/**
 * optional uint32 target_id = 2;
 * @return {number}
 */
proto.hyperspace.EdgeItem.prototype.getTargetId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.EdgeItem} returns this
 */
proto.hyperspace.EdgeItem.prototype.setTargetId = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional string relation = 3;
 * @return {string}
 */
proto.hyperspace.EdgeItem.prototype.getRelation = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 3, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.EdgeItem} returns this
 */
proto.hyperspace.EdgeItem.prototype.setRelation = function(value) {
  return jspb.Message.setProto3StringField(this, 3, value);
};


/**
 * optional float weight = 4;
 * @return {number}
 */
proto.hyperspace.EdgeItem.prototype.getWeight = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 4, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.EdgeItem} returns this
 */
proto.hyperspace.EdgeItem.prototype.setWeight = function(value) {
  return jspb.Message.setProto3FloatField(this, 4, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.LinkRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.LinkRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.LinkRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.LinkRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    edge: (f = msg.getEdge()) && proto.hyperspace.EdgeItem.toObject(includeInstance, f)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.LinkRequest}
 */
proto.hyperspace.LinkRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.LinkRequest;
  return proto.hyperspace.LinkRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.LinkRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.LinkRequest}
 */
proto.hyperspace.LinkRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = new proto.hyperspace.EdgeItem;
      reader.readMessage(value,proto.hyperspace.EdgeItem.deserializeBinaryFromReader);
      msg.setEdge(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.LinkRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.LinkRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.LinkRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.LinkRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getEdge();
  if (f != null) {
    writer.writeMessage(
      2,
      f,
      proto.hyperspace.EdgeItem.serializeBinaryToWriter
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.LinkRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.LinkRequest} returns this
 */
proto.hyperspace.LinkRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional EdgeItem edge = 2;
 * @return {?proto.hyperspace.EdgeItem}
 */
proto.hyperspace.LinkRequest.prototype.getEdge = function() {
  return /** @type{?proto.hyperspace.EdgeItem} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.EdgeItem, 2));
};


/**
 * @param {?proto.hyperspace.EdgeItem|undefined} value
 * @return {!proto.hyperspace.LinkRequest} returns this
*/
proto.hyperspace.LinkRequest.prototype.setEdge = function(value) {
  return jspb.Message.setWrapperField(this, 2, value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.LinkRequest} returns this
 */
proto.hyperspace.LinkRequest.prototype.clearEdge = function() {
  return this.setEdge(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.LinkRequest.prototype.hasEdge = function() {
  return jspb.Message.getField(this, 2) != null;
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.LinkBatchRequest.repeatedFields_ = [2];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.LinkBatchRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.LinkBatchRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.LinkBatchRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.LinkBatchRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    edgesList: jspb.Message.toObjectList(msg.getEdgesList(),
    proto.hyperspace.EdgeItem.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.LinkBatchRequest}
 */
proto.hyperspace.LinkBatchRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.LinkBatchRequest;
  return proto.hyperspace.LinkBatchRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.LinkBatchRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.LinkBatchRequest}
 */
proto.hyperspace.LinkBatchRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = new proto.hyperspace.EdgeItem;
      reader.readMessage(value,proto.hyperspace.EdgeItem.deserializeBinaryFromReader);
      msg.addEdges(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.LinkBatchRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.LinkBatchRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.LinkBatchRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.LinkBatchRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getEdgesList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      2,
      f,
      proto.hyperspace.EdgeItem.serializeBinaryToWriter
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.LinkBatchRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.LinkBatchRequest} returns this
 */
proto.hyperspace.LinkBatchRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * repeated EdgeItem edges = 2;
 * @return {!Array<!proto.hyperspace.EdgeItem>}
 */
proto.hyperspace.LinkBatchRequest.prototype.getEdgesList = function() {
  return /** @type{!Array<!proto.hyperspace.EdgeItem>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.EdgeItem, 2));
};


/**
 * @param {!Array<!proto.hyperspace.EdgeItem>} value
 * @return {!proto.hyperspace.LinkBatchRequest} returns this
*/
proto.hyperspace.LinkBatchRequest.prototype.setEdgesList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 2, value);
};


/**
 * @param {!proto.hyperspace.EdgeItem=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.EdgeItem}
 */
proto.hyperspace.LinkBatchRequest.prototype.addEdges = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 2, opt_value, proto.hyperspace.EdgeItem, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.LinkBatchRequest} returns this
 */
proto.hyperspace.LinkBatchRequest.prototype.clearEdgesList = function() {
  return this.setEdgesList([]);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.LinkBatchResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.LinkBatchResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.LinkBatchResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.LinkBatchResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    success: jspb.Message.getBooleanFieldWithDefault(msg, 1, false),
    edgesLinked: jspb.Message.getFieldWithDefault(msg, 2, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.LinkBatchResponse}
 */
proto.hyperspace.LinkBatchResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.LinkBatchResponse;
  return proto.hyperspace.LinkBatchResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.LinkBatchResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.LinkBatchResponse}
 */
proto.hyperspace.LinkBatchResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setSuccess(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setEdgesLinked(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.LinkBatchResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.LinkBatchResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.LinkBatchResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.LinkBatchResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getSuccess();
  if (f) {
    writer.writeBool(
      1,
      f
    );
  }
  f = message.getEdgesLinked();
  if (f !== 0) {
    writer.writeUint64(
      2,
      f
    );
  }
};


/**
 * optional bool success = 1;
 * @return {boolean}
 */
proto.hyperspace.LinkBatchResponse.prototype.getSuccess = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 1, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.LinkBatchResponse} returns this
 */
proto.hyperspace.LinkBatchResponse.prototype.setSuccess = function(value) {
  return jspb.Message.setProto3BooleanField(this, 1, value);
};


/**
 * optional uint64 edges_linked = 2;
 * @return {number}
 */
proto.hyperspace.LinkBatchResponse.prototype.getEdgesLinked = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.LinkBatchResponse} returns this
 */
proto.hyperspace.LinkBatchResponse.prototype.setEdgesLinked = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.UnlinkRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.UnlinkRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.UnlinkRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.UnlinkRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    sourceId: jspb.Message.getFieldWithDefault(msg, 2, 0),
    targetId: jspb.Message.getFieldWithDefault(msg, 3, 0),
    relation: jspb.Message.getFieldWithDefault(msg, 4, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.UnlinkRequest}
 */
proto.hyperspace.UnlinkRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.UnlinkRequest;
  return proto.hyperspace.UnlinkRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.UnlinkRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.UnlinkRequest}
 */
proto.hyperspace.UnlinkRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setSourceId(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setTargetId(value);
      break;
    case 4:
      var value = /** @type {string} */ (reader.readString());
      msg.setRelation(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.UnlinkRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.UnlinkRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.UnlinkRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.UnlinkRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getSourceId();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getTargetId();
  if (f !== 0) {
    writer.writeUint32(
      3,
      f
    );
  }
  f = message.getRelation();
  if (f.length > 0) {
    writer.writeString(
      4,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.UnlinkRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.UnlinkRequest} returns this
 */
proto.hyperspace.UnlinkRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint32 source_id = 2;
 * @return {number}
 */
proto.hyperspace.UnlinkRequest.prototype.getSourceId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.UnlinkRequest} returns this
 */
proto.hyperspace.UnlinkRequest.prototype.setSourceId = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional uint32 target_id = 3;
 * @return {number}
 */
proto.hyperspace.UnlinkRequest.prototype.getTargetId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.UnlinkRequest} returns this
 */
proto.hyperspace.UnlinkRequest.prototype.setTargetId = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};


/**
 * optional string relation = 4;
 * @return {string}
 */
proto.hyperspace.UnlinkRequest.prototype.getRelation = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 4, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.UnlinkRequest} returns this
 */
proto.hyperspace.UnlinkRequest.prototype.setRelation = function(value) {
  return jspb.Message.setProto3StringField(this, 4, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.MetadataInductionRuleProto.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.MetadataInductionRuleProto} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.MetadataInductionRuleProto.toObject = function(includeInstance, msg) {
  var f, obj = {
    field: jspb.Message.getFieldWithDefault(msg, 1, ""),
    ruleType: jspb.Message.getFieldWithDefault(msg, 2, ""),
    targetField: jspb.Message.getFieldWithDefault(msg, 3, ""),
    relation: jspb.Message.getFieldWithDefault(msg, 4, ""),
    weight: jspb.Message.getFloatingPointFieldWithDefault(msg, 5, 0.0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.MetadataInductionRuleProto}
 */
proto.hyperspace.MetadataInductionRuleProto.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.MetadataInductionRuleProto;
  return proto.hyperspace.MetadataInductionRuleProto.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.MetadataInductionRuleProto} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.MetadataInductionRuleProto}
 */
proto.hyperspace.MetadataInductionRuleProto.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setField(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setRuleType(value);
      break;
    case 3:
      var value = /** @type {string} */ (reader.readString());
      msg.setTargetField(value);
      break;
    case 4:
      var value = /** @type {string} */ (reader.readString());
      msg.setRelation(value);
      break;
    case 5:
      var value = /** @type {number} */ (reader.readFloat());
      msg.setWeight(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.MetadataInductionRuleProto.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.MetadataInductionRuleProto} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.MetadataInductionRuleProto.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getField();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getRuleType();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
  f = /** @type {string} */ (jspb.Message.getField(message, 3));
  if (f != null) {
    writer.writeString(
      3,
      f
    );
  }
  f = message.getRelation();
  if (f.length > 0) {
    writer.writeString(
      4,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 5));
  if (f != null) {
    writer.writeFloat(
      5,
      f
    );
  }
};


/**
 * optional string field = 1;
 * @return {string}
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.getField = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.MetadataInductionRuleProto} returns this
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.setField = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional string rule_type = 2;
 * @return {string}
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.getRuleType = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.MetadataInductionRuleProto} returns this
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.setRuleType = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};


/**
 * optional string target_field = 3;
 * @return {string}
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.getTargetField = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 3, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.MetadataInductionRuleProto} returns this
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.setTargetField = function(value) {
  return jspb.Message.setField(this, 3, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.MetadataInductionRuleProto} returns this
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.clearTargetField = function() {
  return jspb.Message.setField(this, 3, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.hasTargetField = function() {
  return jspb.Message.getField(this, 3) != null;
};


/**
 * optional string relation = 4;
 * @return {string}
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.getRelation = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 4, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.MetadataInductionRuleProto} returns this
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.setRelation = function(value) {
  return jspb.Message.setProto3StringField(this, 4, value);
};


/**
 * optional float weight = 5;
 * @return {number}
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.getWeight = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 5, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.MetadataInductionRuleProto} returns this
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.setWeight = function(value) {
  return jspb.Message.setField(this, 5, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.MetadataInductionRuleProto} returns this
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.clearWeight = function() {
  return jspb.Message.setField(this, 5, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.MetadataInductionRuleProto.prototype.hasWeight = function() {
  return jspb.Message.getField(this, 5) != null;
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.InduceEdgesRequest.repeatedFields_ = [2];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.InduceEdgesRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.InduceEdgesRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.InduceEdgesRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InduceEdgesRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    rulesList: jspb.Message.toObjectList(msg.getRulesList(),
    proto.hyperspace.MetadataInductionRuleProto.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.InduceEdgesRequest}
 */
proto.hyperspace.InduceEdgesRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.InduceEdgesRequest;
  return proto.hyperspace.InduceEdgesRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.InduceEdgesRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.InduceEdgesRequest}
 */
proto.hyperspace.InduceEdgesRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = new proto.hyperspace.MetadataInductionRuleProto;
      reader.readMessage(value,proto.hyperspace.MetadataInductionRuleProto.deserializeBinaryFromReader);
      msg.addRules(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.InduceEdgesRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.InduceEdgesRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.InduceEdgesRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InduceEdgesRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getRulesList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      2,
      f,
      proto.hyperspace.MetadataInductionRuleProto.serializeBinaryToWriter
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.InduceEdgesRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.InduceEdgesRequest} returns this
 */
proto.hyperspace.InduceEdgesRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * repeated MetadataInductionRuleProto rules = 2;
 * @return {!Array<!proto.hyperspace.MetadataInductionRuleProto>}
 */
proto.hyperspace.InduceEdgesRequest.prototype.getRulesList = function() {
  return /** @type{!Array<!proto.hyperspace.MetadataInductionRuleProto>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.MetadataInductionRuleProto, 2));
};


/**
 * @param {!Array<!proto.hyperspace.MetadataInductionRuleProto>} value
 * @return {!proto.hyperspace.InduceEdgesRequest} returns this
*/
proto.hyperspace.InduceEdgesRequest.prototype.setRulesList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 2, value);
};


/**
 * @param {!proto.hyperspace.MetadataInductionRuleProto=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.MetadataInductionRuleProto}
 */
proto.hyperspace.InduceEdgesRequest.prototype.addRules = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 2, opt_value, proto.hyperspace.MetadataInductionRuleProto, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.InduceEdgesRequest} returns this
 */
proto.hyperspace.InduceEdgesRequest.prototype.clearRulesList = function() {
  return this.setRulesList([]);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.InduceEdgesResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.InduceEdgesResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.InduceEdgesResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InduceEdgesResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    success: jspb.Message.getBooleanFieldWithDefault(msg, 1, false),
    edgesCreated: jspb.Message.getFieldWithDefault(msg, 2, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.InduceEdgesResponse}
 */
proto.hyperspace.InduceEdgesResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.InduceEdgesResponse;
  return proto.hyperspace.InduceEdgesResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.InduceEdgesResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.InduceEdgesResponse}
 */
proto.hyperspace.InduceEdgesResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setSuccess(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setEdgesCreated(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.InduceEdgesResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.InduceEdgesResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.InduceEdgesResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.InduceEdgesResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getSuccess();
  if (f) {
    writer.writeBool(
      1,
      f
    );
  }
  f = message.getEdgesCreated();
  if (f !== 0) {
    writer.writeUint64(
      2,
      f
    );
  }
};


/**
 * optional bool success = 1;
 * @return {boolean}
 */
proto.hyperspace.InduceEdgesResponse.prototype.getSuccess = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 1, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.InduceEdgesResponse} returns this
 */
proto.hyperspace.InduceEdgesResponse.prototype.setSuccess = function(value) {
  return jspb.Message.setProto3BooleanField(this, 1, value);
};


/**
 * optional uint64 edges_created = 2;
 * @return {number}
 */
proto.hyperspace.InduceEdgesResponse.prototype.getEdgesCreated = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.InduceEdgesResponse} returns this
 */
proto.hyperspace.InduceEdgesResponse.prototype.setEdgesCreated = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};



/**
 * Oneof group definitions for this message. Each group defines the field
 * numbers belonging to that group. When of these fields' value is set, all
 * other fields in the group are cleared. During deserialization, if multiple
 * fields are encountered for a group, only the last value seen will be kept.
 * @private {!Array<!Array<number>>}
 * @const
 */
proto.hyperspace.MetadataValue.oneofGroups_ = [[1,2,3,4]];

/**
 * @enum {number}
 */
proto.hyperspace.MetadataValue.KindCase = {
  KIND_NOT_SET: 0,
  STRING_VALUE: 1,
  INT_VALUE: 2,
  DOUBLE_VALUE: 3,
  BOOL_VALUE: 4
};

/**
 * @return {proto.hyperspace.MetadataValue.KindCase}
 */
proto.hyperspace.MetadataValue.prototype.getKindCase = function() {
  return /** @type {proto.hyperspace.MetadataValue.KindCase} */(jspb.Message.computeOneofCase(this, proto.hyperspace.MetadataValue.oneofGroups_[0]));
};



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.MetadataValue.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.MetadataValue.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.MetadataValue} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.MetadataValue.toObject = function(includeInstance, msg) {
  var f, obj = {
    stringValue: jspb.Message.getFieldWithDefault(msg, 1, ""),
    intValue: jspb.Message.getFieldWithDefault(msg, 2, 0),
    doubleValue: jspb.Message.getFloatingPointFieldWithDefault(msg, 3, 0.0),
    boolValue: jspb.Message.getBooleanFieldWithDefault(msg, 4, false)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.MetadataValue}
 */
proto.hyperspace.MetadataValue.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.MetadataValue;
  return proto.hyperspace.MetadataValue.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.MetadataValue} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.MetadataValue}
 */
proto.hyperspace.MetadataValue.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setStringValue(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readInt64());
      msg.setIntValue(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readDouble());
      msg.setDoubleValue(value);
      break;
    case 4:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setBoolValue(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.MetadataValue.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.MetadataValue.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.MetadataValue} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.MetadataValue.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = /** @type {string} */ (jspb.Message.getField(message, 1));
  if (f != null) {
    writer.writeString(
      1,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 2));
  if (f != null) {
    writer.writeInt64(
      2,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 3));
  if (f != null) {
    writer.writeDouble(
      3,
      f
    );
  }
  f = /** @type {boolean} */ (jspb.Message.getField(message, 4));
  if (f != null) {
    writer.writeBool(
      4,
      f
    );
  }
};


/**
 * optional string string_value = 1;
 * @return {string}
 */
proto.hyperspace.MetadataValue.prototype.getStringValue = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.MetadataValue} returns this
 */
proto.hyperspace.MetadataValue.prototype.setStringValue = function(value) {
  return jspb.Message.setOneofField(this, 1, proto.hyperspace.MetadataValue.oneofGroups_[0], value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.MetadataValue} returns this
 */
proto.hyperspace.MetadataValue.prototype.clearStringValue = function() {
  return jspb.Message.setOneofField(this, 1, proto.hyperspace.MetadataValue.oneofGroups_[0], undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.MetadataValue.prototype.hasStringValue = function() {
  return jspb.Message.getField(this, 1) != null;
};


/**
 * optional int64 int_value = 2;
 * @return {number}
 */
proto.hyperspace.MetadataValue.prototype.getIntValue = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.MetadataValue} returns this
 */
proto.hyperspace.MetadataValue.prototype.setIntValue = function(value) {
  return jspb.Message.setOneofField(this, 2, proto.hyperspace.MetadataValue.oneofGroups_[0], value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.MetadataValue} returns this
 */
proto.hyperspace.MetadataValue.prototype.clearIntValue = function() {
  return jspb.Message.setOneofField(this, 2, proto.hyperspace.MetadataValue.oneofGroups_[0], undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.MetadataValue.prototype.hasIntValue = function() {
  return jspb.Message.getField(this, 2) != null;
};


/**
 * optional double double_value = 3;
 * @return {number}
 */
proto.hyperspace.MetadataValue.prototype.getDoubleValue = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 3, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.MetadataValue} returns this
 */
proto.hyperspace.MetadataValue.prototype.setDoubleValue = function(value) {
  return jspb.Message.setOneofField(this, 3, proto.hyperspace.MetadataValue.oneofGroups_[0], value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.MetadataValue} returns this
 */
proto.hyperspace.MetadataValue.prototype.clearDoubleValue = function() {
  return jspb.Message.setOneofField(this, 3, proto.hyperspace.MetadataValue.oneofGroups_[0], undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.MetadataValue.prototype.hasDoubleValue = function() {
  return jspb.Message.getField(this, 3) != null;
};


/**
 * optional bool bool_value = 4;
 * @return {boolean}
 */
proto.hyperspace.MetadataValue.prototype.getBoolValue = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 4, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.MetadataValue} returns this
 */
proto.hyperspace.MetadataValue.prototype.setBoolValue = function(value) {
  return jspb.Message.setOneofField(this, 4, proto.hyperspace.MetadataValue.oneofGroups_[0], value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.MetadataValue} returns this
 */
proto.hyperspace.MetadataValue.prototype.clearBoolValue = function() {
  return jspb.Message.setOneofField(this, 4, proto.hyperspace.MetadataValue.oneofGroups_[0], undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.MetadataValue.prototype.hasBoolValue = function() {
  return jspb.Message.getField(this, 4) != null;
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.EventSubscriptionRequest.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.EventSubscriptionRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.EventSubscriptionRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.EventSubscriptionRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.EventSubscriptionRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    typesList: (f = jspb.Message.getRepeatedField(msg, 1)) == null ? undefined : f,
    collection: jspb.Message.getFieldWithDefault(msg, 2, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.EventSubscriptionRequest}
 */
proto.hyperspace.EventSubscriptionRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.EventSubscriptionRequest;
  return proto.hyperspace.EventSubscriptionRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.EventSubscriptionRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.EventSubscriptionRequest}
 */
proto.hyperspace.EventSubscriptionRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var values = /** @type {!Array<!proto.hyperspace.EventType>} */ (reader.isDelimited() ? reader.readPackedEnum() : [reader.readEnum()]);
      for (var i = 0; i < values.length; i++) {
        msg.addTypes(values[i]);
      }
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.EventSubscriptionRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.EventSubscriptionRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.EventSubscriptionRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.EventSubscriptionRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getTypesList();
  if (f.length > 0) {
    writer.writePackedEnum(
      1,
      f
    );
  }
  f = /** @type {string} */ (jspb.Message.getField(message, 2));
  if (f != null) {
    writer.writeString(
      2,
      f
    );
  }
};


/**
 * repeated EventType types = 1;
 * @return {!Array<!proto.hyperspace.EventType>}
 */
proto.hyperspace.EventSubscriptionRequest.prototype.getTypesList = function() {
  return /** @type {!Array<!proto.hyperspace.EventType>} */ (jspb.Message.getRepeatedField(this, 1));
};


/**
 * @param {!Array<!proto.hyperspace.EventType>} value
 * @return {!proto.hyperspace.EventSubscriptionRequest} returns this
 */
proto.hyperspace.EventSubscriptionRequest.prototype.setTypesList = function(value) {
  return jspb.Message.setField(this, 1, value || []);
};


/**
 * @param {!proto.hyperspace.EventType} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.EventSubscriptionRequest} returns this
 */
proto.hyperspace.EventSubscriptionRequest.prototype.addTypes = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 1, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.EventSubscriptionRequest} returns this
 */
proto.hyperspace.EventSubscriptionRequest.prototype.clearTypesList = function() {
  return this.setTypesList([]);
};


/**
 * optional string collection = 2;
 * @return {string}
 */
proto.hyperspace.EventSubscriptionRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.EventSubscriptionRequest} returns this
 */
proto.hyperspace.EventSubscriptionRequest.prototype.setCollection = function(value) {
  return jspb.Message.setField(this, 2, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.EventSubscriptionRequest} returns this
 */
proto.hyperspace.EventSubscriptionRequest.prototype.clearCollection = function() {
  return jspb.Message.setField(this, 2, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.EventSubscriptionRequest.prototype.hasCollection = function() {
  return jspb.Message.getField(this, 2) != null;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.VectorInsertedEvent.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.VectorInsertedEvent.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.VectorInsertedEvent} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VectorInsertedEvent.toObject = function(includeInstance, msg) {
  var f, obj = {
    id: jspb.Message.getFieldWithDefault(msg, 1, 0),
    collection: jspb.Message.getFieldWithDefault(msg, 2, ""),
    logicalClock: jspb.Message.getFieldWithDefault(msg, 3, 0),
    originNodeId: jspb.Message.getFieldWithDefault(msg, 4, ""),
    metadataMap: (f = msg.getMetadataMap()) ? f.toObject(includeInstance, undefined) : [],
    typedMetadataMap: (f = msg.getTypedMetadataMap()) ? f.toObject(includeInstance, proto.hyperspace.MetadataValue.toObject) : []
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.VectorInsertedEvent}
 */
proto.hyperspace.VectorInsertedEvent.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.VectorInsertedEvent;
  return proto.hyperspace.VectorInsertedEvent.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.VectorInsertedEvent} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.VectorInsertedEvent}
 */
proto.hyperspace.VectorInsertedEvent.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setLogicalClock(value);
      break;
    case 4:
      var value = /** @type {string} */ (reader.readString());
      msg.setOriginNodeId(value);
      break;
    case 5:
      var value = msg.getMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readString, null, "", "");
         });
      break;
    case 6:
      var value = msg.getTypedMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readMessage, proto.hyperspace.MetadataValue.deserializeBinaryFromReader, "", new proto.hyperspace.MetadataValue());
         });
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.VectorInsertedEvent.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.VectorInsertedEvent.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.VectorInsertedEvent} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VectorInsertedEvent.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      1,
      f
    );
  }
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
  f = message.getLogicalClock();
  if (f !== 0) {
    writer.writeUint64(
      3,
      f
    );
  }
  f = message.getOriginNodeId();
  if (f.length > 0) {
    writer.writeString(
      4,
      f
    );
  }
  f = message.getMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(5, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeString);
  }
  f = message.getTypedMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(6, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeMessage, proto.hyperspace.MetadataValue.serializeBinaryToWriter);
  }
};


/**
 * optional uint32 id = 1;
 * @return {number}
 */
proto.hyperspace.VectorInsertedEvent.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.VectorInsertedEvent} returns this
 */
proto.hyperspace.VectorInsertedEvent.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};


/**
 * optional string collection = 2;
 * @return {string}
 */
proto.hyperspace.VectorInsertedEvent.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.VectorInsertedEvent} returns this
 */
proto.hyperspace.VectorInsertedEvent.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};


/**
 * optional uint64 logical_clock = 3;
 * @return {number}
 */
proto.hyperspace.VectorInsertedEvent.prototype.getLogicalClock = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.VectorInsertedEvent} returns this
 */
proto.hyperspace.VectorInsertedEvent.prototype.setLogicalClock = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};


/**
 * optional string origin_node_id = 4;
 * @return {string}
 */
proto.hyperspace.VectorInsertedEvent.prototype.getOriginNodeId = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 4, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.VectorInsertedEvent} returns this
 */
proto.hyperspace.VectorInsertedEvent.prototype.setOriginNodeId = function(value) {
  return jspb.Message.setProto3StringField(this, 4, value);
};


/**
 * map<string, string> metadata = 5;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,string>}
 */
proto.hyperspace.VectorInsertedEvent.prototype.getMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,string>} */ (
      jspb.Message.getMapField(this, 5, opt_noLazyCreate,
      null));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.VectorInsertedEvent} returns this
 */
proto.hyperspace.VectorInsertedEvent.prototype.clearMetadataMap = function() {
  this.getMetadataMap().clear();
  return this;};


/**
 * map<string, MetadataValue> typed_metadata = 6;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,!proto.hyperspace.MetadataValue>}
 */
proto.hyperspace.VectorInsertedEvent.prototype.getTypedMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,!proto.hyperspace.MetadataValue>} */ (
      jspb.Message.getMapField(this, 6, opt_noLazyCreate,
      proto.hyperspace.MetadataValue));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.VectorInsertedEvent} returns this
 */
proto.hyperspace.VectorInsertedEvent.prototype.clearTypedMetadataMap = function() {
  this.getTypedMetadataMap().clear();
  return this;};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.TrajectoryStepEvent.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.TrajectoryStepEvent.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.TrajectoryStepEvent} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.TrajectoryStepEvent.toObject = function(includeInstance, msg) {
  var f, obj = {
    id: jspb.Message.getFieldWithDefault(msg, 1, 0),
    collection: jspb.Message.getFieldWithDefault(msg, 2, ""),
    x: jspb.Message.getFloatingPointFieldWithDefault(msg, 3, 0.0),
    y: jspb.Message.getFloatingPointFieldWithDefault(msg, 4, 0.0),
    metadataMap: (f = msg.getMetadataMap()) ? f.toObject(includeInstance, undefined) : []
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.TrajectoryStepEvent}
 */
proto.hyperspace.TrajectoryStepEvent.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.TrajectoryStepEvent;
  return proto.hyperspace.TrajectoryStepEvent.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.TrajectoryStepEvent} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.TrajectoryStepEvent}
 */
proto.hyperspace.TrajectoryStepEvent.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readFloat());
      msg.setX(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readFloat());
      msg.setY(value);
      break;
    case 5:
      var value = msg.getMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readString, null, "", "");
         });
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.TrajectoryStepEvent.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.TrajectoryStepEvent.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.TrajectoryStepEvent} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.TrajectoryStepEvent.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      1,
      f
    );
  }
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
  f = message.getX();
  if (f !== 0.0) {
    writer.writeFloat(
      3,
      f
    );
  }
  f = message.getY();
  if (f !== 0.0) {
    writer.writeFloat(
      4,
      f
    );
  }
  f = message.getMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(5, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeString);
  }
};


/**
 * optional uint32 id = 1;
 * @return {number}
 */
proto.hyperspace.TrajectoryStepEvent.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.TrajectoryStepEvent} returns this
 */
proto.hyperspace.TrajectoryStepEvent.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};


/**
 * optional string collection = 2;
 * @return {string}
 */
proto.hyperspace.TrajectoryStepEvent.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.TrajectoryStepEvent} returns this
 */
proto.hyperspace.TrajectoryStepEvent.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};


/**
 * optional float x = 3;
 * @return {number}
 */
proto.hyperspace.TrajectoryStepEvent.prototype.getX = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 3, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.TrajectoryStepEvent} returns this
 */
proto.hyperspace.TrajectoryStepEvent.prototype.setX = function(value) {
  return jspb.Message.setProto3FloatField(this, 3, value);
};


/**
 * optional float y = 4;
 * @return {number}
 */
proto.hyperspace.TrajectoryStepEvent.prototype.getY = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 4, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.TrajectoryStepEvent} returns this
 */
proto.hyperspace.TrajectoryStepEvent.prototype.setY = function(value) {
  return jspb.Message.setProto3FloatField(this, 4, value);
};


/**
 * map<string, string> metadata = 5;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,string>}
 */
proto.hyperspace.TrajectoryStepEvent.prototype.getMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,string>} */ (
      jspb.Message.getMapField(this, 5, opt_noLazyCreate,
      null));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.TrajectoryStepEvent} returns this
 */
proto.hyperspace.TrajectoryStepEvent.prototype.clearMetadataMap = function() {
  this.getMetadataMap().clear();
  return this;};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.VectorDeletedEvent.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.VectorDeletedEvent.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.VectorDeletedEvent} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VectorDeletedEvent.toObject = function(includeInstance, msg) {
  var f, obj = {
    id: jspb.Message.getFieldWithDefault(msg, 1, 0),
    collection: jspb.Message.getFieldWithDefault(msg, 2, ""),
    logicalClock: jspb.Message.getFieldWithDefault(msg, 3, 0),
    originNodeId: jspb.Message.getFieldWithDefault(msg, 4, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.VectorDeletedEvent}
 */
proto.hyperspace.VectorDeletedEvent.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.VectorDeletedEvent;
  return proto.hyperspace.VectorDeletedEvent.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.VectorDeletedEvent} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.VectorDeletedEvent}
 */
proto.hyperspace.VectorDeletedEvent.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setLogicalClock(value);
      break;
    case 4:
      var value = /** @type {string} */ (reader.readString());
      msg.setOriginNodeId(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.VectorDeletedEvent.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.VectorDeletedEvent.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.VectorDeletedEvent} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VectorDeletedEvent.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      1,
      f
    );
  }
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
  f = message.getLogicalClock();
  if (f !== 0) {
    writer.writeUint64(
      3,
      f
    );
  }
  f = message.getOriginNodeId();
  if (f.length > 0) {
    writer.writeString(
      4,
      f
    );
  }
};


/**
 * optional uint32 id = 1;
 * @return {number}
 */
proto.hyperspace.VectorDeletedEvent.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.VectorDeletedEvent} returns this
 */
proto.hyperspace.VectorDeletedEvent.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};


/**
 * optional string collection = 2;
 * @return {string}
 */
proto.hyperspace.VectorDeletedEvent.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.VectorDeletedEvent} returns this
 */
proto.hyperspace.VectorDeletedEvent.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};


/**
 * optional uint64 logical_clock = 3;
 * @return {number}
 */
proto.hyperspace.VectorDeletedEvent.prototype.getLogicalClock = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.VectorDeletedEvent} returns this
 */
proto.hyperspace.VectorDeletedEvent.prototype.setLogicalClock = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};


/**
 * optional string origin_node_id = 4;
 * @return {string}
 */
proto.hyperspace.VectorDeletedEvent.prototype.getOriginNodeId = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 4, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.VectorDeletedEvent} returns this
 */
proto.hyperspace.VectorDeletedEvent.prototype.setOriginNodeId = function(value) {
  return jspb.Message.setProto3StringField(this, 4, value);
};



/**
 * Oneof group definitions for this message. Each group defines the field
 * numbers belonging to that group. When of these fields' value is set, all
 * other fields in the group are cleared. During deserialization, if multiple
 * fields are encountered for a group, only the last value seen will be kept.
 * @private {!Array<!Array<number>>}
 * @const
 */
proto.hyperspace.EventMessage.oneofGroups_ = [[2,3,4]];

/**
 * @enum {number}
 */
proto.hyperspace.EventMessage.PayloadCase = {
  PAYLOAD_NOT_SET: 0,
  VECTOR_INSERTED: 2,
  VECTOR_DELETED: 3,
  TRAJECTORY_STEP: 4
};

/**
 * @return {proto.hyperspace.EventMessage.PayloadCase}
 */
proto.hyperspace.EventMessage.prototype.getPayloadCase = function() {
  return /** @type {proto.hyperspace.EventMessage.PayloadCase} */(jspb.Message.computeOneofCase(this, proto.hyperspace.EventMessage.oneofGroups_[0]));
};



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.EventMessage.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.EventMessage.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.EventMessage} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.EventMessage.toObject = function(includeInstance, msg) {
  var f, obj = {
    type: jspb.Message.getFieldWithDefault(msg, 1, 0),
    vectorInserted: (f = msg.getVectorInserted()) && proto.hyperspace.VectorInsertedEvent.toObject(includeInstance, f),
    vectorDeleted: (f = msg.getVectorDeleted()) && proto.hyperspace.VectorDeletedEvent.toObject(includeInstance, f),
    trajectoryStep: (f = msg.getTrajectoryStep()) && proto.hyperspace.TrajectoryStepEvent.toObject(includeInstance, f)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.EventMessage}
 */
proto.hyperspace.EventMessage.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.EventMessage;
  return proto.hyperspace.EventMessage.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.EventMessage} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.EventMessage}
 */
proto.hyperspace.EventMessage.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {!proto.hyperspace.EventType} */ (reader.readEnum());
      msg.setType(value);
      break;
    case 2:
      var value = new proto.hyperspace.VectorInsertedEvent;
      reader.readMessage(value,proto.hyperspace.VectorInsertedEvent.deserializeBinaryFromReader);
      msg.setVectorInserted(value);
      break;
    case 3:
      var value = new proto.hyperspace.VectorDeletedEvent;
      reader.readMessage(value,proto.hyperspace.VectorDeletedEvent.deserializeBinaryFromReader);
      msg.setVectorDeleted(value);
      break;
    case 4:
      var value = new proto.hyperspace.TrajectoryStepEvent;
      reader.readMessage(value,proto.hyperspace.TrajectoryStepEvent.deserializeBinaryFromReader);
      msg.setTrajectoryStep(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.EventMessage.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.EventMessage.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.EventMessage} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.EventMessage.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getType();
  if (f !== 0.0) {
    writer.writeEnum(
      1,
      f
    );
  }
  f = message.getVectorInserted();
  if (f != null) {
    writer.writeMessage(
      2,
      f,
      proto.hyperspace.VectorInsertedEvent.serializeBinaryToWriter
    );
  }
  f = message.getVectorDeleted();
  if (f != null) {
    writer.writeMessage(
      3,
      f,
      proto.hyperspace.VectorDeletedEvent.serializeBinaryToWriter
    );
  }
  f = message.getTrajectoryStep();
  if (f != null) {
    writer.writeMessage(
      4,
      f,
      proto.hyperspace.TrajectoryStepEvent.serializeBinaryToWriter
    );
  }
};


/**
 * optional EventType type = 1;
 * @return {!proto.hyperspace.EventType}
 */
proto.hyperspace.EventMessage.prototype.getType = function() {
  return /** @type {!proto.hyperspace.EventType} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {!proto.hyperspace.EventType} value
 * @return {!proto.hyperspace.EventMessage} returns this
 */
proto.hyperspace.EventMessage.prototype.setType = function(value) {
  return jspb.Message.setProto3EnumField(this, 1, value);
};


/**
 * optional VectorInsertedEvent vector_inserted = 2;
 * @return {?proto.hyperspace.VectorInsertedEvent}
 */
proto.hyperspace.EventMessage.prototype.getVectorInserted = function() {
  return /** @type{?proto.hyperspace.VectorInsertedEvent} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.VectorInsertedEvent, 2));
};


/**
 * @param {?proto.hyperspace.VectorInsertedEvent|undefined} value
 * @return {!proto.hyperspace.EventMessage} returns this
*/
proto.hyperspace.EventMessage.prototype.setVectorInserted = function(value) {
  return jspb.Message.setOneofWrapperField(this, 2, proto.hyperspace.EventMessage.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.EventMessage} returns this
 */
proto.hyperspace.EventMessage.prototype.clearVectorInserted = function() {
  return this.setVectorInserted(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.EventMessage.prototype.hasVectorInserted = function() {
  return jspb.Message.getField(this, 2) != null;
};


/**
 * optional VectorDeletedEvent vector_deleted = 3;
 * @return {?proto.hyperspace.VectorDeletedEvent}
 */
proto.hyperspace.EventMessage.prototype.getVectorDeleted = function() {
  return /** @type{?proto.hyperspace.VectorDeletedEvent} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.VectorDeletedEvent, 3));
};


/**
 * @param {?proto.hyperspace.VectorDeletedEvent|undefined} value
 * @return {!proto.hyperspace.EventMessage} returns this
*/
proto.hyperspace.EventMessage.prototype.setVectorDeleted = function(value) {
  return jspb.Message.setOneofWrapperField(this, 3, proto.hyperspace.EventMessage.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.EventMessage} returns this
 */
proto.hyperspace.EventMessage.prototype.clearVectorDeleted = function() {
  return this.setVectorDeleted(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.EventMessage.prototype.hasVectorDeleted = function() {
  return jspb.Message.getField(this, 3) != null;
};


/**
 * optional TrajectoryStepEvent trajectory_step = 4;
 * @return {?proto.hyperspace.TrajectoryStepEvent}
 */
proto.hyperspace.EventMessage.prototype.getTrajectoryStep = function() {
  return /** @type{?proto.hyperspace.TrajectoryStepEvent} */ (
    jspb.Message.getWrapperField(this, proto.hyperspace.TrajectoryStepEvent, 4));
};


/**
 * @param {?proto.hyperspace.TrajectoryStepEvent|undefined} value
 * @return {!proto.hyperspace.EventMessage} returns this
*/
proto.hyperspace.EventMessage.prototype.setTrajectoryStep = function(value) {
  return jspb.Message.setOneofWrapperField(this, 4, proto.hyperspace.EventMessage.oneofGroups_[0], value);
};


/**
 * Clears the message field making it undefined.
 * @return {!proto.hyperspace.EventMessage} returns this
 */
proto.hyperspace.EventMessage.prototype.clearTrajectoryStep = function() {
  return this.setTrajectoryStep(undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.EventMessage.prototype.hasTrajectoryStep = function() {
  return jspb.Message.getField(this, 4) != null;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.Empty.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.Empty.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.Empty} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.Empty.toObject = function(includeInstance, msg) {
  var f, obj = {

  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.Empty}
 */
proto.hyperspace.Empty.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.Empty;
  return proto.hyperspace.Empty.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.Empty} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.Empty}
 */
proto.hyperspace.Empty.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.Empty.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.Empty.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.Empty} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.Empty.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.StatusResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.StatusResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.StatusResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.StatusResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    status: jspb.Message.getFieldWithDefault(msg, 1, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.StatusResponse}
 */
proto.hyperspace.StatusResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.StatusResponse;
  return proto.hyperspace.StatusResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.StatusResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.StatusResponse}
 */
proto.hyperspace.StatusResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setStatus(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.StatusResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.StatusResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.StatusResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.StatusResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getStatus();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
};


/**
 * optional string status = 1;
 * @return {string}
 */
proto.hyperspace.StatusResponse.prototype.getStatus = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.StatusResponse} returns this
 */
proto.hyperspace.StatusResponse.prototype.setStatus = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.MonitorRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.MonitorRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.MonitorRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.MonitorRequest.toObject = function(includeInstance, msg) {
  var f, obj = {

  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.MonitorRequest}
 */
proto.hyperspace.MonitorRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.MonitorRequest;
  return proto.hyperspace.MonitorRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.MonitorRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.MonitorRequest}
 */
proto.hyperspace.MonitorRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.MonitorRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.MonitorRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.MonitorRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.MonitorRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.SystemStats.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.SystemStats.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.SystemStats} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SystemStats.toObject = function(includeInstance, msg) {
  var f, obj = {
    totalCollections: jspb.Message.getFieldWithDefault(msg, 1, 0),
    totalVectors: jspb.Message.getFieldWithDefault(msg, 2, 0),
    totalMemoryMb: jspb.Message.getFloatingPointFieldWithDefault(msg, 3, 0.0),
    qps: jspb.Message.getFloatingPointFieldWithDefault(msg, 4, 0.0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.SystemStats}
 */
proto.hyperspace.SystemStats.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.SystemStats;
  return proto.hyperspace.SystemStats.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.SystemStats} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.SystemStats}
 */
proto.hyperspace.SystemStats.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setTotalCollections(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setTotalVectors(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readDouble());
      msg.setTotalMemoryMb(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readDouble());
      msg.setQps(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.SystemStats.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.SystemStats.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.SystemStats} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SystemStats.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getTotalCollections();
  if (f !== 0) {
    writer.writeUint64(
      1,
      f
    );
  }
  f = message.getTotalVectors();
  if (f !== 0) {
    writer.writeUint64(
      2,
      f
    );
  }
  f = message.getTotalMemoryMb();
  if (f !== 0.0) {
    writer.writeDouble(
      3,
      f
    );
  }
  f = message.getQps();
  if (f !== 0.0) {
    writer.writeDouble(
      4,
      f
    );
  }
};


/**
 * optional uint64 total_collections = 1;
 * @return {number}
 */
proto.hyperspace.SystemStats.prototype.getTotalCollections = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SystemStats} returns this
 */
proto.hyperspace.SystemStats.prototype.setTotalCollections = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};


/**
 * optional uint64 total_vectors = 2;
 * @return {number}
 */
proto.hyperspace.SystemStats.prototype.getTotalVectors = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SystemStats} returns this
 */
proto.hyperspace.SystemStats.prototype.setTotalVectors = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional double total_memory_mb = 3;
 * @return {number}
 */
proto.hyperspace.SystemStats.prototype.getTotalMemoryMb = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 3, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SystemStats} returns this
 */
proto.hyperspace.SystemStats.prototype.setTotalMemoryMb = function(value) {
  return jspb.Message.setProto3FloatField(this, 3, value);
};


/**
 * optional double qps = 4;
 * @return {number}
 */
proto.hyperspace.SystemStats.prototype.getQps = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 4, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SystemStats} returns this
 */
proto.hyperspace.SystemStats.prototype.setQps = function(value) {
  return jspb.Message.setProto3FloatField(this, 4, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.DigestRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.DigestRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.DigestRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DigestRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.DigestRequest}
 */
proto.hyperspace.DigestRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.DigestRequest;
  return proto.hyperspace.DigestRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.DigestRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.DigestRequest}
 */
proto.hyperspace.DigestRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.DigestRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.DigestRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.DigestRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DigestRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.DigestRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.DigestRequest} returns this
 */
proto.hyperspace.DigestRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.DigestResponse.repeatedFields_ = [3];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.DigestResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.DigestResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.DigestResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DigestResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    logicalClock: jspb.Message.getFieldWithDefault(msg, 1, 0),
    stateHash: jspb.Message.getFieldWithDefault(msg, 2, 0),
    bucketsList: (f = jspb.Message.getRepeatedField(msg, 3)) == null ? undefined : f,
    count: jspb.Message.getFieldWithDefault(msg, 4, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.DigestResponse}
 */
proto.hyperspace.DigestResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.DigestResponse;
  return proto.hyperspace.DigestResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.DigestResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.DigestResponse}
 */
proto.hyperspace.DigestResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setLogicalClock(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setStateHash(value);
      break;
    case 3:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedUint64() : [reader.readUint64()]);
      for (var i = 0; i < values.length; i++) {
        msg.addBuckets(values[i]);
      }
      break;
    case 4:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setCount(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.DigestResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.DigestResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.DigestResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DigestResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getLogicalClock();
  if (f !== 0) {
    writer.writeUint64(
      1,
      f
    );
  }
  f = message.getStateHash();
  if (f !== 0) {
    writer.writeUint64(
      2,
      f
    );
  }
  f = message.getBucketsList();
  if (f.length > 0) {
    writer.writePackedUint64(
      3,
      f
    );
  }
  f = message.getCount();
  if (f !== 0) {
    writer.writeUint64(
      4,
      f
    );
  }
};


/**
 * optional uint64 logical_clock = 1;
 * @return {number}
 */
proto.hyperspace.DigestResponse.prototype.getLogicalClock = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.DigestResponse} returns this
 */
proto.hyperspace.DigestResponse.prototype.setLogicalClock = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};


/**
 * optional uint64 state_hash = 2;
 * @return {number}
 */
proto.hyperspace.DigestResponse.prototype.getStateHash = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.DigestResponse} returns this
 */
proto.hyperspace.DigestResponse.prototype.setStateHash = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * repeated uint64 buckets = 3;
 * @return {!Array<number>}
 */
proto.hyperspace.DigestResponse.prototype.getBucketsList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedField(this, 3));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.DigestResponse} returns this
 */
proto.hyperspace.DigestResponse.prototype.setBucketsList = function(value) {
  return jspb.Message.setField(this, 3, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.DigestResponse} returns this
 */
proto.hyperspace.DigestResponse.prototype.addBuckets = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 3, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.DigestResponse} returns this
 */
proto.hyperspace.DigestResponse.prototype.clearBucketsList = function() {
  return this.setBucketsList([]);
};


/**
 * optional uint64 count = 4;
 * @return {number}
 */
proto.hyperspace.DigestResponse.prototype.getCount = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 4, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.DigestResponse} returns this
 */
proto.hyperspace.DigestResponse.prototype.setCount = function(value) {
  return jspb.Message.setProto3IntField(this, 4, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.SyncHandshakeRequest.repeatedFields_ = [2];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.SyncHandshakeRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.SyncHandshakeRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.SyncHandshakeRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SyncHandshakeRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    clientBucketsList: (f = jspb.Message.getRepeatedField(msg, 2)) == null ? undefined : f,
    clientLogicalClock: jspb.Message.getFieldWithDefault(msg, 3, 0),
    clientCount: jspb.Message.getFieldWithDefault(msg, 4, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.SyncHandshakeRequest}
 */
proto.hyperspace.SyncHandshakeRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.SyncHandshakeRequest;
  return proto.hyperspace.SyncHandshakeRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.SyncHandshakeRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.SyncHandshakeRequest}
 */
proto.hyperspace.SyncHandshakeRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedUint64() : [reader.readUint64()]);
      for (var i = 0; i < values.length; i++) {
        msg.addClientBuckets(values[i]);
      }
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setClientLogicalClock(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setClientCount(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.SyncHandshakeRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.SyncHandshakeRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.SyncHandshakeRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SyncHandshakeRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getClientBucketsList();
  if (f.length > 0) {
    writer.writePackedUint64(
      2,
      f
    );
  }
  f = message.getClientLogicalClock();
  if (f !== 0) {
    writer.writeUint64(
      3,
      f
    );
  }
  f = message.getClientCount();
  if (f !== 0) {
    writer.writeUint64(
      4,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.SyncHandshakeRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.SyncHandshakeRequest} returns this
 */
proto.hyperspace.SyncHandshakeRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * repeated uint64 client_buckets = 2;
 * @return {!Array<number>}
 */
proto.hyperspace.SyncHandshakeRequest.prototype.getClientBucketsList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedField(this, 2));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.SyncHandshakeRequest} returns this
 */
proto.hyperspace.SyncHandshakeRequest.prototype.setClientBucketsList = function(value) {
  return jspb.Message.setField(this, 2, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.SyncHandshakeRequest} returns this
 */
proto.hyperspace.SyncHandshakeRequest.prototype.addClientBuckets = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 2, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.SyncHandshakeRequest} returns this
 */
proto.hyperspace.SyncHandshakeRequest.prototype.clearClientBucketsList = function() {
  return this.setClientBucketsList([]);
};


/**
 * optional uint64 client_logical_clock = 3;
 * @return {number}
 */
proto.hyperspace.SyncHandshakeRequest.prototype.getClientLogicalClock = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SyncHandshakeRequest} returns this
 */
proto.hyperspace.SyncHandshakeRequest.prototype.setClientLogicalClock = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};


/**
 * optional uint64 client_count = 4;
 * @return {number}
 */
proto.hyperspace.SyncHandshakeRequest.prototype.getClientCount = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 4, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SyncHandshakeRequest} returns this
 */
proto.hyperspace.SyncHandshakeRequest.prototype.setClientCount = function(value) {
  return jspb.Message.setProto3IntField(this, 4, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.DiffBucket.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.DiffBucket.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.DiffBucket} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DiffBucket.toObject = function(includeInstance, msg) {
  var f, obj = {
    bucketIndex: jspb.Message.getFieldWithDefault(msg, 1, 0),
    serverHash: jspb.Message.getFieldWithDefault(msg, 2, 0),
    clientHash: jspb.Message.getFieldWithDefault(msg, 3, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.DiffBucket}
 */
proto.hyperspace.DiffBucket.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.DiffBucket;
  return proto.hyperspace.DiffBucket.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.DiffBucket} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.DiffBucket}
 */
proto.hyperspace.DiffBucket.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setBucketIndex(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setServerHash(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setClientHash(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.DiffBucket.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.DiffBucket.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.DiffBucket} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.DiffBucket.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getBucketIndex();
  if (f !== 0) {
    writer.writeUint32(
      1,
      f
    );
  }
  f = message.getServerHash();
  if (f !== 0) {
    writer.writeUint64(
      2,
      f
    );
  }
  f = message.getClientHash();
  if (f !== 0) {
    writer.writeUint64(
      3,
      f
    );
  }
};


/**
 * optional uint32 bucket_index = 1;
 * @return {number}
 */
proto.hyperspace.DiffBucket.prototype.getBucketIndex = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.DiffBucket} returns this
 */
proto.hyperspace.DiffBucket.prototype.setBucketIndex = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};


/**
 * optional uint64 server_hash = 2;
 * @return {number}
 */
proto.hyperspace.DiffBucket.prototype.getServerHash = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.DiffBucket} returns this
 */
proto.hyperspace.DiffBucket.prototype.setServerHash = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional uint64 client_hash = 3;
 * @return {number}
 */
proto.hyperspace.DiffBucket.prototype.getClientHash = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.DiffBucket} returns this
 */
proto.hyperspace.DiffBucket.prototype.setClientHash = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.SyncHandshakeResponse.repeatedFields_ = [1];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.SyncHandshakeResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.SyncHandshakeResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.SyncHandshakeResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SyncHandshakeResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    diffBucketsList: jspb.Message.toObjectList(msg.getDiffBucketsList(),
    proto.hyperspace.DiffBucket.toObject, includeInstance),
    serverLogicalClock: jspb.Message.getFieldWithDefault(msg, 2, 0),
    serverCount: jspb.Message.getFieldWithDefault(msg, 3, 0),
    inSync: jspb.Message.getBooleanFieldWithDefault(msg, 4, false)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.SyncHandshakeResponse}
 */
proto.hyperspace.SyncHandshakeResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.SyncHandshakeResponse;
  return proto.hyperspace.SyncHandshakeResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.SyncHandshakeResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.SyncHandshakeResponse}
 */
proto.hyperspace.SyncHandshakeResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = new proto.hyperspace.DiffBucket;
      reader.readMessage(value,proto.hyperspace.DiffBucket.deserializeBinaryFromReader);
      msg.addDiffBuckets(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setServerLogicalClock(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint64());
      msg.setServerCount(value);
      break;
    case 4:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setInSync(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.SyncHandshakeResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.SyncHandshakeResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.SyncHandshakeResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SyncHandshakeResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getDiffBucketsList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      1,
      f,
      proto.hyperspace.DiffBucket.serializeBinaryToWriter
    );
  }
  f = message.getServerLogicalClock();
  if (f !== 0) {
    writer.writeUint64(
      2,
      f
    );
  }
  f = message.getServerCount();
  if (f !== 0) {
    writer.writeUint64(
      3,
      f
    );
  }
  f = message.getInSync();
  if (f) {
    writer.writeBool(
      4,
      f
    );
  }
};


/**
 * repeated DiffBucket diff_buckets = 1;
 * @return {!Array<!proto.hyperspace.DiffBucket>}
 */
proto.hyperspace.SyncHandshakeResponse.prototype.getDiffBucketsList = function() {
  return /** @type{!Array<!proto.hyperspace.DiffBucket>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.DiffBucket, 1));
};


/**
 * @param {!Array<!proto.hyperspace.DiffBucket>} value
 * @return {!proto.hyperspace.SyncHandshakeResponse} returns this
*/
proto.hyperspace.SyncHandshakeResponse.prototype.setDiffBucketsList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 1, value);
};


/**
 * @param {!proto.hyperspace.DiffBucket=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.DiffBucket}
 */
proto.hyperspace.SyncHandshakeResponse.prototype.addDiffBuckets = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 1, opt_value, proto.hyperspace.DiffBucket, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.SyncHandshakeResponse} returns this
 */
proto.hyperspace.SyncHandshakeResponse.prototype.clearDiffBucketsList = function() {
  return this.setDiffBucketsList([]);
};


/**
 * optional uint64 server_logical_clock = 2;
 * @return {number}
 */
proto.hyperspace.SyncHandshakeResponse.prototype.getServerLogicalClock = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SyncHandshakeResponse} returns this
 */
proto.hyperspace.SyncHandshakeResponse.prototype.setServerLogicalClock = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional uint64 server_count = 3;
 * @return {number}
 */
proto.hyperspace.SyncHandshakeResponse.prototype.getServerCount = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SyncHandshakeResponse} returns this
 */
proto.hyperspace.SyncHandshakeResponse.prototype.setServerCount = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};


/**
 * optional bool in_sync = 4;
 * @return {boolean}
 */
proto.hyperspace.SyncHandshakeResponse.prototype.getInSync = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 4, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.SyncHandshakeResponse} returns this
 */
proto.hyperspace.SyncHandshakeResponse.prototype.setInSync = function(value) {
  return jspb.Message.setProto3BooleanField(this, 4, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.SyncPullRequest.repeatedFields_ = [2];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.SyncPullRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.SyncPullRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.SyncPullRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SyncPullRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    bucketIndicesList: (f = jspb.Message.getRepeatedField(msg, 2)) == null ? undefined : f
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.SyncPullRequest}
 */
proto.hyperspace.SyncPullRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.SyncPullRequest;
  return proto.hyperspace.SyncPullRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.SyncPullRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.SyncPullRequest}
 */
proto.hyperspace.SyncPullRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedUint32() : [reader.readUint32()]);
      for (var i = 0; i < values.length; i++) {
        msg.addBucketIndices(values[i]);
      }
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.SyncPullRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.SyncPullRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.SyncPullRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SyncPullRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getBucketIndicesList();
  if (f.length > 0) {
    writer.writePackedUint32(
      2,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.SyncPullRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.SyncPullRequest} returns this
 */
proto.hyperspace.SyncPullRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * repeated uint32 bucket_indices = 2;
 * @return {!Array<number>}
 */
proto.hyperspace.SyncPullRequest.prototype.getBucketIndicesList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedField(this, 2));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.SyncPullRequest} returns this
 */
proto.hyperspace.SyncPullRequest.prototype.setBucketIndicesList = function(value) {
  return jspb.Message.setField(this, 2, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.SyncPullRequest} returns this
 */
proto.hyperspace.SyncPullRequest.prototype.addBucketIndices = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 2, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.SyncPullRequest} returns this
 */
proto.hyperspace.SyncPullRequest.prototype.clearBucketIndicesList = function() {
  return this.setBucketIndicesList([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.SyncVectorData.repeatedFields_ = [3];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.SyncVectorData.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.SyncVectorData.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.SyncVectorData} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SyncVectorData.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    id: jspb.Message.getFieldWithDefault(msg, 2, 0),
    vectorList: (f = jspb.Message.getRepeatedFloatingPointField(msg, 3)) == null ? undefined : f,
    metadataMap: (f = msg.getMetadataMap()) ? f.toObject(includeInstance, undefined) : [],
    bucketIndex: jspb.Message.getFieldWithDefault(msg, 5, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.SyncVectorData}
 */
proto.hyperspace.SyncVectorData.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.SyncVectorData;
  return proto.hyperspace.SyncVectorData.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.SyncVectorData} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.SyncVectorData}
 */
proto.hyperspace.SyncVectorData.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setId(value);
      break;
    case 3:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedDouble() : [reader.readDouble()]);
      for (var i = 0; i < values.length; i++) {
        msg.addVector(values[i]);
      }
      break;
    case 4:
      var value = msg.getMetadataMap();
      reader.readMessage(value, function(message, reader) {
        jspb.Map.deserializeBinary(message, reader, jspb.BinaryReader.prototype.readString, jspb.BinaryReader.prototype.readString, null, "", "");
         });
      break;
    case 5:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setBucketIndex(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.SyncVectorData.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.SyncVectorData.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.SyncVectorData} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SyncVectorData.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getId();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getVectorList();
  if (f.length > 0) {
    writer.writePackedDouble(
      3,
      f
    );
  }
  f = message.getMetadataMap(true);
  if (f && f.getLength() > 0) {
    f.serializeBinary(4, writer, jspb.BinaryWriter.prototype.writeString, jspb.BinaryWriter.prototype.writeString);
  }
  f = message.getBucketIndex();
  if (f !== 0) {
    writer.writeUint32(
      5,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.SyncVectorData.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.SyncVectorData} returns this
 */
proto.hyperspace.SyncVectorData.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional uint32 id = 2;
 * @return {number}
 */
proto.hyperspace.SyncVectorData.prototype.getId = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SyncVectorData} returns this
 */
proto.hyperspace.SyncVectorData.prototype.setId = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * repeated double vector = 3;
 * @return {!Array<number>}
 */
proto.hyperspace.SyncVectorData.prototype.getVectorList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedFloatingPointField(this, 3));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.SyncVectorData} returns this
 */
proto.hyperspace.SyncVectorData.prototype.setVectorList = function(value) {
  return jspb.Message.setField(this, 3, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.SyncVectorData} returns this
 */
proto.hyperspace.SyncVectorData.prototype.addVector = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 3, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.SyncVectorData} returns this
 */
proto.hyperspace.SyncVectorData.prototype.clearVectorList = function() {
  return this.setVectorList([]);
};


/**
 * map<string, string> metadata = 4;
 * @param {boolean=} opt_noLazyCreate Do not create the map if
 * empty, instead returning `undefined`
 * @return {!jspb.Map<string,string>}
 */
proto.hyperspace.SyncVectorData.prototype.getMetadataMap = function(opt_noLazyCreate) {
  return /** @type {!jspb.Map<string,string>} */ (
      jspb.Message.getMapField(this, 4, opt_noLazyCreate,
      null));
};


/**
 * Clears values from the map. The map will be non-null.
 * @return {!proto.hyperspace.SyncVectorData} returns this
 */
proto.hyperspace.SyncVectorData.prototype.clearMetadataMap = function() {
  this.getMetadataMap().clear();
  return this;};


/**
 * optional uint32 bucket_index = 5;
 * @return {number}
 */
proto.hyperspace.SyncVectorData.prototype.getBucketIndex = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 5, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SyncVectorData} returns this
 */
proto.hyperspace.SyncVectorData.prototype.setBucketIndex = function(value) {
  return jspb.Message.setProto3IntField(this, 5, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.SyncPushResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.SyncPushResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.SyncPushResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SyncPushResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    accepted: jspb.Message.getFieldWithDefault(msg, 1, 0),
    rejected: jspb.Message.getFieldWithDefault(msg, 2, 0),
    duplicates: jspb.Message.getFieldWithDefault(msg, 3, 0)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.SyncPushResponse}
 */
proto.hyperspace.SyncPushResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.SyncPushResponse;
  return proto.hyperspace.SyncPushResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.SyncPushResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.SyncPushResponse}
 */
proto.hyperspace.SyncPushResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setAccepted(value);
      break;
    case 2:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setRejected(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setDuplicates(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.SyncPushResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.SyncPushResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.SyncPushResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.SyncPushResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getAccepted();
  if (f !== 0) {
    writer.writeUint32(
      1,
      f
    );
  }
  f = message.getRejected();
  if (f !== 0) {
    writer.writeUint32(
      2,
      f
    );
  }
  f = message.getDuplicates();
  if (f !== 0) {
    writer.writeUint32(
      3,
      f
    );
  }
};


/**
 * optional uint32 accepted = 1;
 * @return {number}
 */
proto.hyperspace.SyncPushResponse.prototype.getAccepted = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 1, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SyncPushResponse} returns this
 */
proto.hyperspace.SyncPushResponse.prototype.setAccepted = function(value) {
  return jspb.Message.setProto3IntField(this, 1, value);
};


/**
 * optional uint32 rejected = 2;
 * @return {number}
 */
proto.hyperspace.SyncPushResponse.prototype.getRejected = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 2, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SyncPushResponse} returns this
 */
proto.hyperspace.SyncPushResponse.prototype.setRejected = function(value) {
  return jspb.Message.setProto3IntField(this, 2, value);
};


/**
 * optional uint32 duplicates = 3;
 * @return {number}
 */
proto.hyperspace.SyncPushResponse.prototype.getDuplicates = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 3, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.SyncPushResponse} returns this
 */
proto.hyperspace.SyncPushResponse.prototype.setDuplicates = function(value) {
  return jspb.Message.setProto3IntField(this, 3, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.FreezeCollectionRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.FreezeCollectionRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.FreezeCollectionRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.FreezeCollectionRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    name: jspb.Message.getFieldWithDefault(msg, 1, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.FreezeCollectionRequest}
 */
proto.hyperspace.FreezeCollectionRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.FreezeCollectionRequest;
  return proto.hyperspace.FreezeCollectionRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.FreezeCollectionRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.FreezeCollectionRequest}
 */
proto.hyperspace.FreezeCollectionRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setName(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.FreezeCollectionRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.FreezeCollectionRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.FreezeCollectionRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.FreezeCollectionRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getName();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
};


/**
 * optional string name = 1;
 * @return {string}
 */
proto.hyperspace.FreezeCollectionRequest.prototype.getName = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.FreezeCollectionRequest} returns this
 */
proto.hyperspace.FreezeCollectionRequest.prototype.setName = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.UnfreezeCollectionRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.UnfreezeCollectionRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.UnfreezeCollectionRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.UnfreezeCollectionRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    name: jspb.Message.getFieldWithDefault(msg, 1, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.UnfreezeCollectionRequest}
 */
proto.hyperspace.UnfreezeCollectionRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.UnfreezeCollectionRequest;
  return proto.hyperspace.UnfreezeCollectionRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.UnfreezeCollectionRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.UnfreezeCollectionRequest}
 */
proto.hyperspace.UnfreezeCollectionRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setName(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.UnfreezeCollectionRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.UnfreezeCollectionRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.UnfreezeCollectionRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.UnfreezeCollectionRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getName();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
};


/**
 * optional string name = 1;
 * @return {string}
 */
proto.hyperspace.UnfreezeCollectionRequest.prototype.getName = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.UnfreezeCollectionRequest} returns this
 */
proto.hyperspace.UnfreezeCollectionRequest.prototype.setName = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.VerifyGenerationRequest.repeatedFields_ = [3];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.VerifyGenerationRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.VerifyGenerationRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.VerifyGenerationRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VerifyGenerationRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    collection: jspb.Message.getFieldWithDefault(msg, 1, ""),
    llmAnswer: jspb.Message.getFieldWithDefault(msg, 2, ""),
    contextIdsList: (f = jspb.Message.getRepeatedField(msg, 3)) == null ? undefined : f,
    maxDistanceThreshold: jspb.Message.getFloatingPointFieldWithDefault(msg, 4, 0.0),
    checkGeodesic: jspb.Message.getBooleanFieldWithDefault(msg, 5, false)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.VerifyGenerationRequest}
 */
proto.hyperspace.VerifyGenerationRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.VerifyGenerationRequest;
  return proto.hyperspace.VerifyGenerationRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.VerifyGenerationRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.VerifyGenerationRequest}
 */
proto.hyperspace.VerifyGenerationRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setLlmAnswer(value);
      break;
    case 3:
      var value = /** @type {string} */ (reader.readString());
      msg.addContextIds(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readDouble());
      msg.setMaxDistanceThreshold(value);
      break;
    case 5:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setCheckGeodesic(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.VerifyGenerationRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.VerifyGenerationRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.VerifyGenerationRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VerifyGenerationRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getCollection();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getLlmAnswer();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
  f = message.getContextIdsList();
  if (f.length > 0) {
    writer.writeRepeatedString(
      3,
      f
    );
  }
  f = /** @type {number} */ (jspb.Message.getField(message, 4));
  if (f != null) {
    writer.writeDouble(
      4,
      f
    );
  }
  f = /** @type {boolean} */ (jspb.Message.getField(message, 5));
  if (f != null) {
    writer.writeBool(
      5,
      f
    );
  }
};


/**
 * optional string collection = 1;
 * @return {string}
 */
proto.hyperspace.VerifyGenerationRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.VerifyGenerationRequest} returns this
 */
proto.hyperspace.VerifyGenerationRequest.prototype.setCollection = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional string llm_answer = 2;
 * @return {string}
 */
proto.hyperspace.VerifyGenerationRequest.prototype.getLlmAnswer = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.VerifyGenerationRequest} returns this
 */
proto.hyperspace.VerifyGenerationRequest.prototype.setLlmAnswer = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};


/**
 * repeated string context_ids = 3;
 * @return {!Array<string>}
 */
proto.hyperspace.VerifyGenerationRequest.prototype.getContextIdsList = function() {
  return /** @type {!Array<string>} */ (jspb.Message.getRepeatedField(this, 3));
};


/**
 * @param {!Array<string>} value
 * @return {!proto.hyperspace.VerifyGenerationRequest} returns this
 */
proto.hyperspace.VerifyGenerationRequest.prototype.setContextIdsList = function(value) {
  return jspb.Message.setField(this, 3, value || []);
};


/**
 * @param {string} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.VerifyGenerationRequest} returns this
 */
proto.hyperspace.VerifyGenerationRequest.prototype.addContextIds = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 3, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.VerifyGenerationRequest} returns this
 */
proto.hyperspace.VerifyGenerationRequest.prototype.clearContextIdsList = function() {
  return this.setContextIdsList([]);
};


/**
 * optional double max_distance_threshold = 4;
 * @return {number}
 */
proto.hyperspace.VerifyGenerationRequest.prototype.getMaxDistanceThreshold = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 4, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.VerifyGenerationRequest} returns this
 */
proto.hyperspace.VerifyGenerationRequest.prototype.setMaxDistanceThreshold = function(value) {
  return jspb.Message.setField(this, 4, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.VerifyGenerationRequest} returns this
 */
proto.hyperspace.VerifyGenerationRequest.prototype.clearMaxDistanceThreshold = function() {
  return jspb.Message.setField(this, 4, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.VerifyGenerationRequest.prototype.hasMaxDistanceThreshold = function() {
  return jspb.Message.getField(this, 4) != null;
};


/**
 * optional bool check_geodesic = 5;
 * @return {boolean}
 */
proto.hyperspace.VerifyGenerationRequest.prototype.getCheckGeodesic = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 5, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.VerifyGenerationRequest} returns this
 */
proto.hyperspace.VerifyGenerationRequest.prototype.setCheckGeodesic = function(value) {
  return jspb.Message.setField(this, 5, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.VerifyGenerationRequest} returns this
 */
proto.hyperspace.VerifyGenerationRequest.prototype.clearCheckGeodesic = function() {
  return jspb.Message.setField(this, 5, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.VerifyGenerationRequest.prototype.hasCheckGeodesic = function() {
  return jspb.Message.getField(this, 5) != null;
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.VerifyGenerationResponse.repeatedFields_ = [9];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.VerifyGenerationResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.VerifyGenerationResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.VerifyGenerationResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VerifyGenerationResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    trustScore: jspb.Message.getFloatingPointFieldWithDefault(msg, 1, 0.0),
    isValid: jspb.Message.getBooleanFieldWithDefault(msg, 2, false),
    minDistance: jspb.Message.getFloatingPointFieldWithDefault(msg, 3, 0.0),
    avgDistance: jspb.Message.getFloatingPointFieldWithDefault(msg, 4, 0.0),
    geodesicDistance: jspb.Message.getFloatingPointFieldWithDefault(msg, 5, 0.0),
    geodesicHops: jspb.Message.getFieldWithDefault(msg, 6, 0),
    coneSatisfied: jspb.Message.getBooleanFieldWithDefault(msg, 7, false),
    details: jspb.Message.getFieldWithDefault(msg, 8, ""),
    resolvedContextIdsList: (f = jspb.Message.getRepeatedField(msg, 9)) == null ? undefined : f
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.VerifyGenerationResponse}
 */
proto.hyperspace.VerifyGenerationResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.VerifyGenerationResponse;
  return proto.hyperspace.VerifyGenerationResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.VerifyGenerationResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.VerifyGenerationResponse}
 */
proto.hyperspace.VerifyGenerationResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {number} */ (reader.readDouble());
      msg.setTrustScore(value);
      break;
    case 2:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setIsValid(value);
      break;
    case 3:
      var value = /** @type {number} */ (reader.readDouble());
      msg.setMinDistance(value);
      break;
    case 4:
      var value = /** @type {number} */ (reader.readDouble());
      msg.setAvgDistance(value);
      break;
    case 5:
      var value = /** @type {number} */ (reader.readDouble());
      msg.setGeodesicDistance(value);
      break;
    case 6:
      var value = /** @type {number} */ (reader.readUint32());
      msg.setGeodesicHops(value);
      break;
    case 7:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setConeSatisfied(value);
      break;
    case 8:
      var value = /** @type {string} */ (reader.readString());
      msg.setDetails(value);
      break;
    case 9:
      var values = /** @type {!Array<number>} */ (reader.isDelimited() ? reader.readPackedUint32() : [reader.readUint32()]);
      for (var i = 0; i < values.length; i++) {
        msg.addResolvedContextIds(values[i]);
      }
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.VerifyGenerationResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.VerifyGenerationResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.VerifyGenerationResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.VerifyGenerationResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getTrustScore();
  if (f !== 0.0) {
    writer.writeDouble(
      1,
      f
    );
  }
  f = message.getIsValid();
  if (f) {
    writer.writeBool(
      2,
      f
    );
  }
  f = message.getMinDistance();
  if (f !== 0.0) {
    writer.writeDouble(
      3,
      f
    );
  }
  f = message.getAvgDistance();
  if (f !== 0.0) {
    writer.writeDouble(
      4,
      f
    );
  }
  f = message.getGeodesicDistance();
  if (f !== 0.0) {
    writer.writeDouble(
      5,
      f
    );
  }
  f = message.getGeodesicHops();
  if (f !== 0) {
    writer.writeUint32(
      6,
      f
    );
  }
  f = message.getConeSatisfied();
  if (f) {
    writer.writeBool(
      7,
      f
    );
  }
  f = message.getDetails();
  if (f.length > 0) {
    writer.writeString(
      8,
      f
    );
  }
  f = message.getResolvedContextIdsList();
  if (f.length > 0) {
    writer.writePackedUint32(
      9,
      f
    );
  }
};


/**
 * optional double trust_score = 1;
 * @return {number}
 */
proto.hyperspace.VerifyGenerationResponse.prototype.getTrustScore = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 1, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.VerifyGenerationResponse} returns this
 */
proto.hyperspace.VerifyGenerationResponse.prototype.setTrustScore = function(value) {
  return jspb.Message.setProto3FloatField(this, 1, value);
};


/**
 * optional bool is_valid = 2;
 * @return {boolean}
 */
proto.hyperspace.VerifyGenerationResponse.prototype.getIsValid = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 2, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.VerifyGenerationResponse} returns this
 */
proto.hyperspace.VerifyGenerationResponse.prototype.setIsValid = function(value) {
  return jspb.Message.setProto3BooleanField(this, 2, value);
};


/**
 * optional double min_distance = 3;
 * @return {number}
 */
proto.hyperspace.VerifyGenerationResponse.prototype.getMinDistance = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 3, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.VerifyGenerationResponse} returns this
 */
proto.hyperspace.VerifyGenerationResponse.prototype.setMinDistance = function(value) {
  return jspb.Message.setProto3FloatField(this, 3, value);
};


/**
 * optional double avg_distance = 4;
 * @return {number}
 */
proto.hyperspace.VerifyGenerationResponse.prototype.getAvgDistance = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 4, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.VerifyGenerationResponse} returns this
 */
proto.hyperspace.VerifyGenerationResponse.prototype.setAvgDistance = function(value) {
  return jspb.Message.setProto3FloatField(this, 4, value);
};


/**
 * optional double geodesic_distance = 5;
 * @return {number}
 */
proto.hyperspace.VerifyGenerationResponse.prototype.getGeodesicDistance = function() {
  return /** @type {number} */ (jspb.Message.getFloatingPointFieldWithDefault(this, 5, 0.0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.VerifyGenerationResponse} returns this
 */
proto.hyperspace.VerifyGenerationResponse.prototype.setGeodesicDistance = function(value) {
  return jspb.Message.setProto3FloatField(this, 5, value);
};


/**
 * optional uint32 geodesic_hops = 6;
 * @return {number}
 */
proto.hyperspace.VerifyGenerationResponse.prototype.getGeodesicHops = function() {
  return /** @type {number} */ (jspb.Message.getFieldWithDefault(this, 6, 0));
};


/**
 * @param {number} value
 * @return {!proto.hyperspace.VerifyGenerationResponse} returns this
 */
proto.hyperspace.VerifyGenerationResponse.prototype.setGeodesicHops = function(value) {
  return jspb.Message.setProto3IntField(this, 6, value);
};


/**
 * optional bool cone_satisfied = 7;
 * @return {boolean}
 */
proto.hyperspace.VerifyGenerationResponse.prototype.getConeSatisfied = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 7, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.VerifyGenerationResponse} returns this
 */
proto.hyperspace.VerifyGenerationResponse.prototype.setConeSatisfied = function(value) {
  return jspb.Message.setProto3BooleanField(this, 7, value);
};


/**
 * optional string details = 8;
 * @return {string}
 */
proto.hyperspace.VerifyGenerationResponse.prototype.getDetails = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 8, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.VerifyGenerationResponse} returns this
 */
proto.hyperspace.VerifyGenerationResponse.prototype.setDetails = function(value) {
  return jspb.Message.setProto3StringField(this, 8, value);
};


/**
 * repeated uint32 resolved_context_ids = 9;
 * @return {!Array<number>}
 */
proto.hyperspace.VerifyGenerationResponse.prototype.getResolvedContextIdsList = function() {
  return /** @type {!Array<number>} */ (jspb.Message.getRepeatedField(this, 9));
};


/**
 * @param {!Array<number>} value
 * @return {!proto.hyperspace.VerifyGenerationResponse} returns this
 */
proto.hyperspace.VerifyGenerationResponse.prototype.setResolvedContextIdsList = function(value) {
  return jspb.Message.setField(this, 9, value || []);
};


/**
 * @param {number} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.VerifyGenerationResponse} returns this
 */
proto.hyperspace.VerifyGenerationResponse.prototype.addResolvedContextIds = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 9, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.VerifyGenerationResponse} returns this
 */
proto.hyperspace.VerifyGenerationResponse.prototype.clearResolvedContextIdsList = function() {
  return this.setResolvedContextIdsList([]);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.ExtensionRequest.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.ExtensionRequest.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.ExtensionRequest} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ExtensionRequest.toObject = function(includeInstance, msg) {
  var f, obj = {
    plugin: jspb.Message.getFieldWithDefault(msg, 1, ""),
    method: jspb.Message.getFieldWithDefault(msg, 2, ""),
    collection: jspb.Message.getFieldWithDefault(msg, 3, ""),
    jsonPayload: jspb.Message.getFieldWithDefault(msg, 4, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.ExtensionRequest}
 */
proto.hyperspace.ExtensionRequest.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.ExtensionRequest;
  return proto.hyperspace.ExtensionRequest.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.ExtensionRequest} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.ExtensionRequest}
 */
proto.hyperspace.ExtensionRequest.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setPlugin(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setMethod(value);
      break;
    case 3:
      var value = /** @type {string} */ (reader.readString());
      msg.setCollection(value);
      break;
    case 4:
      var value = /** @type {string} */ (reader.readString());
      msg.setJsonPayload(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.ExtensionRequest.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.ExtensionRequest.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.ExtensionRequest} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ExtensionRequest.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getPlugin();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getMethod();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
  f = /** @type {string} */ (jspb.Message.getField(message, 3));
  if (f != null) {
    writer.writeString(
      3,
      f
    );
  }
  f = message.getJsonPayload();
  if (f.length > 0) {
    writer.writeString(
      4,
      f
    );
  }
};


/**
 * optional string plugin = 1;
 * @return {string}
 */
proto.hyperspace.ExtensionRequest.prototype.getPlugin = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ExtensionRequest} returns this
 */
proto.hyperspace.ExtensionRequest.prototype.setPlugin = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional string method = 2;
 * @return {string}
 */
proto.hyperspace.ExtensionRequest.prototype.getMethod = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ExtensionRequest} returns this
 */
proto.hyperspace.ExtensionRequest.prototype.setMethod = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};


/**
 * optional string collection = 3;
 * @return {string}
 */
proto.hyperspace.ExtensionRequest.prototype.getCollection = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 3, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ExtensionRequest} returns this
 */
proto.hyperspace.ExtensionRequest.prototype.setCollection = function(value) {
  return jspb.Message.setField(this, 3, value);
};


/**
 * Clears the field making it undefined.
 * @return {!proto.hyperspace.ExtensionRequest} returns this
 */
proto.hyperspace.ExtensionRequest.prototype.clearCollection = function() {
  return jspb.Message.setField(this, 3, undefined);
};


/**
 * Returns whether this field is set.
 * @return {boolean}
 */
proto.hyperspace.ExtensionRequest.prototype.hasCollection = function() {
  return jspb.Message.getField(this, 3) != null;
};


/**
 * optional string json_payload = 4;
 * @return {string}
 */
proto.hyperspace.ExtensionRequest.prototype.getJsonPayload = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 4, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ExtensionRequest} returns this
 */
proto.hyperspace.ExtensionRequest.prototype.setJsonPayload = function(value) {
  return jspb.Message.setProto3StringField(this, 4, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.ExtensionResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.ExtensionResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.ExtensionResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ExtensionResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    success: jspb.Message.getBooleanFieldWithDefault(msg, 1, false),
    jsonResult: jspb.Message.getFieldWithDefault(msg, 2, ""),
    error: jspb.Message.getFieldWithDefault(msg, 3, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.ExtensionResponse}
 */
proto.hyperspace.ExtensionResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.ExtensionResponse;
  return proto.hyperspace.ExtensionResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.ExtensionResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.ExtensionResponse}
 */
proto.hyperspace.ExtensionResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setSuccess(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setJsonResult(value);
      break;
    case 3:
      var value = /** @type {string} */ (reader.readString());
      msg.setError(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.ExtensionResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.ExtensionResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.ExtensionResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ExtensionResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getSuccess();
  if (f) {
    writer.writeBool(
      1,
      f
    );
  }
  f = message.getJsonResult();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
  f = message.getError();
  if (f.length > 0) {
    writer.writeString(
      3,
      f
    );
  }
};


/**
 * optional bool success = 1;
 * @return {boolean}
 */
proto.hyperspace.ExtensionResponse.prototype.getSuccess = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 1, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.ExtensionResponse} returns this
 */
proto.hyperspace.ExtensionResponse.prototype.setSuccess = function(value) {
  return jspb.Message.setProto3BooleanField(this, 1, value);
};


/**
 * optional string json_result = 2;
 * @return {string}
 */
proto.hyperspace.ExtensionResponse.prototype.getJsonResult = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ExtensionResponse} returns this
 */
proto.hyperspace.ExtensionResponse.prototype.setJsonResult = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};


/**
 * optional string error = 3;
 * @return {string}
 */
proto.hyperspace.ExtensionResponse.prototype.getError = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 3, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ExtensionResponse} returns this
 */
proto.hyperspace.ExtensionResponse.prototype.setError = function(value) {
  return jspb.Message.setProto3StringField(this, 3, value);
};





if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.ExtensionProcedureInfo.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.ExtensionProcedureInfo.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.ExtensionProcedureInfo} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ExtensionProcedureInfo.toObject = function(includeInstance, msg) {
  var f, obj = {
    name: jspb.Message.getFieldWithDefault(msg, 1, ""),
    description: jspb.Message.getFieldWithDefault(msg, 2, ""),
    requiresCollection: jspb.Message.getBooleanFieldWithDefault(msg, 3, false),
    inputSchemaJson: jspb.Message.getFieldWithDefault(msg, 4, ""),
    outputSchemaJson: jspb.Message.getFieldWithDefault(msg, 5, "")
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.ExtensionProcedureInfo}
 */
proto.hyperspace.ExtensionProcedureInfo.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.ExtensionProcedureInfo;
  return proto.hyperspace.ExtensionProcedureInfo.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.ExtensionProcedureInfo} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.ExtensionProcedureInfo}
 */
proto.hyperspace.ExtensionProcedureInfo.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setName(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setDescription(value);
      break;
    case 3:
      var value = /** @type {boolean} */ (reader.readBool());
      msg.setRequiresCollection(value);
      break;
    case 4:
      var value = /** @type {string} */ (reader.readString());
      msg.setInputSchemaJson(value);
      break;
    case 5:
      var value = /** @type {string} */ (reader.readString());
      msg.setOutputSchemaJson(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.ExtensionProcedureInfo.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.ExtensionProcedureInfo.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.ExtensionProcedureInfo} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ExtensionProcedureInfo.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getName();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getDescription();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
  f = message.getRequiresCollection();
  if (f) {
    writer.writeBool(
      3,
      f
    );
  }
  f = message.getInputSchemaJson();
  if (f.length > 0) {
    writer.writeString(
      4,
      f
    );
  }
  f = message.getOutputSchemaJson();
  if (f.length > 0) {
    writer.writeString(
      5,
      f
    );
  }
};


/**
 * optional string name = 1;
 * @return {string}
 */
proto.hyperspace.ExtensionProcedureInfo.prototype.getName = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ExtensionProcedureInfo} returns this
 */
proto.hyperspace.ExtensionProcedureInfo.prototype.setName = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional string description = 2;
 * @return {string}
 */
proto.hyperspace.ExtensionProcedureInfo.prototype.getDescription = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ExtensionProcedureInfo} returns this
 */
proto.hyperspace.ExtensionProcedureInfo.prototype.setDescription = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};


/**
 * optional bool requires_collection = 3;
 * @return {boolean}
 */
proto.hyperspace.ExtensionProcedureInfo.prototype.getRequiresCollection = function() {
  return /** @type {boolean} */ (jspb.Message.getBooleanFieldWithDefault(this, 3, false));
};


/**
 * @param {boolean} value
 * @return {!proto.hyperspace.ExtensionProcedureInfo} returns this
 */
proto.hyperspace.ExtensionProcedureInfo.prototype.setRequiresCollection = function(value) {
  return jspb.Message.setProto3BooleanField(this, 3, value);
};


/**
 * optional string input_schema_json = 4;
 * @return {string}
 */
proto.hyperspace.ExtensionProcedureInfo.prototype.getInputSchemaJson = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 4, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ExtensionProcedureInfo} returns this
 */
proto.hyperspace.ExtensionProcedureInfo.prototype.setInputSchemaJson = function(value) {
  return jspb.Message.setProto3StringField(this, 4, value);
};


/**
 * optional string output_schema_json = 5;
 * @return {string}
 */
proto.hyperspace.ExtensionProcedureInfo.prototype.getOutputSchemaJson = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 5, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ExtensionProcedureInfo} returns this
 */
proto.hyperspace.ExtensionProcedureInfo.prototype.setOutputSchemaJson = function(value) {
  return jspb.Message.setProto3StringField(this, 5, value);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.ExtensionInfo.repeatedFields_ = [6,7];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.ExtensionInfo.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.ExtensionInfo.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.ExtensionInfo} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ExtensionInfo.toObject = function(includeInstance, msg) {
  var f, obj = {
    name: jspb.Message.getFieldWithDefault(msg, 1, ""),
    version: jspb.Message.getFieldWithDefault(msg, 2, ""),
    author: jspb.Message.getFieldWithDefault(msg, 3, ""),
    description: jspb.Message.getFieldWithDefault(msg, 4, ""),
    runtime: jspb.Message.getFieldWithDefault(msg, 5, ""),
    hooksList: (f = jspb.Message.getRepeatedField(msg, 6)) == null ? undefined : f,
    proceduresList: jspb.Message.toObjectList(msg.getProceduresList(),
    proto.hyperspace.ExtensionProcedureInfo.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.ExtensionInfo}
 */
proto.hyperspace.ExtensionInfo.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.ExtensionInfo;
  return proto.hyperspace.ExtensionInfo.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.ExtensionInfo} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.ExtensionInfo}
 */
proto.hyperspace.ExtensionInfo.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setName(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.setVersion(value);
      break;
    case 3:
      var value = /** @type {string} */ (reader.readString());
      msg.setAuthor(value);
      break;
    case 4:
      var value = /** @type {string} */ (reader.readString());
      msg.setDescription(value);
      break;
    case 5:
      var value = /** @type {string} */ (reader.readString());
      msg.setRuntime(value);
      break;
    case 6:
      var value = /** @type {string} */ (reader.readString());
      msg.addHooks(value);
      break;
    case 7:
      var value = new proto.hyperspace.ExtensionProcedureInfo;
      reader.readMessage(value,proto.hyperspace.ExtensionProcedureInfo.deserializeBinaryFromReader);
      msg.addProcedures(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.ExtensionInfo.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.ExtensionInfo.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.ExtensionInfo} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ExtensionInfo.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getName();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getVersion();
  if (f.length > 0) {
    writer.writeString(
      2,
      f
    );
  }
  f = message.getAuthor();
  if (f.length > 0) {
    writer.writeString(
      3,
      f
    );
  }
  f = message.getDescription();
  if (f.length > 0) {
    writer.writeString(
      4,
      f
    );
  }
  f = message.getRuntime();
  if (f.length > 0) {
    writer.writeString(
      5,
      f
    );
  }
  f = message.getHooksList();
  if (f.length > 0) {
    writer.writeRepeatedString(
      6,
      f
    );
  }
  f = message.getProceduresList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      7,
      f,
      proto.hyperspace.ExtensionProcedureInfo.serializeBinaryToWriter
    );
  }
};


/**
 * optional string name = 1;
 * @return {string}
 */
proto.hyperspace.ExtensionInfo.prototype.getName = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ExtensionInfo} returns this
 */
proto.hyperspace.ExtensionInfo.prototype.setName = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * optional string version = 2;
 * @return {string}
 */
proto.hyperspace.ExtensionInfo.prototype.getVersion = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 2, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ExtensionInfo} returns this
 */
proto.hyperspace.ExtensionInfo.prototype.setVersion = function(value) {
  return jspb.Message.setProto3StringField(this, 2, value);
};


/**
 * optional string author = 3;
 * @return {string}
 */
proto.hyperspace.ExtensionInfo.prototype.getAuthor = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 3, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ExtensionInfo} returns this
 */
proto.hyperspace.ExtensionInfo.prototype.setAuthor = function(value) {
  return jspb.Message.setProto3StringField(this, 3, value);
};


/**
 * optional string description = 4;
 * @return {string}
 */
proto.hyperspace.ExtensionInfo.prototype.getDescription = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 4, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ExtensionInfo} returns this
 */
proto.hyperspace.ExtensionInfo.prototype.setDescription = function(value) {
  return jspb.Message.setProto3StringField(this, 4, value);
};


/**
 * optional string runtime = 5;
 * @return {string}
 */
proto.hyperspace.ExtensionInfo.prototype.getRuntime = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 5, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ExtensionInfo} returns this
 */
proto.hyperspace.ExtensionInfo.prototype.setRuntime = function(value) {
  return jspb.Message.setProto3StringField(this, 5, value);
};


/**
 * repeated string hooks = 6;
 * @return {!Array<string>}
 */
proto.hyperspace.ExtensionInfo.prototype.getHooksList = function() {
  return /** @type {!Array<string>} */ (jspb.Message.getRepeatedField(this, 6));
};


/**
 * @param {!Array<string>} value
 * @return {!proto.hyperspace.ExtensionInfo} returns this
 */
proto.hyperspace.ExtensionInfo.prototype.setHooksList = function(value) {
  return jspb.Message.setField(this, 6, value || []);
};


/**
 * @param {string} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.ExtensionInfo} returns this
 */
proto.hyperspace.ExtensionInfo.prototype.addHooks = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 6, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.ExtensionInfo} returns this
 */
proto.hyperspace.ExtensionInfo.prototype.clearHooksList = function() {
  return this.setHooksList([]);
};


/**
 * repeated ExtensionProcedureInfo procedures = 7;
 * @return {!Array<!proto.hyperspace.ExtensionProcedureInfo>}
 */
proto.hyperspace.ExtensionInfo.prototype.getProceduresList = function() {
  return /** @type{!Array<!proto.hyperspace.ExtensionProcedureInfo>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.ExtensionProcedureInfo, 7));
};


/**
 * @param {!Array<!proto.hyperspace.ExtensionProcedureInfo>} value
 * @return {!proto.hyperspace.ExtensionInfo} returns this
*/
proto.hyperspace.ExtensionInfo.prototype.setProceduresList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 7, value);
};


/**
 * @param {!proto.hyperspace.ExtensionProcedureInfo=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.ExtensionProcedureInfo}
 */
proto.hyperspace.ExtensionInfo.prototype.addProcedures = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 7, opt_value, proto.hyperspace.ExtensionProcedureInfo, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.ExtensionInfo} returns this
 */
proto.hyperspace.ExtensionInfo.prototype.clearProceduresList = function() {
  return this.setProceduresList([]);
};



/**
 * List of repeated fields within this message type.
 * @private {!Array<number>}
 * @const
 */
proto.hyperspace.ListExtensionsResponse.repeatedFields_ = [2,3];



if (jspb.Message.GENERATE_TO_OBJECT) {
/**
 * Creates an object representation of this proto.
 * Field names that are reserved in JavaScript and will be renamed to pb_name.
 * Optional fields that are not set will be set to undefined.
 * To access a reserved field use, foo.pb_<name>, eg, foo.pb_default.
 * For the list of reserved names please see:
 *     net/proto2/compiler/js/internal/generator.cc#kKeyword.
 * @param {boolean=} opt_includeInstance Deprecated. whether to include the
 *     JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @return {!Object}
 */
proto.hyperspace.ListExtensionsResponse.prototype.toObject = function(opt_includeInstance) {
  return proto.hyperspace.ListExtensionsResponse.toObject(opt_includeInstance, this);
};


/**
 * Static version of the {@see toObject} method.
 * @param {boolean|undefined} includeInstance Deprecated. Whether to include
 *     the JSPB instance for transitional soy proto support:
 *     http://goto/soy-param-migration
 * @param {!proto.hyperspace.ListExtensionsResponse} msg The msg instance to transform.
 * @return {!Object}
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ListExtensionsResponse.toObject = function(includeInstance, msg) {
  var f, obj = {
    pdkVersion: jspb.Message.getFieldWithDefault(msg, 1, ""),
    supportedMetricsList: (f = jspb.Message.getRepeatedField(msg, 2)) == null ? undefined : f,
    extensionsList: jspb.Message.toObjectList(msg.getExtensionsList(),
    proto.hyperspace.ExtensionInfo.toObject, includeInstance)
  };

  if (includeInstance) {
    obj.$jspbMessageInstance = msg;
  }
  return obj;
};
}


/**
 * Deserializes binary data (in protobuf wire format).
 * @param {jspb.ByteSource} bytes The bytes to deserialize.
 * @return {!proto.hyperspace.ListExtensionsResponse}
 */
proto.hyperspace.ListExtensionsResponse.deserializeBinary = function(bytes) {
  var reader = new jspb.BinaryReader(bytes);
  var msg = new proto.hyperspace.ListExtensionsResponse;
  return proto.hyperspace.ListExtensionsResponse.deserializeBinaryFromReader(msg, reader);
};


/**
 * Deserializes binary data (in protobuf wire format) from the
 * given reader into the given message object.
 * @param {!proto.hyperspace.ListExtensionsResponse} msg The message object to deserialize into.
 * @param {!jspb.BinaryReader} reader The BinaryReader to use.
 * @return {!proto.hyperspace.ListExtensionsResponse}
 */
proto.hyperspace.ListExtensionsResponse.deserializeBinaryFromReader = function(msg, reader) {
  while (reader.nextField()) {
    if (reader.isEndGroup()) {
      break;
    }
    var field = reader.getFieldNumber();
    switch (field) {
    case 1:
      var value = /** @type {string} */ (reader.readString());
      msg.setPdkVersion(value);
      break;
    case 2:
      var value = /** @type {string} */ (reader.readString());
      msg.addSupportedMetrics(value);
      break;
    case 3:
      var value = new proto.hyperspace.ExtensionInfo;
      reader.readMessage(value,proto.hyperspace.ExtensionInfo.deserializeBinaryFromReader);
      msg.addExtensions(value);
      break;
    default:
      reader.skipField();
      break;
    }
  }
  return msg;
};


/**
 * Serializes the message to binary data (in protobuf wire format).
 * @return {!Uint8Array}
 */
proto.hyperspace.ListExtensionsResponse.prototype.serializeBinary = function() {
  var writer = new jspb.BinaryWriter();
  proto.hyperspace.ListExtensionsResponse.serializeBinaryToWriter(this, writer);
  return writer.getResultBuffer();
};


/**
 * Serializes the given message to binary data (in protobuf wire
 * format), writing to the given BinaryWriter.
 * @param {!proto.hyperspace.ListExtensionsResponse} message
 * @param {!jspb.BinaryWriter} writer
 * @suppress {unusedLocalVariables} f is only used for nested messages
 */
proto.hyperspace.ListExtensionsResponse.serializeBinaryToWriter = function(message, writer) {
  var f = undefined;
  f = message.getPdkVersion();
  if (f.length > 0) {
    writer.writeString(
      1,
      f
    );
  }
  f = message.getSupportedMetricsList();
  if (f.length > 0) {
    writer.writeRepeatedString(
      2,
      f
    );
  }
  f = message.getExtensionsList();
  if (f.length > 0) {
    writer.writeRepeatedMessage(
      3,
      f,
      proto.hyperspace.ExtensionInfo.serializeBinaryToWriter
    );
  }
};


/**
 * optional string pdk_version = 1;
 * @return {string}
 */
proto.hyperspace.ListExtensionsResponse.prototype.getPdkVersion = function() {
  return /** @type {string} */ (jspb.Message.getFieldWithDefault(this, 1, ""));
};


/**
 * @param {string} value
 * @return {!proto.hyperspace.ListExtensionsResponse} returns this
 */
proto.hyperspace.ListExtensionsResponse.prototype.setPdkVersion = function(value) {
  return jspb.Message.setProto3StringField(this, 1, value);
};


/**
 * repeated string supported_metrics = 2;
 * @return {!Array<string>}
 */
proto.hyperspace.ListExtensionsResponse.prototype.getSupportedMetricsList = function() {
  return /** @type {!Array<string>} */ (jspb.Message.getRepeatedField(this, 2));
};


/**
 * @param {!Array<string>} value
 * @return {!proto.hyperspace.ListExtensionsResponse} returns this
 */
proto.hyperspace.ListExtensionsResponse.prototype.setSupportedMetricsList = function(value) {
  return jspb.Message.setField(this, 2, value || []);
};


/**
 * @param {string} value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.ListExtensionsResponse} returns this
 */
proto.hyperspace.ListExtensionsResponse.prototype.addSupportedMetrics = function(value, opt_index) {
  return jspb.Message.addToRepeatedField(this, 2, value, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.ListExtensionsResponse} returns this
 */
proto.hyperspace.ListExtensionsResponse.prototype.clearSupportedMetricsList = function() {
  return this.setSupportedMetricsList([]);
};


/**
 * repeated ExtensionInfo extensions = 3;
 * @return {!Array<!proto.hyperspace.ExtensionInfo>}
 */
proto.hyperspace.ListExtensionsResponse.prototype.getExtensionsList = function() {
  return /** @type{!Array<!proto.hyperspace.ExtensionInfo>} */ (
    jspb.Message.getRepeatedWrapperField(this, proto.hyperspace.ExtensionInfo, 3));
};


/**
 * @param {!Array<!proto.hyperspace.ExtensionInfo>} value
 * @return {!proto.hyperspace.ListExtensionsResponse} returns this
*/
proto.hyperspace.ListExtensionsResponse.prototype.setExtensionsList = function(value) {
  return jspb.Message.setRepeatedWrapperField(this, 3, value);
};


/**
 * @param {!proto.hyperspace.ExtensionInfo=} opt_value
 * @param {number=} opt_index
 * @return {!proto.hyperspace.ExtensionInfo}
 */
proto.hyperspace.ListExtensionsResponse.prototype.addExtensions = function(opt_value, opt_index) {
  return jspb.Message.addToRepeatedWrapperField(this, 3, opt_value, proto.hyperspace.ExtensionInfo, opt_index);
};


/**
 * Clears the list making it empty but non-null.
 * @return {!proto.hyperspace.ListExtensionsResponse} returns this
 */
proto.hyperspace.ListExtensionsResponse.prototype.clearExtensionsList = function() {
  return this.setExtensionsList([]);
};


/**
 * @enum {number}
 */
proto.hyperspace.QuantizationMode = {
  NONE: 0,
  SCALAR_I8: 1,
  BINARY: 2,
  TERNARY: 3
};

/**
 * @enum {number}
 */
proto.hyperspace.DurabilityLevel = {
  DEFAULT_LEVEL: 0,
  ASYNC: 1,
  BATCH: 2,
  STRICT: 3
};

/**
 * @enum {number}
 */
proto.hyperspace.EdgeType = {
  UNKNOWN: 0,
  SIMILARITY: 1,
  HIERARCHY: 2
};

/**
 * @enum {number}
 */
proto.hyperspace.TraversalMode = {
  GREEDY: 0,
  DIFFUSIVE: 1,
  MOMENTUM: 2
};

/**
 * @enum {number}
 */
proto.hyperspace.EventType = {
  EVENT_UNKNOWN: 0,
  VECTOR_INSERTED: 1,
  VECTOR_DELETED: 2,
  TRAJECTORY_STEP: 3
};

goog.object.extend(exports, proto.hyperspace);
