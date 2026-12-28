//! Pull-based original synchronous iteration and delegation on the native
//! source continuation engine. Each ordinary iterator owns its own cursor;
//! each generator retains the actual suspended source stack. No Python host
//! interpreter, pre-materialized generator fixture or ambient effect is used.
use super::*;
use super::python_runtime_closures::generator_request;
pub(super) const GENERATOR_SCHEMA:&str="asterion.native.source-generator/1";
pub(super) const ITERATOR_SCHEMA:&str="asterion.native.source-sync-iterator/1";
pub(super) const CONTEXT_SCHEMA:&str="asterion.native.source-context/1";
fn record(fields:impl IntoIterator<Item=(String,Value)>)->Value{json!({"op":"record","fields":fields.into_iter().collect::<BTreeMap<_,_>>()})}
fn field(v:Value,k:&str)->Value{at(v,json!(k))}
fn get(v:Value,k:&str,default:Value)->Value{json!({"op":"get","value":v,"path":format!("/{}",analysis::escape(k)),"default":default})}
fn null()->Value{constant(Value::Null)}
fn schema(v:Value)->Value{choose(is_type(v.clone(),"object"),get(v,"schema",null()),null())}
fn is_schema(v:Value,s:&str)->Value{raw_equal(schema(v),constant(json!(s)))}
fn failure(class:&str,message:&str)->Value{raise(constant(json!({"constructor":class,"arguments":[message],"keywords":{},"sourceDeclaredExceptionalExit":false,"ambientConstructorExecuted":false})))}
fn raise(value:Value)->Value{json!({"op":"source.raise","value":value})}
fn protected(value:Value)->Value{json!({"op":"source.try","value":value})}
fn matches_class(value:Value,class:&str)->Value{json!({"op":"source.exception-matches","value":value,"classes":constant(json!([class]))})}
fn stop()->Value{raise(constant(json!({"constructor":"StopIteration","arguments":[],"keywords":{},"sourceIteratorReturnValue":null,"sourceDeclaredExceptionalExit":false,"ambientConstructorExecuted":false})))}
pub(super) fn iteration_value(exception:Value)->Value{let args=field(exception.clone(),"arguments");let positional=choose(compare("gt",json!({"op":"length","value":args.clone()}),constant(json!(0))),at(args,json!(0)),null());get(exception,"sourceIteratorReturnValue",positional)}
impl Compiler<'_>{
 pub(super) fn source_sync_iterator(&mut self,source:Value)->Value{
  let (binding,value)=self.expression_once(source);let direct=json!({"op":"or","items":[is_schema(value.clone(),GENERATOR_SCHEMA),is_schema(value.clone(),ITERATOR_SCHEMA)]});
  let invalid=json!({"op":"or","items":[is_schema(value.clone(),super::python_runtime_closures::GENERATOR_SCHEMA),is_schema(value.clone(),"asterion.native.source-coroutine/1"),is_schema(value.clone(),"asterion.native.source-task/1"),is_schema(value.clone(),"asterion.native.source-task-group/1")]});
  let iterator=self.source_iterator(value.clone());let state=record([("iterator".into(),iterator),("index".into(),constant(json!(0)))]);
  let cursor=record([("schema".into(),constant(json!(ITERATOR_SCHEMA))),("cell".into(),json!({"op":"source.cell.new","value":state,"initialized":true}))]);
  local(vec![binding],choose(direct,value,choose(invalid,failure("TypeError","source object does not implement a synchronous iterator"),cursor)))
 }
 pub(super) fn source_sync_next(&mut self,source:Value)->Value{
  let (binding,value)=self.expression_once(source);let generator=is_schema(value.clone(),GENERATOR_SCHEMA);let ordinary=is_schema(value.clone(),ITERATOR_SCHEMA);
  let cell=field(value.clone(),"cell");let (state_binding,state)=self.expression_once(cell_read(cell.clone()));
  let (next_binding,next)=self.expression_once(self.source_next(field(state.clone(),"iterator"),field(state.clone(),"index")));
  let new_index=json!({"op":"integer","operator":"add","args":[field(state.clone(),"index"),constant(json!(1))]});
  let changed=record([("iterator".into(),field(state,"iterator")),("index".into(),new_index)]);
  let (write_binding,_)=self.expression_once(cell_write(cell,changed));
  let next_value=choose(field(next.clone(),"done"),stop(),local(vec![write_binding],field(next,"item")));
  let cursor=local(vec![state_binding,next_binding],next_value);
  local(vec![binding],choose(generator,generator_request(value,null(),"next"),choose(ordinary,cursor,failure("TypeError","source object is not an admitted synchronous iterator"))))
 }
 pub(super) fn source_sync_next_default(&mut self,source:Value,default:Option<Value>)->Value{
  let (value_binding,value)=self.expression_once(source);if let Some(default)=default{let(default_binding,default)=self.expression_once(default);let next=self.source_sync_next(value);let (result_binding,result)=self.expression_once(protected(next));let error=field(result.clone(),"exception");local(vec![value_binding,default_binding,result_binding],choose(field(result.clone(),"accepted"),field(result,"value"),choose(matches_class(error.clone(),"StopIteration"),default,raise(error))))}else{local(vec![value_binding],self.source_sync_next(value))}
 }
 /// Original yield-from delegation forwards send/throw and close to the
 /// delegated source generator. Ordinary collection iterators remain
 /// supported without pretending that they implement optional methods.
 pub(super) fn source_yield_from(&mut self,source:Value)->Result<Value,String>{
  self.runtime_await_used=true;let iterator=self.source_sync_iterator(source);let (iterator_binding,iterator)=self.expression_once(iterator);
  let iterator_name=self.fresh();let response_name=self.fresh();let stream=variable(&iterator_name);let response=variable(&response_name);let loop_id=format!("$python-source-generator-delegation:{}",self.fresh());
  let error=field(response.clone(),"exception");let terminal=choose(matches_class(error.clone(),"StopIteration"),iteration_value(error.clone()),raise(error));
  let yielded=self.source_generator_yield(field(response.clone(),"value"));let (send_binding,sent)=self.expression_once(protected(yielded));
  let argument=field(sent.clone(),"value");let injected=field(sent.clone(),"exception");
  let ordinary_next=self.source_sync_next(stream.clone());let synth_send=choose(raw_equal(argument.clone(),null()),ordinary_next,choose(is_schema(stream.clone(),GENERATOR_SCHEMA),generator_request(stream.clone(),argument,"send"),failure("AttributeError","delegated iterator has no send method")));
  let (close_binding,_)=self.expression_once(generator_request(stream.clone(),null(),"close"));
  let close=choose(is_schema(stream.clone(),GENERATOR_SCHEMA),local(vec![close_binding],raise(injected.clone())),raise(injected.clone()));
  let throw=choose(is_schema(stream.clone(),GENERATOR_SCHEMA),generator_request(stream.clone(),injected.clone(),"throw"),raise(injected.clone()));
  let exceptional=choose(matches_class(injected,"GeneratorExit"),close,throw);
  let pull=choose(field(sent,"accepted"),synth_send,exceptional);
  let next=json!({"op":"call","name":loop_id,"args":[stream.clone(),protected(pull)]});
  let body=choose(field(response,"accepted"),local(vec![send_binding],next),terminal);
  let first=self.source_sync_next(iterator.clone());let run=self.recurrence(loop_id,vec![iterator_name,response_name],body,vec![iterator,protected(first)])?;
  Ok(local(vec![iterator_binding],run))
 }
 /// Iteration consumers share one native loop. Quantifiers short circuit;
 /// sums operate on each actual value; list/tuple materialization collects
 /// only reached values into one execution-owned mutable accumulator.
 pub(super) fn source_sync_reduce(&mut self,source:Value,mode:&str,start:Option<Value>)->Result<Value,String>{
  let (source_binding,source)=self.expression_once(source);let mut outer=vec![source_binding];let native_start=if mode=="sum"{let (b,v)=self.expression_once(start.unwrap_or_else(||constant(json!(0))));outer.push(b);Some(v)}else{None};let mut pre=vec![];let initial=if mode=="sum"{native_start.clone().unwrap_or_else(||constant(json!(0)))}else if mode=="any"{constant(json!(false))}else if mode=="all"{constant(json!(true))}else{json!({"op":"source.container.new","value":constant(json!([]))})};let (initial_binding,initial)=self.expression_once(initial);pre.push(initial_binding);
  let iterator=self.source_sync_iterator(source.clone());let(iterator_binding,iterator)=self.expression_once(iterator);pre.push(iterator_binding);
  let iter_name=self.fresh();let acc_name=self.fresh();let stream=variable(&iter_name);let acc=variable(&acc_name);let loop_id=format!("$python-source-iterator-reduce:{}",self.fresh());
  let pull=self.source_sync_next(stream.clone());let (pull_binding,pulled)=self.expression_once(protected(pull));let item=field(pulled.clone(),"value");let error=field(pulled.clone(),"exception");
  let repeat=|value:Value|json!({"op":"call","name":loop_id,"args":[stream.clone(),value]});
  let step=match mode{
   "any"|"all"=>{let truth=self.source_truth(item);if mode=="any"{choose(truth,constant(json!(true)),repeat(acc.clone()))}else{choose(truth,repeat(acc.clone()),constant(json!(false)))}},
   "sum"=>repeat(source_value("sum",vec![json!({"op":"array","items":[item]}),acc.clone()])),
   "list"|"tuple"=>{let append=json!({"op":"source.container.method","value":acc.clone(),"method":"append","arguments":{"op":"array","items":[item]}});let(b,_)=self.expression_once(append);local(vec![b],repeat(acc.clone()))},
   _=>return Err("E_TYPE: source iterator reduction operation".into()),
  };
  let final_value=if mode=="tuple"||mode=="list"&&!self.mutable_source_values{json!({"op":"source.container.read","value":acc.clone()})}else{acc.clone()};
  let body=local(vec![pull_binding],choose(field(pulled,"accepted"),step,choose(matches_class(error.clone(),"StopIteration"),final_value,raise(error))));
  let result=self.recurrence(loop_id,vec![iter_name,acc_name],body,vec![iterator,initial])?;let streamed=local(pre,result);
  let result=if matches!(mode,"list"|"tuple"|"sum"){
   let iterator=json!({"op":"or","items":[is_schema(source.clone(),GENERATOR_SCHEMA),is_schema(source.clone(),ITERATOR_SCHEMA)]});
   let finite=self.finite_iterable(source,false);let fast=if mode=="sum"{source_value("sum",vec![finite,native_start.unwrap_or_else(||constant(json!(0)))])}else if mode=="list"{self.source_new(finite)}else{finite};
   choose(iterator,streamed,fast)
  }else{streamed};Ok(local(outer,result))
 }
}
