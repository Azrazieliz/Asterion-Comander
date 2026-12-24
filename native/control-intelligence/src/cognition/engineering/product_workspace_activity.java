    private Button workspaceLoad,workspaceRetry;
    private JSONObject workspaceContract(){return plan.optJSONObject("workspaceContract");}
    private void updateWorkspaceButtons(){
        if(workspaceLoad==null)return;
        var prefs=getPreferences(MODE_PRIVATE);boolean connected=client!=null&&running==null&&connectedOrigin!=null;
        boolean pending=prefs.contains("workspacePendingRequest");
        boolean matching=connected&&connectedOrigin.equals(prefs.getString("workspaceEndpoint",""))&&prefs.contains("workspaceBaseline");
        workspaceLoad.setEnabled(connected&&!pending);run.setEnabled(matching&&!pending);
        workspaceRetry.setEnabled(connected&&pending&&connectedOrigin.equals(prefs.getString("workspacePendingOrigin","")));
    }
    private void loadWorkspace(){
        if(running!=null||!connected())return;
        if(getPreferences(MODE_PRIVATE).contains("workspacePendingRequest")){status.setText("Resolve the retained unconfirmed save before loading a new revision.");return;}
        android.app.AlertDialog.Builder dialog=new android.app.AlertDialog.Builder(this).setTitle("Load latest workspace")
            .setMessage("Replace the visible draft with the latest saved workspace. Your previous visible draft is retained locally.")
            .setNegativeButton("Cancel",null).setPositiveButton("Load", (whichDialog,which)->fetchWorkspace());
        if(getPreferences(MODE_PRIVATE).contains("workspacePreviousDraft"))dialog.setNeutralButton("Restore previous draft",(whichDialog,which)->restoreWorkspaceDraft());
        dialog.show();
    }
    private void restoreWorkspaceDraft(){
        String backup=getPreferences(MODE_PRIVATE).getString("workspacePreviousDraft",null);if(backup==null)return;
        if(!getPreferences(MODE_PRIVATE).edit().putString("input",backup).commit()){status.setText("Could not restore the previous draft.");return;}
        input=null;recreate();
    }
    private void fetchWorkspace(){
        if(running!=null||!connected())return;
        try{if(input!=null)getPreferences(MODE_PRIVATE).edit().putString("workspacePreviousDraft",String.valueOf(encode(input.read()))).apply();}catch(Exception ignored){}
        final String origin=connectedOrigin;final NativeWorkspaceClient source=new NativeWorkspaceClient(client,workspaceContract());status.setText("Loading latest saved workspace…");run.setEnabled(false);connect.setEnabled(false);workspaceLoad.setEnabled(false);workspaceRetry.setEnabled(false);cancel.setEnabled(true);
        long token=++revision;running=worker.submit(()->{try{
            JSONObject receipt=source.load();JSONObject baseline=receipt.getJSONObject("input");long remoteRevision=receipt.getLong("revision");String logical=baseline.getJSONObject("problem").toString();
            runOnUiThread(()->{if(token!=revision||isFinishing())return;
                boolean saved=getPreferences(MODE_PRIVATE).edit().putString("workspaceEndpoint",origin).putString("workspaceBaseline",baseline.toString()).putLong("workspaceRevision",remoteRevision).putString("input",logical).commit();
                finishLocal();if(!saved){status.setText("Could not retain the loaded workspace.");return;}input=null;recreate();
            });
        }catch(Exception failure){runOnUiThread(()->{if(token!=revision||isFinishing())return;finishLocal();status.setText("Workspace load failed: "+failure.getMessage());});}});
    }
    private void saveWorkspace(){
        if(running!=null||!connected())return;var prefs=getPreferences(MODE_PRIVATE);
        if(prefs.contains("workspacePendingRequest")){status.setText("Retry the retained unconfirmed save before submitting other changes.");return;}
        if(!connectedOrigin.equals(prefs.getString("workspaceEndpoint",""))||!prefs.contains("workspaceBaseline")){status.setText("Load the workspace before submitting edits.");return;}
        try{
            Object draft=input.read();save(draft);JSONObject payload=new JSONObject().put("problem",encode(draft));JSONObject baseline=new JSONObject(prefs.getString("workspaceBaseline","{}"));
            JSONObject request=NativeWorkspaceClient.revisionRequest(baseline,payload,workspaceContract(),prefs.getLong("workspaceRevision",-1),UUID.randomUUID().toString());
            if(request.getJSONArray("edits").length()==0){status.setText("No unsaved record changes.");return;}
            if(!prefs.edit().putString("workspacePendingRequest",request.toString()).putString("workspacePendingOrigin",connectedOrigin).commit())throw new IllegalStateException("Could not retain exact revision request");
            sendWorkspace(request);
        }catch(Exception invalid){status.setText("Check the draft: "+invalid.getMessage());}
    }
    private void retryWorkspace(){
        if(running!=null||!connected())return;var prefs=getPreferences(MODE_PRIVATE);
        if(!connectedOrigin.equals(prefs.getString("workspacePendingOrigin","")))return;
        try{sendWorkspace(new JSONObject(prefs.getString("workspacePendingRequest","{}")));}catch(Exception failure){status.setText("Retained save unavailable: "+failure.getMessage());}
    }
    private void sendWorkspace(JSONObject request){
        final String origin=connectedOrigin;final NativeWorkspaceClient source=new NativeWorkspaceClient(client,workspaceContract());
        status.setText("Saving exact record changes…");connect.setEnabled(false);run.setEnabled(false);workspaceLoad.setEnabled(false);workspaceRetry.setEnabled(false);cancel.setEnabled(true);
        long token=++revision;running=worker.submit(()->{try{
            JSONObject receipt=source.commit(request);JSONObject baseline=receipt.getJSONObject("input");long remoteRevision=receipt.getLong("revision");Object answer=decode(receipt.get("result"));
            runOnUiThread(()->{if(token!=revision||isFinishing())return;
                boolean saved=getPreferences(MODE_PRIVATE).edit().putString("workspaceBaseline",baseline.toString()).putString("workspaceEndpoint",origin).putLong("workspaceRevision",remoteRevision).remove("workspacePendingRequest").remove("workspacePendingOrigin").commit();
                finishLocal();if(!saved){status.setText("Server saved the revision but local receipt was not retained. Retry the same save.");return;}
                result.removeAllViews();result.addView(heading("Workspace revision "+remoteRevision,22));output(result,answer,"");result.setVisibility(View.VISIBLE);
                status.setText("Saved revision "+remoteRevision+". Any later draft edits remain unsaved.");
            });
        }catch(Exception failure){runOnUiThread(()->{if(token!=revision||isFinishing())return;
            if(failure instanceof NativeServiceClient.Rejected rejected&&(rejected.status==400||rejected.status==409||rejected.status==413||rejected.status==415||rejected.status==422)){
                getPreferences(MODE_PRIVATE).edit().remove("workspacePendingRequest").remove("workspacePendingOrigin").apply();
                status.setText("Revision rejected: "+failure.getMessage()+". Your local draft is retained.");
            }else status.setText("Save not confirmed: "+failure.getMessage()+". Retry the exact retained revision.");
            finishLocal();
        });}});
    }
