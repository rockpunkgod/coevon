#!/usr/bin/env python3
# The real service in the middle; the tasks and the agents' questions are made up, so every state of the task centre can be
# looked at without an account at a model. `LOOKS_SCENE` says which state; `LOOKS_HOST` is the real service.
import json,os,subprocess,sys,threading,time
real=os.environ["LOOKS_HOST"]
p=subprocess.Popen([real]+sys.argv[1:],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
lock=threading.Lock(); S=os.environ.get("LOOKS_SCENE","review")
def out(o):
    with lock: sys.stdout.write(json.dumps(o,ensure_ascii=False)+"\n"); sys.stdout.flush()
def st(s,d): out({"event":"state","scope":s,"data":d})
def usage(t): return {"actions":12,"seconds":190,"text":t,"short":t}
def stage(i,role,state,tone,**k):
    d=dict(id=i,role=role,provider="codex",model="gpt-5.5",effort="high",reviewer="checkout",reviewProvider="manual",state=state,tone=tone,steps=["B1"],files=["web/pay.ts","src/orders.rs"],dependsOn=[],requiredTests=["checkout"],guidance=dict(tone="accent",title="等你审查这个阶段的改动",hint="看过改动和证据后，写下理由再通过或打回。"),expected="review",acceptance=[dict(key="A1",text="支付失败时最多重试两次"),dict(key="A2",text="重试期间按钮不可再点")],usage=usage("12 步 · 3 分"),limits=dict(actions=40,minutes=30))
    d.update(k); return d
diff="diff --git a/web/pay.ts b/web/pay.ts\n--- a/web/pay.ts\n+++ b/web/pay.ts\n@@ -1,4 +1,6 @@\n export function pay(order) {\n-  return post('/api/pay', order)\n+  for (let i = 0; i < 3; i++) {\n+    const r = post('/api/pay', order)\n+    if (r.ok) return r\n+  }\n }\n"
def log_rows():
    src=lambda t,h,tone="neutral":dict(text=t,tone=tone,hint=h)
    return dict(rows=[dict(seq=3,icon="edit",title="修改了 2 个文件",files=["web/pay.ts","src/orders.rs"],moreFiles=0,outcome=dict(tone="success",text="完成"),live=False,time="17:02",fullTime="2026-12-22 17:02",source=src("已核对","由 Coevon 核对过"),facts="edit #3",kind="edit",payload="{\"a\":1}",payloadCut=False,at="2026-12-22T09:02:00Z",code=False),
     dict(seq=2,icon="command",title="运行了测试",detail="npm test -- checkout",code=True,files=[],moreFiles=0,live=True,time="17:01",fullTime="x",source=src("Agent 说","没有人核对","warn"),facts="command #2",kind="command",payload="{}",payloadCut=False,at="2026-12-22T09:01:00Z")],newer=False,older=True,page=1,pages=3)
def task():
    delivered=dict(note="重试两次后仍失败会提示用户。\n\n- 改了 `pay()`\n- 新增 1 个测试",files=["web/pay.ts"],snapshot="s",hasDiff=True)
    t=dict(id="t-1",path="/sample",base="abc1234",attempt=2,phase="等待审查",tone="warn",stamp="st1",title="支付失败时重试两次",changes=dict(files=["web/pay.ts","src/orders.rs"],diff=diff,truncated=False),legacy=False,planBase="abc",next="review",suggested="pay",receipt=False,merged=False,canPrepareRevert=False,
     stages=[stage("pay","支付","等待审查","warn",delivery=delivered,projectTestCount=1),stage("order","订单","未开始","neutral",provider="claude",model="opus",reviewProvider="codex",reviewModel="gpt-5.5",expected=None,startBlocked="要先等「支付」通过",dependsOn=["pay"],steps=["C1"])],
     redlines=dict(state="ready",rows=[dict(title="改动都在允许的文件里",result="passed",tone="success",detail="2 个文件",outside=[]),dict(title="必需测试 checkout",result="passed",tone="success",detail="退出码 0",test="checkout",outside=[])],passed=2,total=2,scope="clean"),
     log=log_rows(),tests={"pay":[dict(name="checkout",status="通过",detail="用时 2 秒",exitCode=0,report="/tmp/x/report.json",hasCommand=True,commandHidden=False,command=json.dumps(dict(program="/usr/bin/python3",args=["-m","pytest","-q"],timeout_seconds=600)),tone="success",builtIn=False)]},
     requirements=[dict(goal="支付更稳：失败时自动重试",version=2,items=["支付失败时最多重试两次"])],acceptance=dict(applies=True,rows=[dict(key="A1",text="支付失败时最多重试两次",status="passed",stages=[dict(stage="pay",role="支付",verdict="passed",reason="看过代码")]),dict(key="A2",text="重试期间按钮不可再点",status="needs_reason",stages=[])]),
     compare=dict(pending=False,planned=["B1","C1"],touched=["B1","D1"],extra=["D1"]),usage=usage("24 步 · 6 分"))
    if S=="accept": t.update(next="accept",phase="可以签收",tone="success")
    if S=="merge": t.update(next="merge",merge=dict(target="main",attempt=2,base="abc",snapshot="sn",files=["web/pay.ts","src/orders.rs"],external=dict(target="/maps/arch.json",diff="+ x\n- y\n",truncated=False)))
    if S=="revert": t.update(next="done",merged=True,phase="已合并",tone="success",canPrepareRevert=True,revert=dict(ready=True,target="main",files=["web/pay.ts"],external=True,conflicts=[],message="撤销：支付失败时重试两次",why="",form="f"))
    if S=="conflict": t.update(next="done",merged=True,phase="已合并",tone="success",revert=dict(ready=False,target="main",files=[],external=False,conflicts=[dict(file="web/pay.ts",commits=[dict(subject="改了按钮",when="昨天")])],message="",why="合并之后又有人改过这些文件",form=None))
    if S=="outside": 
        t["redlines"].update(scope="violated",passed=1); t["redlines"]["rows"][0]=dict(title="改了不允许的文件",result="failed",tone="danger",detail="src/secret.rs",outside=["src/secret.rs"]); t["changes"]["files"].append("src/secret.rs")
    if S=="trial": t.update(trialGoal="让支付失败时自动再试两次，别让客人重新下单",changes=None,redlines=None,next="start"); [s.update(delivery=None,expected=None,acceptance=[]) for s in t["stages"]]; t["stages"][0]["startBlocked"]=None; t["stages"][0]["guidance"]=dict(tone="accent",title="可以开始了",hint="会在单独的副本里改，不动你的代码。")
    if S=="first": t.update(changes=None,redlines=None,next="start"); [s.update(delivery=None,expected=None,acceptance=[]) for s in t["stages"]]; t["stages"][0]["guidance"]=dict(tone="accent",title="可以开始了",hint="会在单独的副本里改，不动你的代码。")
    if S=="running": t.update(phase="实现中",tone="accent",stamp=None,changes=None,running=dict(id="r",label="实现",stage="pay",startedAt=1790000000000,current="正在运行 npm test",stopping=False,stoppable=True))
    if S=="accept" and globals().get("SEEN"): t["acceptance"]["proof"]=dict(revision="r9",snapshot="s9")
    return t
cards=[dict(id="t-1",group="waiting",attempt=2,phase="等待审查",tone="warn",title="支付失败时重试两次",requirements=[dict(goal="支付更稳",version=2)],canUndo=False),dict(id="t-2",group="running",attempt=1,phase="实现中",tone="accent",title="订单列表按时间排序",requirements=[],canUndo=False),dict(id="t-3",group="closed",attempt=1,phase="已合并",tone="success",title="登录页换文案",requirements=[],canUndo=True),dict(id="t-old",group="legacy",attempt=None,phase=None,tone=None,title=None,requirements=[],canUndo=False)]
act=dict(task=False,map="/sample/docs/arch-map.json",note="",busy=False,readOnly=None,questions=[dict(id="q1",at="2026-12-22T09:00:00Z",agent="codex",kind="question",data=dict(question="重试时要不要提示客人？",options=["要，显示“正在重试”","不用"],steps=["B1"]))],
 proposals=[dict(row=dict(id="p1",at="2026-12-22T09:00:00Z",agent="codex",kind="proposal",data=dict(proposal="retry",version=1,steps=["B1"],items=[dict(key="i1",op="set-what",id="B1",what="支付，失败时重试两次")])),queued=False),dict(row=dict(id="p2",kind="approve",data=dict(proposal="old")),queued=False)],functions=["web/pay.ts:retry"],diagnostics=[dict(text="有 1 条记录读不出来",raw="{bad}")],steps=[dict(id="B1",title="付款"),dict(id="C1",title="下单")])
plan=dict(goal="支付失败时自动再试两次，客人不用重新下单",journey=["客人点支付","失败时自动重试","两次都失败才提示"],acceptance=["支付失败时最多重试两次","重试期间按钮不可再点"],alternatives=["只提示，让客人自己再点"],
 work=[dict(title="给支付加重试",detail="在发起支付里最多重试两次。",role="后端",targets=["B1"],writesMap=False,files=["src/payments.py"]),dict(title="重试时按钮变灰",detail="",role="前端",targets=[],writesMap=True,files=[])])
def turn(i,mode,name,user,response,**k):
    t=dict(index=i,mode=mode,modeName=name,user=user,response=response,provider="Codex",requested="gpt-5.5",actual="gpt-5.5",effort="high",failed=False,proposal=False,current=False,version=0,steps=["B1"],files=["src/payments.py"],evidence=["rg retry src","cat src/payments.py"],diff=None,plan=None,requirement=None,usage=None)
    t.update(k); return t
def chat():
    answer="付款在 `src/payments.py` 的 **pay** 里发起。\n\n1. 先查订单金额\n2. 再调用支付网关\n\n```python\ndef pay(order):\n    return gateway.charge(order)\n```\n\n失败时现在*不会*重试。"
    turns=[turn(0,"Ask","提问","支付失败时会发生什么？",answer),turn(1,"Plan","技术方案","失败时自动重试两次","{}",proposal=True,current=True,version=2,plan=plan,diff=[dict(added=True,text="重试期间按钮不可再点"),dict(added=False,text="失败后发短信")])]
    c=dict(mode="Plan",history=True,provider="codex",providerName="Codex",model="gpt-5.5",effort="high",models=["gpt-5.5","gpt-5.5-mini"],efforts=["low","medium","high"],catalog="从本机 Codex 读到 2 个模型",catalogBusy=False,draft="",steps=["B1"],files=["src/payments.py"],feedbackTo=None,page=0,pages=1,turns=turns,live=None,
     context=dict(items=[dict(kind="step",label="B1 发起支付",bytes=420,secret=False),dict(kind="file",label="src/payments.py",bytes=1536,secret=False)],total=1956,limit=262144,access="repo",problem=None))
    if S=="chat-live": c.update(turns=turns[:1],live=dict(user="再看看退款",mode="Ask",provider="Codex",requested="gpt-5.5",actual="",response="退款在 `src/refunds.py`，我正在看它怎么",now="正在读 src/refunds.py",startedAt=int(time.time()*1000)-65000,stopping=False))
    return c
def reader():
    for line in p.stdout:
        try: o=json.loads(line)
        except Exception: continue
        if o.get("event")=="state" and o.get("scope") in ("tasks","task","activity"): continue
        if S.startswith("chat") and o.get("event")=="state" and o.get("scope")=="chat" and o.get("data"): o["data"]=dict(chat(),draft=o["data"].get("draft") or "")
        out(o)
    os._exit(0)
threading.Thread(target=reader,daemon=True).start()
def send_tasks(): st("tasks",dict(error=None,cards=cards,steps={},warnings=[])); 
for line in sys.stdin:
    r=json.loads(line); m=r.get("method")
    if m in ("refreshTasks","openTask","runTask","taskDiff","taskLog","openActivity","actOnActivity","closeActivity","taskInfo","closeTaskInfo","stageDiff","agents","roles") and not (m=="roles" and S!="roles"):
        if m=="refreshTasks": send_tasks()
        if m=="taskDiff": globals().update(SEEN=True); st("task",task())
        if m=="openTask": st("task",task())
        if m=="openActivity": a=dict(act); a["task"]=r["params"]["task"]; st("activity",a)
        if m=="taskInfo": st("taskInfo",dict(title="派工时的提示和设置",text="你是支付模块的开发者…\n"*20,busy=False))
        res=None
        if m=="agents": res=[dict(scope="本项目",who="Codex",role="支付",state="运行",source="Codex 会话",time="刚刚",activity="正在改 pay.ts",steps=["B1"],reportedModel="gpt-5.5",configuredModel="",task="t-1")]
        out({"id":r["id"],"result":res}); continue
    p.stdin.write(line); p.stdin.flush()
