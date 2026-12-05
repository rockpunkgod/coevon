using System.Text;

namespace ArchMap;

/// <summary>
/// A small shop project to look around in before opening one's own. It is written afresh into the program's data folder
/// each time, so whatever is tried in it is gone the next time and nothing of the person's is touched.
/// </summary>
public sealed partial class MainWindow
{
    static readonly (string Path, string Text)[] SampleFiles =
    [
        ("src/orders.py", "def create(data):\n    return data\n\n\ndef total(items):\n    return sum(items)\n"),
        ("src/payments.py", "def pay(order):\n    return order\n\n\ndef settle():\n    return True\n"),
        ("src/refunds.py", "def request(order):\n    return order\n\n\ndef status(refund):\n    return refund\n"),
        ("src/notify.py", "def send(user, text):\n    return text\n"),
        ("web/refund_page.py", "def render(status):\n    return f'<p>{status}</p>'\n"),
        ("docs/arch-map.json", """
        {
          "schema": 2, "project": "示例：小店订单", "summary": "从下单、付款到退款的流程", "version": "示例",
          "lanes": [{"id": "api", "label": "后端"}, {"id": "web", "label": "页面"}],
          "stages": [
            {"id": "A", "name": "下单", "lane": "api", "main": true, "nodes": [
              {"id": "A1", "title": "创建订单", "what": "校验商品和收货地址，生成订单号。", "code": ["src/orders.py:create"]},
              {"id": "A2", "title": "计算金额", "what": "合计商品、运费和优惠。", "code": ["src/orders.py:total"]}]},
            {"id": "B", "name": "付款", "lane": "api", "main": true, "nodes": [
              {"id": "B1", "title": "发起支付", "what": "调用支付网关并记录流水。", "code": ["src/payments.py:pay"], "modules": ["gateway"]},
              {"id": "B2", "title": "对账", "what": "每晚核对支付流水。", "code": ["src/payments.py:settle"], "modules": ["db"]}]},
            {"id": "C", "name": "退款", "lane": "api", "main": true, "nodes": [
              {"id": "C1", "title": "申请退款", "what": "检查订单是否允许退款，写入退款单。", "code": ["src/refunds.py:request"], "modules": ["db"]},
              {"id": "C2", "title": "查询进度", "what": "返回退款单的当前状态。", "code": ["src/refunds.py:status"], "modules": ["db", "gateway"]},
              {"id": "C3", "title": "通知客户", "what": "状态变化时发站内信。", "code": ["src/notify.py:send"], "modules": ["sms"]}]},
            {"id": "D", "name": "客户页面", "lane": "web", "nodes": [
              {"id": "D1", "title": "退款进度页", "what": "展示退款进度。", "code": ["web/refund_page.py:render"]}]}
          ],
          "modules": [
            {"id": "gateway", "name": "支付网关", "kind": "外部服务", "group": "外部服务", "what": "第三方支付接口"},
            {"id": "db", "name": "订单库", "kind": "数据库", "group": "数据", "what": "订单、流水和退款单"},
            {"id": "sms", "name": "消息服务", "kind": "外部服务", "group": "外部服务", "what": "短信和站内信"}
          ],
          "history": []
        }
        """),
    ];

    /// <summary>The sample's folder, inside the window's own data folder.</summary>
    static string SampleRoot => Path.Combine(Model.Engine.LocalBase, "sample", "shop");

    bool openingSample;

    async Task OpenSample()
    {
        if (openingSample) return;
        openingSample = true;
        try
        {
            var root = Path.GetFullPath(SampleRoot);
            // Whatever was tried last time goes, so the sample opens as it was; only this folder, inside the window's own data, is cleared.
            var data = Path.GetFullPath(Model.Engine.LocalBase).TrimEnd(Path.DirectorySeparatorChar) + Path.DirectorySeparatorChar;
            if (!root.StartsWith(data, StringComparison.OrdinalIgnoreCase)) return;
            if (Directory.Exists(root)) Directory.Delete(root, recursive: true);
            foreach (var (path, text) in SampleFiles)
            {
                var file = Path.Combine(root, path.Replace('/', Path.DirectorySeparatorChar));
                Directory.CreateDirectory(Path.GetDirectoryName(file)!);
                await File.WriteAllTextAsync(file, text.Trim() + "\n", new UTF8Encoding(false));
            }
            var map = Path.Combine(root, "docs", "arch-map.json");
            await OpenMap(map);
            // Opening says for itself why it failed; only an opened sample gets the welcome.
            if (Opened(map)) ShowMessage("这是示例项目，可以随便点、随便试。下次打开会恢复原样。");
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            ShowMessage($"示例项目没能打开：{e.Message}", error: true);
        }
        finally { openingSample = false; }
    }
}
