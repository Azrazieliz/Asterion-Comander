"""Desktop interface derived from actual original entity and action roles.
No domain-specific names; every visible record field comes from the acquired contract.
"""
import json,threading,tkinter as tk
from tkinter import ttk,messagebox
from natural_assignment_workflow import Workflow,PLAN
from assignment_search import CONTRACT,checked

def label(s):return s.replace('_',' ').title()

class Window:
    def __init__(self,root,path):
        self.root=root;self.path=path;self.db=Workflow(path);root.title('Assignment review and records');root.geometry('1100x720');root.minsize(850,540)
        latest=self.db.latest();self.dataset=latest['id'] if latest else None;self.payload=latest['payload'] if latest else {CONTRACT['leftEntity']:[],CONTRACT['rightEntity']:[]};self.worker=None;self.selected_job=None;self.current_status=None
        self.notebook=ttk.Notebook(root);self.notebook.pack(fill='both',expand=True,padx=12,pady=12);self.editors={}
        if PLAN['capabilities']['maintain_records']:
            for side in ('left','right'):self.entity_tab(side)
        self.proposal_tab();self.banner=tk.StringVar(value='Review records before calculating a proposal.');ttk.Label(root,textvariable=self.banner,anchor='w').pack(fill='x',padx=15,pady=(0,12));root.protocol('WM_DELETE_WINDOW',self.close);self.refresh_jobs();self.poll()
    def show(self,error):messagebox.showerror('Original workflow',str(error));self.banner.set(str(error))
    def entity_tab(self,side):
        role=CONTRACT[side+'Entity'];fields=CONTRACT[side+'Fields'];names=['id']+[f['name'] for f in fields];tab=ttk.Frame(self.notebook);self.notebook.add(tab,text=label(role));tab.columnconfigure(0,weight=1);tab.rowconfigure(0,weight=1)
        tree=ttk.Treeview(tab,columns=names,show='headings',selectmode='browse');tree.grid(row=0,column=0,sticky='nsew',padx=5,pady=5)
        for name in names:tree.heading(name,text=label(name));tree.column(name,width=135,stretch=True)
        scrollbar=ttk.Scrollbar(tab,orient='vertical',command=tree.yview);scrollbar.grid(row=0,column=1,sticky='ns');tree.configure(yscrollcommand=scrollbar.set)
        panel=ttk.LabelFrame(tab,text='New or edit record');panel.grid(row=1,column=0,sticky='ew',padx=5,pady=5);panel.columnconfigure(1,weight=1);inputs={}
        specs=[{'name':'id','sourceKind':'identity'}]+fields
        for i,spec in enumerate(specs):name=spec['name'];hint=label(name)+(' (JSON list)' if spec['sourceKind']=='set' else ' (JSON object)' if spec['sourceKind']=='pair-integer' else '');ttk.Label(panel,text=hint).grid(row=i,column=0,sticky='w',padx=8,pady=3);v=tk.StringVar();ttk.Entry(panel,textvariable=v).grid(row=i,column=1,sticky='ew',padx=8,pady=3);inputs[name]=v
        def load(_=None):
            selected=tree.selection();row=next((x for x in self.payload[role] if selected and x['id']==selected[0]),None)
            if row:
                for name,v in inputs.items():v.set(json.dumps(row[name],ensure_ascii=False) if isinstance(row[name],(list,dict)) else str(row[name]))
        tree.bind('<<TreeviewSelect>>',load)
        def save_edit():
            try:
                row={}
                for spec in specs:
                    name=spec['name'];raw=inputs[name].get().strip();kind=spec['sourceKind']
                    row[name]=int(raw) if kind=='integer' else json.loads(raw) if kind in ('set','pair-integer') else raw
                if not row['id']:raise ValueError('record identity required')
                existing=next((i for i,x in enumerate(self.payload[role]) if x['id']==row['id']),None)
                if existing is None:self.payload[role].append(row)
                else:self.payload[role][existing]=row
                self.refresh_entity(role);self.banner.set('Record edit prepared; save a validated dataset revision before calculation.')
            except Exception as e:self.show(e)
        actions=ttk.Frame(tab);actions.grid(row=2,column=0,sticky='ew');ttk.Button(actions,text='Apply record edit',command=save_edit).pack(side='left',padx=5,pady=8);ttk.Button(actions,text='Save dataset revision',command=self.save).pack(side='left',padx=5);self.editors[role]=(tree,names);self.refresh_entity(role)
    def refresh_entity(self,role):
        tree,names=self.editors[role];tree.delete(*tree.get_children())
        for row in self.payload[role]:tree.insert('','end',iid=row['id'],values=[json.dumps(row[n],ensure_ascii=False) if isinstance(row[n],(dict,list)) else row[n] for n in names])
    def save(self):
        try:checked(self.payload);self.dataset=self.db.save(self.payload);self.banner.set('Saved durable dataset revision '+str(self.dataset));return self.dataset
        except Exception as e:self.show(e);return None
    def proposal_tab(self):
        tab=ttk.Frame(self.notebook);self.notebook.add(tab,text='Assignment review');tab.columnconfigure(0,weight=1);tab.rowconfigure(1,weight=1);tab.rowconfigure(3,weight=2)
        controls=ttk.Frame(tab);controls.grid(row=0,column=0,sticky='ew',pady=6)
        if PLAN['capabilities']['background_calculation']:ttk.Button(controls,text='Calculate proposal',command=self.calculate).pack(side='left',padx=5)
        ttk.Button(controls,text='Refresh jobs',command=self.refresh_jobs).pack(side='left',padx=5);ttk.Button(controls,text='Resume queued calculation',command=self.start_worker).pack(side='left',padx=5)
        self.job_tree=ttk.Treeview(tab,columns=('dataset','state','version'),show='headings',height=5);self.job_tree.grid(row=1,column=0,sticky='nsew');
        for n in ('dataset','state','version'):self.job_tree.heading(n,text=label(n));self.job_tree.column(n,width=120)
        self.job_tree.bind('<<TreeviewSelect>>',self.select_job)
        self.summary=tk.StringVar(value='Select a calculation');ttk.Label(tab,textvariable=self.summary,wraplength=950).grid(row=2,column=0,sticky='w',pady=6)
        self.plan_tree=ttk.Treeview(tab,columns=('left','right','state'),show='headings',selectmode='browse');self.plan_tree.grid(row=3,column=0,sticky='nsew')
        for n,title in [('left',CONTRACT['leftEntity']),('right',CONTRACT['rightEntity']),('state','State')]:self.plan_tree.heading(n,text=label(title));self.plan_tree.column(n,width=200)
        actions=ttk.Frame(tab);actions.grid(row=4,column=0,sticky='ew',pady=8)
        self.target=tk.StringVar();self.target_choice=ttk.Combobox(actions,state='readonly',textvariable=self.target,width=24);self.target_choice.pack(side='left',padx=3)
        if PLAN['capabilities']['revise_proposal']:ttk.Button(actions,text='Revise selected assignment',command=self.revise).pack(side='left',padx=3)
        if PLAN['capabilities']['approve_proposal']:ttk.Button(actions,text='Approve proposal',command=self.approve).pack(side='left',padx=3)
        if PLAN['capabilities']['track_completion']:ttk.Button(actions,text='Mark selected complete',command=self.complete).pack(side='left',padx=3)
    def calculate(self):
        dataset=self.save()
        if dataset is None:return
        try:self.selected_job=self.db.enqueue(dataset);self.refresh_jobs();self.start_worker()
        except Exception as e:self.show(e)
    def start_worker(self):
        if self.worker and self.worker.is_alive():return
        def work():
            db=Workflow(self.path)
            try:
                while db.work_one().get('claimed'):pass
            except Exception:pass
            finally:db.close()
        self.worker=threading.Thread(target=work,daemon=True);self.worker.start();self.banner.set('Calculation worker processing durable queued jobs.')
    def refresh_jobs(self):
        old=self.selected_job;self.job_tree.delete(*self.job_tree.get_children())
        for row in self.db.jobs():self.job_tree.insert('','end',iid=row['id'],values=(row['dataset'],row['state'],row['proposal_version']))
        if old and self.job_tree.exists(old):self.job_tree.selection_set(old);self.show_plan()
    def select_job(self,_=None):
        selection=self.job_tree.selection();self.selected_job=selection[0] if selection else None;self.show_plan()
    def show_plan(self):
        self.plan_tree.delete(*self.plan_tree.get_children());self.current_status=None
        if not self.selected_job:return
        state=self.db.status(self.selected_job);self.current_status=state;p=state['proposal'];self.summary.set(f"Dataset {state['dataset']} · {state['state']} · proposal version {state['version']} · scores {p['objectiveValues'] if p else 'pending'}")
        payload=self.db.dataset(state['dataset']);self.target_choice['values']=['Unassigned']+[r['id'] for r in payload[CONTRACT['rightEntity']]]
        if not p:return
        assignments={r['leftId']:r['rightId'] for r in p['assignments']};completed={r['left_identity']:r['state'] for r in state['approvedAssignments']}
        for left in payload[CONTRACT['leftEntity']]:
            ident=left['id'];target=assignments.get(ident,'Unassigned');self.plan_tree.insert('','end',iid=ident,values=(ident,target,completed.get(ident,'proposed' if ident in assignments else 'unassigned')))
    def revise(self):
        try:
            selected=self.plan_tree.selection();state=self.current_status
            if not selected or not state or not self.target.get():raise ValueError('select an original record and a target')
            rows=[r for r in state['proposal']['assignments'] if r['leftId']!=selected[0]]
            if self.target.get()!='Unassigned':rows.append({'leftId':selected[0],'rightId':self.target.get()})
            self.db.revise(state['job'],state['version'],rows);self.refresh_jobs()
        except Exception as e:self.show(e)
    def approve(self):
        try:
            s=self.current_status
            if s and messagebox.askyesno('Approve exact proposal',f"Approve proposal version {s['version']} with scores {s['proposal']['objectiveValues']}?"):
                self.db.approve(s['job'],s['version']);self.refresh_jobs()
        except Exception as e:self.show(e)
    def complete(self):
        try:
            s=self.current_status;selected=self.plan_tree.selection()
            if not selected or not s:raise ValueError('select an approved assignment')
            if messagebox.askyesno('Complete assignment','Mark the selected approved assignment complete?'):self.db.complete(s['job'],selected[0],s['version']);self.refresh_jobs()
        except Exception as e:self.show(e)
    def poll(self):
        if self.worker and not self.worker.is_alive():self.worker=None;self.refresh_jobs();self.banner.set('Background calculation finished or its durable queue is empty.')
        self.root.after(500,self.poll)
    def close(self):self.db.close();self.root.destroy()

def launch(path):
    root=tk.Tk();Window(root,path);root.mainloop()
if __name__=='__main__':
    import argparse;p=argparse.ArgumentParser();p.add_argument('--db',required=True);launch(p.parse_args().db)
