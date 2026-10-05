import {useState} from "react";
import {invoke} from "@tauri-apps/api/core";
import "./App.css";

function App() {
    const [greetMsg, setGreetMsg] = useState("");
    const [selectedMarket, setSelectedMarket] = useState('US');
    const [name, setName] = useState("");

    const [providers, setProviders] = useState([]);
    const [selectedProvider, setSelectedProvider] = useState('');
    const [loadingProviders, setLoadingProviders] = useState(false);
    const [llms, setLlms] = useState([]);
    const [selectedLlm, setSelectedLlm] = useState('');
    const [_, setLoadingLlms] = useState(false);

    async function greet() {
        // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
        setGreetMsg(await invoke("greet", {name}));
    }

    async function f_rustSetMarket(marketStr: string) {
        try {
            let res = await invoke("set_market", {marketStr});
            setSelectedMarket(marketStr)
            alert(`setMarket = ${res} (from setMarket)`);
        } catch (error) {
            console.error("调用 setMarket 失败:", error);
            alert("调用失败: " + (error instanceof Error ? error.message : String(error)));
        }
    }

    async function rust_auth() {
        try {
            let res = await invoke("lb_auth", {});
            alert(`rust_auth = ${res} (from Rust auth)`);
        } catch (error) {
            console.error("调用 auth 失败:", error);
            alert("调用失败: " + (error instanceof Error ? error.message : String(error)));
        }
    };


    async function rustTemperature() {
        try {
            let market = selectedMarket
            let res = await invoke("market_tem", {market});
            alert(`rust_m_tem = ${res} (from rust_m_tem)`);
        } catch (error) {
            console.error("调用 marketTemp 失败:", error);
            alert("调用失败: " + (error instanceof Error ? error.message : String(error)));
        }
    }

    async function loadProviders() {
        setLoadingProviders(true);
        try {
            const result = await invoke("list_ai_providers", {});
            const list = JSON.parse(typeof result === "string" ? result : "");
            setProviders(list);
            setSelectedProvider('');
            setLlms([]);
            setSelectedLlm('');
        } catch (error) {
            console.error("调用 getAllProvider 失败:", error);
            alert("加载 Provider 失败: " + (error instanceof Error ? error.message : String(error)));
        } finally {
            setLoadingProviders(false);
        }
    };

    async function handleProviderChange(e: { target: { value: any; }; }) {
        const provider = e.target.value;
        setSelectedProvider(provider);
        setSelectedLlm('');
        setLlms([]);
        if (!provider) return;
        setLoadingLlms(true);
        try {
            let provider = e.target.value
            const result = await invoke("list_llm_by_provider", {provider});
            const list = JSON.parse(typeof result === "string" ? result : "");
            setLlms(list);
        } catch (error) {
            console.error("调用 getAllLlmByProvider 失败:", error);
            alert("加载 LLM 列表失败: " + (error instanceof Error ? error.message : String(error)));
        } finally {
            setLoadingLlms(false);
        }
    };

    return (
        <main className="container">
            <h1>Welcome to Tauri + React</h1>

            <form
                className="row"
                onSubmit={(e) => {
                    e.preventDefault();
                    greet();
                }}
            >
                <input
                    id="greet-input"
                    onChange={(e) => setName(e.currentTarget.value)}
                    placeholder="Enter a name..."
                />
                <button type="submit">Greet</button>
            </form>
            <p>{greetMsg}</p>
            <h1>当前市场: {selectedMarket}</h1>
            <select value={selectedMarket} onChange={(e) => f_rustSetMarket(e.target.value)}>
                <option value="US">US market</option>
                <option value="HK">HK market</option>
                <option value="CN">CN market</option>
                <option value="SG">SG market</option>
                <option value="Crypto">Crypto market</option>
            </select>
            <button onClick={rust_auth}>rust_auth</button>
            <button onClick={rustTemperature}>market_temperature</button>

            <h1>AI Provider & LLM</h1>
            <button onClick={loadProviders} disabled={loadingProviders}>
                {loadingProviders ? '加载中...' : '加载 Provider 列表'}
            </button>

            {providers.length > 0 && (
                <div style={{marginTop: 10}}>
                    <label>Provider: </label>
                    <select value={selectedProvider} onChange={handleProviderChange}>
                        <option value="">-- 请选择 Provider --</option>
                        {providers.map((p) => (
                            <option key={p} value={p}>{p}</option>
                        ))}
                    </select>
                </div>
            )}

            {llms.length > 0 && (
                <div style={{marginTop: 10}}>
                    <label>LLM: </label>
                    <select value={selectedLlm} onChange={(e) => setSelectedLlm(e.target.value)}>
                        <option value="">-- 请选择 LLM --</option>
                        {llms.map((l) => (
                            <option key={l} value={l}>{l}</option>
                        ))}
                    </select>
                </div>
            )}

            <h1 className="text-3xl font-bold text-blue-500 underline">
                Hello Tailwind!
            </h1>
        </main>
    );
}

export default App;
