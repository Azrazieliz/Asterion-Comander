    private NativeServiceClient client;
    private EditText endpoint;
    private Button connect,check;
    private String connectedOrigin;
    private Button resend;
    private static final String DIGEST=@DIGEST@;
    private void connect(){
        if(running!=null)return;
        final String origin=endpoint.getText().toString().trim();
        status.setText("Checking service identity…");
        client=null;connectedOrigin=null;run.setEnabled(false);connect.setEnabled(false);check.setEnabled(false);resend.setEnabled(false);
        long token=++revision;
        running=worker.submit(()->{try{
            NativeServiceClient candidate=new NativeServiceClient(origin,DIGEST);candidate.connect();
            runOnUiThread(()->{if(token!=revision||isFinishing())return;running=null;client=candidate;connectedOrigin=origin;
                getPreferences(MODE_PRIVATE).edit().putString("endpoint",origin).apply();connect.setEnabled(true);run.setEnabled(true);updateRecovery();status.setText("Connected to the exact source program.");});
        }catch(Exception failure){runOnUiThread(()->{if(token!=revision||isFinishing())return;running=null;connect.setEnabled(true);status.setText("Connection failed: "+failure.getMessage());});}});
    }
    private void updateRecovery(){
        boolean same=client!=null&&connectedOrigin.equals(getPreferences(MODE_PRIVATE).getString("jobEndpoint",""))&&getPreferences(MODE_PRIVATE).contains("jobId");
        check.setEnabled(same&&running==null);resend.setEnabled(same&&running==null);
    }
    private boolean connected(){
        if(client==null||!endpoint.getText().toString().trim().equals(connectedOrigin)){status.setText("Connect to the intended service first.");return false;}return true;
    }
    private void execute(){
        if(running!=null||!connected())return;
        try{
            Object draft=input.read();save(draft);Object payload=draft;
            if(plan.optBoolean("problemEnvelope")){Map<String,Object> wrap=new LinkedHashMap<>();wrap.put("problem",draft);payload=wrap;}
            JSONObject data=(JSONObject)encode(payload);String id=UUID.randomUUID().toString();
            if(!getPreferences(MODE_PRIVATE).edit().putString("jobId",id).putString("jobInput",data.toString()).putString("jobEndpoint",connectedOrigin).commit())
                throw new IllegalStateException("Could not retain durable job identity");
            job(id,data,true);
        }catch(Exception failure){status.setText("Check the inputs: "+failure.getMessage());}
    }
    private void recover(boolean repeat){
        if(running!=null||!connected())return;
        try{String id=getPreferences(MODE_PRIVATE).getString("jobId",null);
            if(id==null||!connectedOrigin.equals(getPreferences(MODE_PRIVATE).getString("jobEndpoint","")))return;
            JSONObject data=new JSONObject(getPreferences(MODE_PRIVATE).getString("jobInput","{}"));job(id,data,repeat);
        }catch(Exception failure){status.setText("Recovery unavailable: "+failure.getMessage());}
    }
    private void job(String id,JSONObject input,boolean submit){
        NativeServiceClient source=client;result.setVisibility(View.GONE);status.setText(submit?"Submitting durable job…":"Checking retained job…");
        run.setEnabled(false);cancel.setEnabled(true);check.setEnabled(false);resend.setEnabled(false);connect.setEnabled(false);long token=++revision;
        running=worker.submit(()->{try{
            JSONObject receipt=submit?source.submit(id,input):source.status(id);
            for(int i=0;i<60&&pending(receipt.optString("state"));i++){Thread.sleep(500);receipt=source.status(id);}
            JSONObject finalReceipt=receipt;String state=receipt.optString("state");
            runOnUiThread(()->{if(token!=revision||isFinishing())return;finishLocal();result.removeAllViews();result.addView(heading("Job "+state,22));
                result.addView(text("Receipt "+id,13,MUTED));if(finalReceipt.has("result"))try{output(result,decode(finalReceipt.get("result")),"");}catch(Exception failure){result.addView(text("Result unavailable",14,MUTED));}
                if(finalReceipt.has("error"))result.addView(text(finalReceipt.optString("error"),14,MUTED));result.setVisibility(View.VISIBLE);
                status.setText(pending(state)?"Still running remotely. Check retained status.":"Service receipt: "+state+".");});
        }catch(Exception failure){runOnUiThread(()->{if(token!=revision||isFinishing())return;finishLocal();status.setText("Job not confirmed: "+failure.getMessage()+". Retained identity can be checked or resent unchanged.");});}});
    }
    private static boolean pending(String state){return "queued".equals(state)||"running".equals(state);}
    private void finishLocal(){running=null;cancel.setEnabled(false);connect.setEnabled(true);run.setEnabled(client!=null);updateRecovery();}
    private void cancel(){revision++;if(running!=null)running.cancel(true);finishLocal();status.setText("Stopped waiting locally. A submitted remote job may still run.");}
    @Override protected void onPause(){super.onPause();try{if(input!=null)save(input.read());}catch(Exception invalid){}}
    @Override protected void onDestroy(){revision++;if(running!=null)running.cancel(true);worker.shutdownNow();super.onDestroy();}
}
