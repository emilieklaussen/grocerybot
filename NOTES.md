# Grocery Bot notes

Running log of what was tried, what worked, and the scores behind each decision.
Online games use the daily allowance (50/day); offline benchmarks do not.

## Working rules (from the user)

- Do not test the user's own ideas in the simulator unless the user explicitly asks for it (2026-11-22).
  One recorded replay on the replay page so the user can see the idea is fine; no multi-seed benchmarks.

## Online games (recorded on grocerybot.no)

| Date (UTC) | Store | Bot version | Score | Trucks | Items | Notes |
|---|---|---|---|---|---|---|
| 2026-10-28 | Easy | starter (`5793ba2`) | **145** | 17 | 60 | First game; rank #160 afterwards. Run id `5d6a5330-4af5-4479-a401-d95b01cbce02` |
| 2026-10-28 | Medium | `a67cf37` | **201** | 22 | 91 | Run id `f4f56021-2ae7-421c-bf05-2ff96cb2ad51` (offline mean 195.5) |
| 2026-10-28 | Hard | `a67cf37` | **203** | 22 | 93 | Run id `f8521d4d-a249-4693-a352-f9c8c2ab7de4` (offline mean 230.3) |
| 2026-10-28 | Expert | `a67cf37` | **228** | 22 | 118 | Run id `c72c88cb-8470-4345-9078-d101a5a01a13` (offline mean 227.3) |
| 2026-10-28 | Nightmare | `a67cf37` | **518** | 49 | 273 | Run id `f8e0db35-dd10-48eb-bb6c-4a275c667a89` (offline mean 534.5); rank #128 afterwards |
| 2026-10-28 | Nightmare | `338a8e0` | **514** | 48 | 274 | Run id `94330929-ed4d-482e-b352-4d40d8282de7` |
| 2026-10-28 | Expert | `338a8e0` | **229** | 22 | 119 | Run id `bd647b2d-4b5b-4698-89d5-883a05e1f542` |
| 2026-10-28 | Hard | `338a8e0` | **240** | 27 | 105 | Run id `17710792-e2aa-4e73-9883-725e2346a19e` |
| 2026-10-28 | Medium | `338a8e0` | **203** | 22 | 93 | Run id `ef5f4e01-280a-46ea-9ca6-5fbaf7a58cde` |
| 2026-10-28 | Easy | `338a8e0` | **141** | 16 | 61 | Run id `1c5d7ffb-c894-4b17-a734-37cfeb434888` |
| 2026-10-28 | Nightmare | `338a8e0` | **570** | 53 | 305 | Run id `36bb03ff-97c9-4264-9374-bf8089f913f4` |
| 2026-10-28 | Expert | `338a8e0` | **213** | 21 | 108 | Run id `60fd933b-7790-4e6a-ac6a-dbb33cdd9b7d` |
| 2026-10-28 | Hard | `338a8e0` | **228** | 24 | 108 | Run id `aaced548-396f-49d6-9bd7-50b42e325ef9` |
| 2026-10-28 | Medium | `338a8e0` | **186** | 20 | 86 | Run id `22304611-5356-40ab-898b-9782e4344e80` |
| 2026-10-28 | Easy | `338a8e0` | **147** | 17 | 62 | Run id `eb3423f4-f208-4e0a-b24e-ce596d8b26cf` |
| 2026-10-28 | Nightmare | `338a8e0` | **559** | 52 | 299 | Run id `e3fbac76-098f-46d8-ad95-083f810c3e49` |
| 2026-10-28 | Expert | `338a8e0` | **229** | 22 | 119 | Run id `56934ac6-598c-4f28-b319-a88d98d81eec` |
| 2026-10-28 | Hard | `338a8e0` | **211** | 23 | 96 | Run id `2085f338-5e93-4e35-abf7-135a142661f0` |
| 2026-10-28 | Medium | `338a8e0` | **190** | 20 | 90 | Run id `6c155cfb-5fcd-47df-93b3-23d347cb4b08` |
| 2026-10-28 | Easy | `338a8e0` | **170** | 20 | 70 | Run id `f7e5eaff-2bfa-4c92-beaa-0c2dd85de19c` |
| 2026-10-29 | Nightmare | `c026274` | – | – | – | Started, then interrupted when the play loop was stopped (attempt used, no result) |
| 2026-10-29 | Easy | `c026274` | **144** | 17 | 59 | Run id `e81415f1-8edb-4342-b64d-b892525d9703` |
| 2026-10-29 | Medium | `c026274` | **237** | 26 | 107 | Run id `bf03d3c5-37b9-498c-bb02-f6a84eea1b64` |
| 2026-10-29 | Hard | `c026274` | **229** | 25 | 104 | Run id `be78ef51-596a-4e8b-971f-5de8f5b5b999` |
| 2026-10-29 | Expert | `c026274` | **252** | 24 | 132 | Run id `b830e152-bb71-4f39-956b-4d1f5b6cabbb` |
| 2026-10-29 | Nightmare | `c026274` | **624** | 58 | 334 | Run id `b16f1983-5036-452c-bf53-83b5b0e58927` |
| 2026-10-29 11:29 | Nightmare | `e73130e` | **630** | 61 | 325 | Run id `4156a72a-24e5-436d-a489-a865420fa0f4` |
| 2026-10-29 11:33 | Expert | `e73130e` | **239** | 23 | 124 | Run id `6ab93cea-bc5f-4c73-b433-45e7f5a20020` |
| 2026-10-29 11:37 | Hard | `573f330` | **247** | 27 | 112 | Run id `0eb4f7ef-19a2-4012-806b-33f40789c819` |
| 2026-10-29 11:41 | Medium | `573f330` | **206** | 23 | 91 | Run id `018aec0e-1ce7-4fb6-98ce-b1917ade5a46` |
| 2026-10-29 11:46 | Nightmare | `573f330` | **605** | 56 | 325 | Run id `be73f532-eb5a-4c75-8ad2-828116ed63d4` |
| 2026-10-29 11:50 | Expert | `e69ad30` | **236** | 23 | 121 | Run id `869b54f7-a9b0-47fa-b9da-0e3db01623f8` |
| 2026-10-29 11:55 | Hard | `e69ad30` | **262** | 30 | 112 | Run id `0d034cc4-5e44-4f58-857b-4010702e4015` |
| 2026-10-29 11:58 | Medium | `e69ad30` | **243** | 27 | 108 | Run id `d0147f42-55c7-4026-883f-050f8d03440e` |
| 2026-10-29 12:02 | Easy | `e69ad30` | **179** | 21 | 74 | Run id `2ae6274e-51f3-4a8c-a2f2-9ed1e5cc3a95` |
| 2026-10-29 12:07 | Nightmare | `e69ad30` | **663** | 62 | 353 | Run id `0699978c-26e1-435d-8a3c-6391974ce58b` |
| 2026-10-29 12:11 | Expert | `e69ad30` | **251** | 24 | 131 | Run id `6a4db877-17d5-485d-b107-d7e55631b50f` |
| 2026-10-29 12:15 | Hard | `e69ad30` | **221** | 24 | 101 | Run id `676e3326-a11f-40b9-a795-9d15dd49982a` |
| 2026-10-29 12:20 | Medium | `e69ad30` | **212** | 23 | 97 | Run id `f3273fb8-51e8-476f-bc41-968229187446` |
| 2026-10-29 12:25 | Nightmare | `e849835` | **605** | 57 | 320 | Run id `7306dd81-c89a-402a-9d28-544d6725f48a` |
| 2026-10-29 12:29 | Expert | `e849835` | **233** | 23 | 118 | Run id `e13c0bf0-6e2d-402c-9cf4-e2335e0b5c5a` |
| 2026-10-29 12:33 | Hard | `e849835` | **240** | 27 | 105 | Run id `71629e12-3c95-415d-9941-23c1514b7932` |
| 2026-10-29 12:37 | Medium | `e849835` | **217** | 23 | 102 | Run id `79b4e0d9-be47-4d43-9cba-547883f04b8b` |
| 2026-10-29 12:41 | Easy | `e849835` | **178** | 21 | 73 | Run id `31153de9-862a-47ae-9e93-fc85c0eeb7a6` |
| 2026-10-29 12:46 | Nightmare | `e849835` | **577** | 54 | 307 | Run id `3d49bdee-68d1-4e99-88ca-873549ffee6e` |
| 2026-10-29 12:50 | Expert | `9da9b72` | **270** | 26 | 140 | Run id `68ab7ada-ea98-432f-89e0-5bc98bb1d599` |
| 2026-10-29 12:54 | Hard | `9da9b72` | **241** | 26 | 111 | Run id `7bbc3327-bb45-48bc-a100-47a20c469b05` |
| 2026-10-29 12:58 | Medium | `9da9b72` | **218** | 24 | 98 | Run id `4769f3f3-a75b-4461-a64b-d68aed98e5d3` |
| 2026-10-29 13:03 | Nightmare | `e26cbb3` | **626** | 60 | 326 | Run id `b02d6d9c-e63b-4fc9-9288-02cbc690fc16` |
| 2026-10-29 13:07 | Expert | `b2f7063` | **279** | 27 | 144 | Run id `c6de4a1f-9e7d-4718-a4c4-f869ab686096` |
| 2026-10-29 13:11 | Hard | `b2f7063` | **239** | 26 | 109 | Run id `00c1af9b-0907-4d57-99b7-cf20f4cb35a2` |
| 2026-10-29 13:15 | Medium | `b2f7063` | **245** | 27 | 110 | Run id `f366e8b1-abbe-4a7a-a5c6-18b67b2f2dbf` |
| 2026-10-29 13:19 | Easy | `7b0f3de` | **171** | 20 | 71 | Run id `ca07aa4f-206f-4da0-89df-32534fef4167` |
| 2026-10-29 13:24 | Nightmare | `7b0f3de` | **622** | 59 | 327 | Run id `a91c1145-e7fe-4436-a900-b719308d8804` |
| 2026-10-29 13:36 | Nightmare | `7b0f3de` | **662** | 62 | 352 | Run id `4de58c32-db6d-4093-bef0-38b19405db4f` |
| 2026-10-29 13:40 | Expert | `fb1ba4c` | **276** | 26 | 146 | Run id `0d508cce-c50d-4464-895d-2680d50092ce` |
| 2026-10-29 13:44 | Hard | `8d3e400` | **266** | 29 | 121 | Run id `723ce2a4-f1b3-4cd3-89cd-2758f6821fd4` |
| 2026-10-29 13:48 | Medium | `8d3e400` | **217** | 24 | 97 | Run id `428fedf5-8bde-4b06-9ad3-a3821cdf4c52` |
| 2026-10-29 13:53 | Nightmare | `221c763` | **604** | 56 | 324 | Run id `1679faba-c6ba-4cd7-97d6-2a2cb21f2dd9` |
| 2026-10-29 13:57 | Expert | `f9eed22` | **275** | 28 | 135 | Run id `6271e878-a89f-4ec1-b209-179ef844b075` |
| 2026-10-29 14:01 | Hard | `f9eed22` | **266** | 29 | 121 | Run id `31e573f9-dab7-42f3-be30-2c443749e75b` |
| 2026-10-29 14:05 | Medium | `12ae0a7` | **218** | 24 | 98 | Run id `441e1a8e-3b0c-449f-ae6e-c3d936a4aeec` |
| 2026-10-29 14:09 | Easy | `12ae0a7` | **188** | 22 | 78 | Run id `c0ef3ea7-6440-4f3f-98cc-dfa4134a23fa` |
| 2026-10-29 14:14 | Nightmare | `12ae0a7` | **624** | 59 | 329 | Run id `b4d6921e-dc67-4c9d-8c06-e70aad849b1b` |
| 2026-10-29 14:18 | Expert | `be494ea` | **275** | 27 | 140 | Run id `ef665441-0cca-4a27-843b-4a26740d65c2` |
| 2026-10-29 14:22 | Hard | `337650a` | **261** | 28 | 121 | Run id `9779d5b4-20cb-47d8-a037-e3bd69dba015` |
| 2026-10-29 14:26 | Medium | `337650a` | **233** | 25 | 108 | Run id `fb67f0d6-335e-4a85-9781-7ea9a0a74de2` |
| 2026-10-29 14:31 | Nightmare | `337650a` | **618** | 59 | 323 | Run id `33a8fbf1-d869-41bc-aefd-6a12da38e57f` |
| 2026-10-29 14:35 | Expert | `337650a` | **280** | 28 | 140 | Run id `6f424337-adea-425a-b4d5-750350222ede` |
| 2026-10-29 14:39 | Hard | `337650a` | **257** | 29 | 112 | Run id `463084be-1cdd-46dd-aa6f-087022b9f437` |
| 2026-10-30 11:47 | Nightmare | `ca68cf6` | **623** | 58 | 333 | Run id `a526eeab-1f85-421e-91ea-8d00afd62c9e` (174s; ran alongside a simulator job — CPU contention) |
| 2026-10-30 11:50 | Nightmare | `ca68cf6` | **608** | 58 | 318 | Run id `bb00b855-ba86-42bf-9e49-1d6e247818c7` (165s; ran alongside a simulator job — CPU contention) |
| 2026-10-30 11:53 | Nightmare | `ca68cf6` | **635** | 59 | 340 | Run id `69abe44f-c901-4ef6-8caa-0dce06305b3e` (175s; ran alongside a simulator job — CPU contention) |
| 2026-10-30 12:48 | Nightmare | `2679b74` | **688** | 65 | 363 | Run id `7d897cbf-69bc-483f-b105-73b3c3275cbd` (176s, idle CPU) |
| 2026-10-30 12:51 | Nightmare | `2679b74` | **626** | 58 | 336 | Run id `b5ae3463-614b-4ca7-b639-bed40b233ac9` (167s, idle CPU) |
| 2026-10-30 12:54 | Nightmare | `2679b74` | **625** | 58 | 335 | Run id `f41a2b29-242e-4971-afc2-3773c30d52e3` (178s, idle CPU) |
| 2026-10-30 12:57 | Nightmare | `f087a25` | **664** | 64 | 344 | Run id `fa16b282-614c-4252-9e66-ab74a959dc1f` (179s, idle CPU) |
| 2026-10-30 13:39 | Nightmare | `5672298` | **626** | 59 | 331 | Run id `c83eb23f-135d-4b0c-85d8-b5ba7a8a713b` (181s, idle CPU) |
| 2026-10-30 13:42 | Nightmare | `5672298` | **635** | 60 | 335 | Run id `376b8561-18a3-42a3-a3de-8b95ef197cb4` (172s, idle CPU) |
| 2026-10-30 13:45 | Nightmare | `5672298` | **651** | 61 | 346 | Run id `cfacb99b-dded-4831-a156-0a794b54c002` (177s, idle CPU) |
| 2026-10-30 13:48 | Nightmare | `5672298` | **637** | 59 | 342 | Run id `31d2fcd5-2009-487d-8230-88575ae7bfe8` (182s, idle CPU) |
| 2026-10-30 18:09 | Easy | `9bef299` | **196** | 23 | 81 | Run id `c4b82c90-47de-4a3e-b4b8-5b0efe9039ae` |
| 2026-10-30 18:10 | Easy | `9bef299` | **188** | 22 | 78 | Run id `3d7d772a-841d-4724-b6be-771cdabc21eb` |
| 2026-10-30 18:11 | Easy | `9bef299` | **186** | 22 | 76 | Run id `eeeeace2-6f63-4be4-958b-3fc7ab453b83` |
| 2026-10-30 18:13 | Easy | `9bef299` | **172** | 20 | 72 | Run id `6e24661d-d9ff-4881-841a-8f85934d0d8d` |
| 2026-10-30 18:14 | Easy | `9bef299` | **167** | 19 | 72 | Run id `059b8486-c2d9-43d8-a473-81f4d2b3ef7e` |
| 2026-10-30 19:03 | Easy | `2548b14` | **181** | 21 | 76 | Run id `fe85fd1e-8edc-44c8-917f-b7de955afeaa` |
| 2026-10-30 19:04 | Easy | `2548b14` | **180** | 21 | 75 | Run id `4654e4e5-bae9-4ac5-b9fe-58d2496e7307` |
| 2026-10-30 19:05 | Easy | `2548b14` | **180** | 21 | 75 | Run id `e014f5ac-5083-4730-ad08-987c95d5ad78` |
| 2026-10-30 19:07 | Easy | `2548b14` | **184** | 22 | 74 | Run id `5722f349-7737-432e-9898-4d735255f29d` |
| 2026-10-30 19:08 | Easy | `2548b14` | **188** | 22 | 78 | Run id `1fc9a6c6-6b9d-4e73-9e09-7bbf7fd4be79` |
| 2026-10-30 19:09 | Easy | `2548b14` | **180** | 21 | 75 | Run id `45af336e-083c-4cab-911c-33457e0489ce` |
| 2026-10-30 19:11 | Easy | `2548b14` | **184** | 22 | 74 | Run id `a62f7cd3-b004-4509-ab3e-e39b0fb16a73` |
| 2026-10-30 19:12 | Easy | `2548b14` | **194** | 23 | 79 | Run id `aa4d4550-d9ec-43fc-840f-b815a3ee4035` |
| 2026-10-30 19:13 | Easy | `2548b14` | **180** | 21 | 75 | Run id `f2ee67e2-8253-4899-baf4-52c921126fae` |
| 2026-10-30 19:15 | Easy | `2548b14` | **188** | 22 | 78 | Run id `06dde8f4-d1c3-4ec2-b8ef-c35507f24f00` |
| 2026-10-30 19:16 | Easy | `2548b14` | **178** | 21 | 73 | Run id `6560c5f8-5daa-448d-ab53-969072e21f32` |
| 2026-10-30 19:17 | Easy | `2548b14` | **185** | 22 | 75 | Run id `01e9037f-de02-40e8-b4b9-792b90d176c6` |
| 2026-10-30 19:18 | Easy | `2548b14` | **184** | 22 | 74 | Run id `0759849f-bc90-4065-87a2-249fcc39ee33` |
| 2026-10-30 19:20 | Easy | `2548b14` | **179** | 21 | 74 | Run id `9769084b-92b1-41b3-91e4-4f08fdbb4e05` |
| 2026-10-30 19:21 | Easy | `2548b14` | **185** | 22 | 75 | Run id `6741ef0c-ddc6-4606-8790-ecd02ccda201` |
| 2026-10-30 19:22 | Easy | `2548b14` | **180** | 21 | 75 | Run id `54dfe9e8-05a2-4788-ae0d-8f76c54b8667` |
| 2026-10-30 19:23 | Easy | `2548b14` | **189** | 22 | 79 | Run id `bd3b05f3-4e97-4cd8-88ec-fd0856d20936` |
| 2026-10-30 19:25 | Easy | `2548b14` | **188** | 22 | 78 | Run id `3f2a173a-8915-4f3d-84a7-63714e1ea0ed` |
| 2026-10-30 19:26 | Easy | `2548b14` | **186** | 22 | 76 | Run id `81fb56d2-ccfd-4310-8bff-c0cad60e8b5e` |
| 2026-10-30 19:27 | Easy | `2548b14` | **179** | 21 | 74 | Run id `569069d0-da06-4b1f-b45b-711361ea121e` |
| 2026-10-30 20:30 | Medium | dedicated (A/B) | **240** | 27 | 105 | Run id `dfd915ca-700e-4eff-baf2-0d9ec4614214` |
| 2026-10-30 20:31 | Medium | current `2548b14` | **231** | 25 | 106 | Run id `c9140af0-82b2-4eee-adf7-41dcd48d5560` |
| 2026-10-30 20:32 | Medium | dedicated (A/B) | **218** | 24 | 98 | Run id `5d0b2986-4bfc-48f2-9446-c51205a77715` |
| 2026-10-30 20:34 | Medium | current `2548b14` | **189** | 21 | 84 | Run id `b14a3bd1-4b9e-4703-a38c-4c52e78e32e6` |
| 2026-10-30 20:35 | Medium | dedicated (A/B) | **222** | 25 | 97 | Run id `1d4b599e-ad92-495b-b485-8d67267e6351` |
| 2026-10-30 20:36 | Medium | current `2548b14` | **217** | 24 | 97 | Run id `8ea20517-31df-4977-b9b1-56ad4ee491bb` |
| 2026-10-30 20:37 | Medium | dedicated (A/B) | **221** | 24 | 101 | Run id `cdef9947-9f05-4210-9813-f7eed4c30673` |
| 2026-10-30 20:39 | Medium | current `2548b14` | **209** | 24 | 89 | Run id `b3cb28f0-4938-4d4b-8738-9c3d358febb4` |
| 2026-10-30 20:40 | Medium | dedicated (A/B) | **215** | 23 | 100 | Run id `bcefa48a-71b4-425c-8566-26102b7dcd2a` |
| 2026-10-30 20:41 | Medium | current `2548b14` | **246** | 27 | 111 | Run id `ff6b7d8c-bf79-4173-9528-4b5f47145706` |
| 2026-10-30 20:42 | Medium | dedicated (A/B) | **246** | 27 | 111 | Run id `2f8805c9-7fdd-4fc5-8390-43ede2815580` |
| 2026-10-30 20:44 | Medium | current `2548b14` | **231** | 25 | 106 | Run id `f6fb9b88-5411-4fa6-a272-dbbeb01128d4` |
| 2026-10-30 20:45 | Medium | dedicated (A/B) | **247** | 27 | 112 | Run id `227fc9f3-447b-4bc0-a189-597aa1806390` |
| 2026-10-30 20:46 | Medium | current `2548b14` | **210** | 22 | 100 | Run id `9d60bc86-1b0c-4f26-b851-144f8fa8298e` |

Best per store (2026-10-30 21:00 UTC): Easy 196 · Medium **247** · Hard 266 · Expert 280 · Nightmare 688 | total **1677** | rank #97. Daily allowance used (50/50).

Leaderboard #1 per store on 2026-10-29: Easy 216 · Medium 348 · Hard 354 · Expert 389 · Nightmare 1020 (overall #1: 2308). Gap to #1 overall: 785.

## Offline benchmarks

Unless noted: mean of 6 games per store (`standard-v1` + `evaluation-v1`, 3 each).
Measure with the helper script described below, or with
`grocerybot benchmark --suite standard-v1 --compare baseline`.

| Version | Easy | Medium | Hard | Expert | Nightmare | Sum |
|---|---|---|---|---|---|---|
| Starter bot (standard-v1 only, 3 games) | 140 | 152.7 | 150.3 | 112.3 | 199 | 754.3 |
| Starter bot (evaluation-v1 only, 3 games) | 146.7 | 163.7 | 139 | 119 | 197.3 | 765.7 |
| `2d1d87e` staging + starvation priority | 145.2 | 193.7 | 207.5 | 209.7 | 454.0 | 1210.0 |
| `29e09b6` sticky carried-item commitments | 144.2 | 196.5 | 216.0 | 205.2 | 487.2 | 1249.0 |
| `0a4ba28` parking away from shelves + bay-row tax 0.5 | 143.8 | 195.5 | 229.5 | 223.7 | 516.5 | 1309.0 |
| `a67cf37` leave staging 14 rounds early (**current**) | 143.8 | 195.5 | 230.3 | 227.3 | 534.5 | **1331.5** |

Per-round decision time (Nightmare): ~7 ms mean, ~105 ms worst. Limit: 2 s per round, 5 min per game.

### Local simulator (`tools/sim.py`, Phase 1)

Validated by replaying all 5 recorded online games (recorded actions in, states compared):
**0 mismatches over 1,695 rounds**, and all five final scores reproduce exactly (145, 201, 203, 228, 518).
Orders: size uniform in the documented range, types uniform over the store's products (matches
recorded frequencies). Trip time uniform in the documented range; `rounds_until_back` on leaving = trip + 2.

```bash
python3 tools/sim.py validate ~/.local/share/grocerybot/runs/*.jsonl
```
```bash
python3 tools/sim.py run --seeds 1-50 --jobs 4
```

50-seed baseline for `a67cf37` (95% interval on the mean ≈ 2 × standard error):

| Store | Mean | SD | ±95% | Min | Max | Worst reply |
|---|---|---|---|---|---|---|
| Easy | 144.0 | 7.4 | 2.1 | 125 | 156 | 3 ms |
| Medium | 196.9 | 11.8 | 3.3 | 168 | 219 | 7 ms |
| Hard | 218.6 | 12.8 | 3.6 | 180 | 253 | 21 ms |
| Expert | 217.6 | 10.9 | 3.1 | 189 | 240 | 71 ms |
| Nightmare | 529.2 | 22.8 | 6.4 | 475 | 588 | 153 ms |
| **Sum** | **1306.4** | | | | | |

A change counts as real when it moves a store's 50-seed mean by more than about twice the ±95% figure.
50 seeds × 5 stores takes ~95 s on 4 cores.

### Phase 2 — paper-based movement (2026-10-29)

Two lifelong-MAPF papers were tried; both are in `bot.py` behind switches that are **off by default**.

1. **PIBT** — Okumura, Machida, Défago, Tamura, *Priority Inheritance with Backtracking for Iterative
   Multi-agent Path Finding*, IJCAI 2019 / AIJ 2022 (arXiv:1901.11282). Implemented as
   `Brain.plan_pibt` (`GB_MOVER=pibt`), adapted to ID-order moves (a bot may follow only a
   lower-ID bot into a vacated cell; higher-ID blockers are pushed and followed next round).
   Result (4 seeds): Easy 147, Medium 179, Hard 145, Expert 76, **Nightmare 24** vs ~540 with
   windowed A*. One-step planning cannot resolve opposing traffic on the 1-wide bay row
   (agents must duck into side aisles several steps ahead), and ID-order breaks many push chains.
   **Not used.**
2. **Guidance graph** — Zhang, Jiang, Bhatt, Nikolaidis, Li, *Guidance Graph Optimization for
   Lifelong Multi-Agent Path Finding*, IJCAI 2024 (arXiv:2402.01446). Implemented as direction-dependent
   extra edge costs in A* (`Store.build_guidance`): alternating 1-wide aisles (`GB_GUIDE_AISLE`,
   `GB_GUIDE_FLIP`), keep-right lanes in 2-wide aisles (`GB_GUIDE_LANE`), paired rows (`GB_GUIDE_ROW`).
   Paired results, 20 seeds, vs current bot:

   | Setting | Medium | Hard | Expert | Nightmare |
   |---|---|---|---|---|
   | aisle 1.0 | +2.2 | **−8.8** | +2.0 | **−16.1** |
   | aisle 1.0, flipped | −5.6 | −3.5 | 0 | **−16.8** |
   | lane 1.0 | −2.6 | **−8.9** | **−5.6** | −10.3 |
   | row 1.0 | −3.6 | −2.3 | +1.8 | +0.8 |
   | aisle / row / lane 0.3 | −2.6…−0.5 | −5.1…+1.3 | −0.1…+3.1 | −7.5…+1.9 (all within noise) |

   Hand-designed lanes hurt; small weights are noise. The paper's gains come from dense,
   congestion-bound warehouses; here travel is only 1.2–1.4× shortest path (`tools/diag.py`),
   so there is little congestion left to remove. Optimizing per-edge weights (the paper's
   CMA-ES approach) is possible with `tools/sim.py` but looks low-value. **Not used.**

**Conclusion:** the remaining loss is in task assignment and truck timing, not movement:
trucks wait 20–30 rounds after docking for their last item (`tools/lastitem.py`). Next work
should target that (e.g. completion-time-aware assignment from the pickup-and-delivery
literature), not path finding.

### Phase 2 — regret-insertion item assignment (2026-10-29) — **enabled**

Paper: Chen, Alonso-Mora, Bai, Harabor, Stuckey, *Integrated Task Assignment and Path Planning for
Capacitated Multi-Agent Pickup and Delivery*, IEEE RA-L 2021 (arXiv:2110.14891): marginal-cost
insertion of tasks into capacitated robot routes, regret-ordered (RMCA), improved by Large
Neighbourhood Search. Implemented as `RegretAssigner` in `bot.py` with our own objective:
sum over trucks of the round the last unit arrives + 0.1 × every unit's arrival + 400 per
unassigned unit. Warm-started from last round's plans; 8 nearest bots per unit; LNS
destroy-3-random/repair until a 0.15 s per-round budget. Used on Medium–Nightmare
(`REGRET_MIN_BOTS = 3`); Easy keeps the rate assigner (−0.5 ± 3.9, no gain).

Also reviewed another participant's public bot, github.com/aleamu27/grocerybot (tour auction
over all ≤3-item combinations, WHCA*/CBS router, CMA-ES-tuned guidance). It has no license,
so only ideas were taken, not code.

Paired simulator results vs the rate assigner:

| Store | Seeds 1–30 | Held-out 201–215 |
|---|---|---|
| Easy | −0.5 ± 3.9 (not used) | — |
| Medium | **+19.2 ± 5.1** | **+18.1 ± 5.5** (196.5 → 214.6) |
| Hard | **+33.4 ± 6.3** | **+34.0 ± 8.8** (212.4 → 246.4) |
| Expert | **+30.0 ± 4.7** | **+33.1 ± 8.6** (219.1 → 252.2) |
| Nightmare | **+73.9 ± 17.4** (19 seeds) | **+81.0 ± 17.6** (539.3 → 620.3) |

No timeouts or errors; worst reply 232 ms (limit 2 s). Cost: ~0.15 s per round, ≈75 s of
thinking per 500-round Nightmare game (limit 5 min).

**Lesson:** a global assignment that minimises truck completion time beats per-bot greedy
jobs by a wide margin. Earlier "spread work across more bots" experiments failed because
they changed job sizes blindly; this one decides who carries what from the objective.

### Pickup-and-delivery stop insertion (2026-10-29) — **enabled**

Closer to Chen et al. (arXiv:2110.14891): routes are stop sequences; a unit's pickup and its
truck's load stop are inserted at the best positions (capacity checked at every stop), so a bot
can unload at a docked truck before picking for another. Diagnosis before: at docking 95% of a
truck's units were already carried (median 7 cells away) yet orders waited a median 23 rounds,
because "all picks before all loads" made carriers detour first (`tools/atdock.py`).
Paired Nightmare: +17.1 ± 15.6 (seeds 301–312), +14.4 ± 17.4 (313–324); Hard −0.6 ± 8.4,
Expert +2.0 ± 10.0.

### Easy: exact lookahead planner (2026-10-29) — **enabled**

`SoloPlanner` in `bot.py`: depth-5 search over stop sequences (pick a type at a specific
shelf-side cell, or load at a truck) using every truck's known order, scored by points per
round. Key layout fact: cells in Easy's middle aisle reach two products at once and are 3
steps from a bay, so short pick-pick-pick-load loops dominate (theoretical ~215, = leaderboard #1).
Paired, seeds 1–12: **151.1 → 181.6 (+30.5 ± 5.9)**. ~60 ms per round.

### Anticipatory stocking (2026-10-29) — not used

Idea from Bent & Van Hentenryck, *Scenario-Based Planning for Partially Dynamic Vehicle Routing
with Stochastic Customers*, Operations Research 52(6), 2004, and Ghiani, Manni, Quaranta, Triki,
*Anticipatory Algorithms for Same-Day Courier Dispatching*, Transportation Research E 45(1), 2009:
use the known demand distribution (item types are uniform) to pre-position stock with idle bots.
Paired, seeds 301–312:

| STOCK / per type | Hard | Expert | Nightmare |
|---|---|---|---|
| 1 / 1 | −6.9 ± 8.1 | +7.6 ± 10.1 | −5.5 ± 17.6 |
| 2 / 1 | **−9.4 ± 6.7** | +3.8 ± 4.9 | −9.9 ± 10.1 |
| 2 / 2 | −8.2 ± 9.7 | +5.1 ± 5.8 | **−26.4 ± 10.1** |

Stocked bots lose capacity and crowd the area near the bays. Off (`STOCK = 0`).

### Central parking for idle bots (2026-10-29) — **enabled on Expert/Nightmare**

Idle bots wait at the parking cells with the smallest mean distance to all shelf-side cells
instead of the nearest parking cell (idle-vehicle positioning toward expected demand:
Ichoua, Gendreau, Potvin, *Exploiting Knowledge About Future Demands for Real-Time Vehicle
Dispatching*, Transportation Science 40(2), 2006). Paired, seeds 501–508:
Hard −1.2 ± 15.0, **Expert +28.8 ± 8.2**, Nightmare +19.6 ± 23.2. Larger assigner budget
(0.3 s): Expert −2.9, Nightmare −4.9 (not used).

### Other participants and the leaderboard (2026-10-29)

- **Leaderboard #1 is likely from an older ruleset.** The championship rules
  (https://2026.ainm.no/rules, pre-competition Feb 20 – Mar 16, 2026) describe a game with
  *drop-off zones* (Nightmare: 3), scored on items delivered, 300 games/day. Today's game uses the
  `trucks` ruleset (trucks leave for 8–27 rounds after each order). The top entries (Nightmare
  ~1000–1020, several with the `nmiai_2026` badge and 500–1000 games) most likely carry
  scores from that earlier game. The game source linked from the site
  (github.com/astar-as/grocery-bot) is not public, so this can't be confirmed.
  Under truck rules our ceiling estimate for Nightmare is ~1300 only if every truck filled instantly.
- **aleamu27/grocerybot** (public, no license; ideas only): tour auction over all ≤3-item tours
  with 1.25× hysteresis, WHCA* + local CBS, CMA-ES-tuned guidance graph (Nightmare +33),
  rollout planner on Easy (+20) and Medium (+16), central parking for idle bots (Nightmare +16).
  Reported starter→v5 means: 144→153 / 161→211 / 150→241 / 118→256 / 208→590.
- **uggi.no recap** (https://uggi.no/blog/nm-i-ai-2026): no Grocery Bot techniques; general
  lesson "simple + strong beats complex + weak".
- **Tried from these ideas:** multi-bot sequential lookahead for Medium (≈ regret assigner, no gain),
  busy-time weight in the assigner objective (Medium +10 ± 15, Hard −3…−14: not used).

### Session summary 2026-10-29 (4-hour autonomous run)

Enabled today (all paired-tested in `tools/sim.py`): regret-insertion assignment
(Chen et al. 2021), stop-insertion routes, Easy lookahead planner, central parking on
Expert/Nightmare (Ichoua et al. 2006). Ranked total went 1412 → 1642 (rank #122 → #101).
Rejected today: PIBT, guidance-graph lanes, anticipatory stocking, multi-bot lookahead,
busy-time weight, LNS destroy-5 / destroy-worst, load-cell booking, ready-cap, weaker
warm start, NEAREST 4/10, ARRIVAL_W 0.03/0.3, ROW_TAX 0.25/1.0, STAGE_MARGIN 20,
HORIZON 12/24, Easy depth 6. The current settings look like a local optimum for these knobs;
further gains need a structurally new component (rollout, see Next plans 1 and 3).

## Nightmare plan (from 2026-10-29; Nightmare is the focus from now on)

**Lever:** each truck cycles ~22 rounds away (15–25 trip + leaving + arriving) plus D rounds
docked waiting for its last items. With 6 trucks over 500 rounds,
orders ≈ 6 × 500 / (22 + D). Today D ≈ 29 (median 25), giving ~59 orders ≈ 620–660 points.
Each round removed from D is worth **≈ +12 points**: D = 15 → ~830, D = 10 → ~990, D = 5 → ~1150.
Measured: at docking 95% of a truck's units are already carried, by bots a median 7 cells away
(`tools/atdock.py`); to-truck legs take 1.47× shortest path; 40% of bot time is idle.
So the loss is in the **last few metres and the last unit**, not in picking.

Steps, in order. Each is paired-tested on ≥ 16 Nightmare seeds before it ships.

1. ✅ DONE **Dwell-time breakdown tool** (`tools/dwell.py`). Nightmare seeds 1–3 (scores 661/583/619):
   docked median 23, mean 29.3 rounds. Rounds charged to the slowest cause: **travel 41.7%**,
   blocked 19.6%, elsewhere 19.3%, picking 13.8%, at bay 3.3%, unassigned 2.4%.
   → carriers are not at the bay when trucks dock (step 2), get stuck (step 6), or serve
   another stop first (step 3).
   Original description: **Dwell-time breakdown tool** (`tools/dwell.py`): for every order, split D into
   (a) carriers' travel after docking, (b) carriers busy with other trucks first, (c) blocked/
   waiting in traffic, (d) unit not yet picked. Gives the target for steps 2–5.
2. ✅ TRIED, NO CONFIRMED GAIN **Arrive at docking, not after it.** First test (bay buffer = off-row cells within
   3 steps of the load cells; step onto a load cell when ready ≤ distance + 2), seeds 501–516:
   **+10.5 ± 9.5** (633.0 → 643.5). Lead 5: −7.1 ± 11.1; radius 2: −5.2 ± 14.6.
   Confirmation, seeds 517–532: lead 2 **+2.4 ± 10.8**, lead 1 +8.1 ± 14.9, radius 4 +7.9 ± 17.6.
   Combined 32 seeds ≈ +6.5 ± 7 — small, not significant. Not shipped.
   Where carriers of docked trucks are while the truck waits (seeds 1–2): upper aisles 43%,
   bay row 33%, middle row 21%; only 13% of those rounds stationary. So they are moving but
   started too late/far: the assigner plans with shortest-path times while real trips take
   ~1.47× longer. Congestion-scaled travel times in the assigner (`TRAVEL_SCALE`, 32 seeds):
   1.3 → +3.7 ± 9.8, 1.6 → +0.5 ± 10.1 (noise). Next: weight on *uncapped* arrival time
   (`SLACK_W`) — for trucks still away the objective caps arrival at the return time, so
   "early" and "just in time" look equal and pickups drift late. 32 seeds: SLACK_W 0.5 → +3.2 ± 10.3,
   **2 → +10.0 ± 12.6**, 5 → +8.3 ± 11.5, 2 + bay buffer → +4.7 ± 10.8. Consistent ≈ +9 but
   not yet significant. Fresh seeds 533–564, SLACK_W = 3: **−4.9 ± 9.9** → the +9 was noise. Not shipped.
   Conclusion for step 2: timing/placement tweaks around the bay do not move Nightmare beyond noise.
   Original description: **Arrive at docking, not after it.** Carriers aim to *be on a load cell or within 1–2
   cells of the bay* exactly when the truck docks. Today staging cells are parking cells,
   which on Nightmare are ≥ 8 cells from the bays (aisle cells are excluded as shelf access).
   Plan: a per-truck "bay buffer" of cells within 3 steps of the load cells (aisle mouths,
   row-2 cells) used only by that truck's carriers in the last ~8 rounds before docking, with
   departure time = ready − realistic travel time (distance × measured 1.5 slowdown).
   Basis: dock-door staging/queueing in cross-docking (Boysen & Fliedner, *Cross dock
   scheduling: classification, literature review and research agenda*, Omega 38(6), 2010).
   Expected: D −5…−10 rounds → **+60…+120**.
3. ✅ TRIED, NO CLEAR GAIN — rule "no new pickup before unloading at a docked truck": 32 seeds
   +5.9 ± 11.1 alone, −1.5 ± 10.0 with the bay buffer. **Closing carriers first.** Bots whose units finish a docked truck get top path-planning
   priority and are never given new pickups before that load (hard rule, not only CLOSE_W).
   Expected +10…+30.
4. ✅ TRIED, NO CLEAR GAIN (CARRIER_W, cost per distinct bot serving a truck; 32 seeds: 3 → +6.2 ± 8.3, 8 → −0.8 ± 11.6) **Fewer carriers per order.** Concentrate a truck's units on fewer bots (penalty per
   extra distinct bot per truck in the assigner objective), so fewer arrivals must line up.
   Expected 0…+30 (bundling earlier hurt when done blindly; here it is per truck only).
5. ⬜ **Use the idle 40%.** Idle bots act as second carriers for units held by bots that are
   far from or late to their truck: re-assign at pick time to whoever reaches the bay first
   (a hand-off is impossible, so duplicate picks of the same type are allowed and the slower
   one keeps its item for a later order). Expected +10…+40. Risk: dead-weight items.
6. ⬜ **Bay-row traffic.** Optimise the bay-row tax per segment and aisle-mouth weights with
   CMA-ES on the simulator (guidance-graph optimisation, Zhang et al., IJCAI 2024,
   arXiv:2402.01446; hand lanes failed, optimised weights not yet tried). Expected 0…+30.
7. ⬜ **Ranked-game strategy.** Nightmare varies ± ~23 per game (sd). The leaderboard keeps the
   best, so after each confirmed improvement spend most of the daily allowance on Nightmare:
   the best of 20 games is ≈ mean + 1.9 sd ≈ **+40** over a single game. Free once the bot
   is fixed; do this every day.

**Status after steps 1–4 (2026-10-29 evening):** the bot is unchanged (`ASSIGN=regret`, central
parking). Every tweak aimed at bay timing or carrier choice landed within ±10 of the
baseline on 32 paired seeds (bay buffer, docked-first, travel scaling, uncapped-arrival weight,
carrier-count penalty); the one that looked positive (+10) failed on fresh seeds. Nightmare
sd per game is ~23, so ±10 at n = 32 is the noise floor; changes smaller than ~+15 need
64+ seeds to confirm. Remaining options:
- Step 7 (best-of-N ranked games on Nightmare) — the only guaranteed gain (~+30–40 on the
  best score after 20 games). Do it on the next daily allowance.
- Step 5 (idle bots as second carriers) and step 6 (optimised guidance weights) are still open,
  with lower expected gains than first estimated, given how flat the response has been.
- A structural change is likely needed for a large jump (e.g. planning carrier arrival as a
  joint schedule per truck), not further weight tuning.

### Nightmare structural work (2026-10-30)

**Diagnosis: planning, not execution.** At docking the assigner's own plan already expects the
last unit a median 16 rounds later (actual 19; execution adds only ~5). Planned lateness
grows as the truck approaches: 1 round late when the order appears (24–27 rounds out),
7 at 16–19, 9 at 8–11, 13 at 0–3. Plans slip ~0.5 round per round (robots move ~1.5× slower
than planned), and strong hysteresis keeps a slipping unit on its original carrier while ~40%
of bots are idle. (`pred.py`/`pred2.py` probes, seeds 1–2.)

**Change 1 — backup carriers (redundant assignment).** When a truck docked or due within
6 rounds has a planned finish more than 3 rounds after docking, an idle bot fetches a copy of
the latest unit's type; whoever reaches the truck first delivers, and the spare copy becomes
ordinary stock (types are uniform). 32 seeds: late > 3 → **−17.6 ± 12.1**; late > 6, max 1 per
truck → −5.5 ± 10.5. Rejected: extra moving bots add congestion (third time this pattern shows).

**Movement facts.** 12% of A* calls end in a partial path, unchanged with a 15 000-expansion
limit (so not a search-limit issue; many goals are > 18 steps away). Loads carry 1.55 items
on average (251 of 431 loads carry one item). Each truck's middle load cell is the top of an
aisle, so bots waiting there for an away truck block the aisle.

**Change 2 — keep aisle mouths clear.** Bots waiting for an away truck use only side load cells
(south neighbour blocked). 32 seeds: **−0.7 ± 11.2**. Rejected.

**Change 3 — randomized priority orders in the router.** Each round, after the usual plan,
try 4 perturbed priority orders and keep the joint plan with the lowest role-weighted estimated
arrival (window steps used + remaining distance). Bennewitz, Burgard & Thrun, *Finding and
optimizing solvable priority schemes for decoupled path planning techniques for teams of
mobile robots*, Robotics and Autonomous Systems 41(2–3), 2002 (a cheap stand-in for
priority-based search, Ma et al. AAAI 2019). 32 seeds: **+23.8 ± 11.1** (629.5 → 653.3), worst
reply 392 ms, 0 timeouts. Fresh seeds 533–564: **+20.3 ± 11.5** (636.4 → 656.8). **Enabled on
Nightmare** (`PP_TRIES = 4`, `PP_MIN_BOTS = 20`). Expert, 16 seeds: +0.5 ± 10.7 (not used there).
Ranked Nightmare with it: 623, 608, 635 — played while simulator jobs used 3 of 4 cores; the bot's
planning is time-budgeted, so **never run simulations during ranked games**.
Variants vs the shipped version (32 seeds): 8 orders per round +1.7 ± 12.4; promoting waiting bots
in alternate tries −8.8 ± 12.5. Role weights in the plan score: equal −6.4 ± 10.1;
carriers ×10 −4.2 ± 10.8. Shipped settings (4 tries; weights 4/2/1.5/0.5/0.2) stay.
With the new router: horizon 24 −13.2 ± 11.6, bay-row tax 0.25 **−12.8 ± 8.5**, tax 0.75 **−12.7 ± 10.9**.
Current settings (horizon 18, tax 0.5) remain the best of those tried.

**Session summary 2026-10-30 (structural work, ~3.5 h).** Shipped: randomized priority orders in
the router on Nightmare (+23.8 ± 11.1 and +20.3 ± 11.5 on two 32-seed sets). Ranked Nightmare best
663 → **688**; total 1642 → **1667** (rank #101 → #100); 11 games used. Rejected: backup carriers
(redundant assignment, −17.6), keeping aisle mouths clear, more orders per round (8), promoting
waiting bots, other role weights, horizon 24, bay-row tax 0.25/0.75 with the new router, and the
router change on Expert (+0.5). Key finding: Nightmare is limited by **movement coordination**
(plans slip ~0.5 round per round because bots move ~1.5× slower than planned); every change that
added moving bots made it worse, and the one change that improved coordination helped.
Next ideas in that direction: full priority-based search (PBS, Ma et al., AAAI 2019) or
windowed MAPF as in RHCR (Li et al., AAAI 2021) instead of random restarts; giving the router
the time the assigner does not use.

Tracking: record D (median/mean dwell), orders, and score per change in this file.
Ceiling check: with D = 0 Nightmare is ~1300; leaderboard #1 is ~1020 (likely older ruleset).

## Easy focus (2026-10-30)

Baseline: `SoloPlanner` (depth-5 search, points per round), 32 seeds mean 181.9; noise is small on
Easy (±2–4 paired), so 16–32 seeds suffice. Per game: ~170 moves, 78 picks, 34 loads (1/3 of loads
carry a single item), ~18 waits, almost all holding 3 items for a truck that is still away.

| Change (paired vs baseline) | Result |
|---|---|
| Opportunity-cost objective, points − λ·rounds (average-reward DP, Bertsekas) λ = 0.4 / 0.6 | +0.6 ± 2.3 / −0.6 ± 2.1 |
| One speculative pick for unannounced orders, value 0.5 / 1.5 | **−10.7 ± 3.4 / −42.3 ± 3.6** |
| Discount points from trucks still away (0.8 / 0.6 / 0.4) | −4.4 / −16.0 / −21.0 |
| Fixed-horizon beam search with sampled future orders (Bent & Van Hentenryck MSA), H = 30, width 40, ranking by points / rate / points − 0.6·t | −25.6 / −5.7 / −5.6 (16 seeds) |
| Same, λ = 0.8, carried-item value 2 | −3.0 ± 4.4 |
| Same, H = 40, width 100, 3 cells/type, 4 scenarios | +2.9 ± 3.5, but worst reply 742 ms (too slow) |

| Rollout over the planner's top first stops (Bertsekas), depth-3 base, 2 scenarios, H = 40 | seed 3: 152 vs 170; worst reply ~550 ms |
| Commitment to the chosen stop only (no rollout) | −0.2 ± 2.9 |
| Rollout with depth-5 base (K = 3, 1 scenario, H = 30) | **−81.6** — 7.6 s replies, timeouts |

| Planner depth 5 with 4 shelf cells/type; depth 4 with 4 cells | −0.4 ± 0.8 (worst reply 916 ms); −9.5 ± 4.9 |

Ranked Easy with the unchanged planner: 196 (new best), 188, 186, 172, 167.

**Easy conclusion (2026-10-30):** nothing beat the depth-5 points-per-round planner. Changing the
objective, adding speculation, discounting away trucks, beam search with sampled futures, and
rollout were all neutral or worse; the ones that helped a little needed 0.7–7 s per reply.
The planner looks close to the best achievable with known orders in Python's time budget.
Remaining ideas: an oracle run (planner told the future orders) to measure the true headroom;
a compiled or vectorised search (C extension / numpy) so wider beams or rollouts fit in time.
A further best score on Easy now mostly comes from variance (mean ≈ 182, sd ≈ 8; best 196).

**Oracle headroom test (2026-10-30):** a copy of the simulator gives each truck a fixed, policy-
independent sequence of orders and trip times; the planner told every future order scored the
same as the normal planner on 14 of 16 games and +8/+9 on two (≈ +1 on average). So future
knowledge is not the gap. Score spread over 44 simulated games: mean 181.8, sd 8.8, max 207
(one seed). Expected best of N ranked games ≈ mean + sd·√(2 ln N): N = 20 → ~203, N = 50 → ~206.
A friend's recent 206 is therefore consistent with a bot of about our strength played many times.

**Correction after 20 more ranked Easy games:** 181, 180, 180, 184, 188, 180, 184, 194, 180, 188,
178, 185, 184, 179, 185, 180, 189, 188, 186, 179 — mean ≈ 184.6, sd ≈ 4, max 194. Ranked
scenarios vary far less than the simulator's random seeds (sd 8.8), so best-of-N gains are small
(best of 25 ranked games: 196). A recent 206 is ~5 sd above our ranked mean: the friend's bot is
genuinely ~15–20 points better per game. Since the oracle test shows future knowledge is not the
gap, the difference must be in decisions the planner makes with known information (its 5-stop
points-per-round choice) or in something structural not yet modelled.

Trace finding: the planner sometimes serves only one truck for a whole cycle while the other
sits docked (seed 3, rounds 0–29), because a 5-stop window cannot see "serve truck B while A is
away, then A". Bigger searches start to fix it, but must be made faster.

## Medium focus (2026-10-30) — dedicated trucks **enabled**

Method: with 3 bots and 3 trucks, each bot owns one truck and runs the Easy lookahead planner
(`SoloPlanner`) for that truck only — dedicated servers / zoning from order picking (De Koster,
Le-Duc, Roodbergen, *Design and control of warehouse order picking: a literature review*, EJOR
182(2), 2007). No shared claims, short single-truck tours, pre-picking for its own away truck.
Movement still uses the prioritized space-time A* router. (`MULTI_SOLO = 3`, `DEDICATED = 1`.)

| Test | Current (regret assigner) | Dedicated | Difference |
|---|---|---|---|
| Simulator seeds 1–16 | 225.1 | 236.9 | **+11.8 ± 7.3** |
| Simulator seeds 101–116 | 224.8 | 228.0 | +3.2 ± 6.5 |
| Ranked A/B, 7 + 7 games alternating | 231, 189, 217, 209, 246, 231, 210 (mean 219.0) | 240, 218, 222, 221, 215, 246, 247 (mean 229.9) | +10.9 (unpaired, ± ~18) |

Simulator and ranked agree on direction (≈ +8 to +11); ranked best Medium 245 → 247.
Shared-claims variant of the same planner was too slow (> 30 min for 16 games) and was stopped.

### Rust everywhere from Hard up (2026-11-17)

- Diagnosis: ranked Nightmare ran ~25 below the simulator. Ranked rounds take ~0.44 s wall (server time
  included) vs ~0.32 s in the sim, and the old guard (`allowed > 1.3 × average`) then switched the big budget
  off for much of the game. New Rust guard: keep the big budget while `used + rounds_left × big-pace ≤ 85%`
  of the limit. `tools/sim.py run --latency S` now simulates server time; results carry `game_s`.
- Rust Nightmare assign (LNS) budget 0.03 s (×2.5): +7.4 ± 14.2 vs 0.15 (16 seeds) — no loss, far cheaper.
- Randomized priority orders on Hard/Expert (Rust, `PP_MIN_BOTS` 20 → 5): Hard **+9.8 ± 4.6**, Expert
  **+11.8 ± 5.5** (32 seeds vs Rust without).
- Launcher now runs Rust for 5+ bots. With 0.12 s simulated server latency vs Python: Hard **+16.4 ± 6.0**,
  Expert **+9.1 ± 5.9** (32 seeds), Nightmare **+13.8 ± 10.7** (16). Game time: Hard 73 s / Expert 75 s of
  120, Nightmare 101 s of 300 — room left for more search on Nightmare.
- Ranked, one game each (2026-11-17): Hard **274** (new best, was 266) · Expert **287** (new best, was 280) ·
  Nightmare **696** (new best, was 688). Game times 92 s / 94 s / 126 s. Best total now 196 + 247 + 274 + 287 +
  696 = **1700**.
- Ranked batch (2026-11-17, same bot): Nightmare 670, **726**, **727**, 675 · Expert **307**, 288, 280, **313** ·
  Hard 263, 257, 270, 258. New bests: Nightmare **727**, Expert **313** (Hard stays 274). Means over all 5 games:
  Nightmare 699, Expert 295, Hard 264. Best total now 196 + 247 + 274 + 313 + 727 = **1757**.
- Nightmare more priority-order tries (latency 0.17 s, 16 seeds vs default 40): 80 tries −0.1 ± 13.1, 160 tries
  +8.6 ± 11.7 — saturated.
- Docking analysis (Rust replay, seed 3): 58 of 66 dockings had the whole order carried at docking, yet the truck
  stayed docked 19.3 rounds; carriers were 7.4 steps from the bay on average (quartiles 1 / 5 / 12), traffic
  delay only ~2.5. Items spread over ~3.4 carriers per order.
- Near-bay staging (`STAGE_NEAR`, tops of 2-wide aisles): −10.1 ± 17.0; margin 20: −5.4 ± 16.3; margin 8:
  −11.4 ± 12.2; near + margin 20: +1.7 ± 13.6. ❌ No gain.
- Expert tuning (latency 0.12): assign 0.05 −1.6 ± 4.9 (game 51 s vs 78 s), 32 tries +5.8 ± 4.8, horizon 24
  +2.8 ± 5.1; on fresh seeds 601–632: 32 tries +0.6 ± 5.4, assign 0.05 + 32 tries +1.4 ± 6.3, + 64 tries
  +5.6 ± 7.1. Hard 32 tries +1.2 ± 4.9. ❌ Search depth is saturated everywhere.
- Carrier timing (Nightmare replay): 98% of loaded items were picked before docking (median 16 rounds before),
  yet docked time averaged 17.5 rounds even when every item was pre-picked. Ten rounds before docking the
  carriers were 11.8 steps from the bay and only 4.4 closer at docking: they were doing other picks, because
  the route model treats any detour that ends before the truck is back as free, and it times travel by BFS
  distance while real paths slip ~50%. ❌ `TRAVEL` (scale on route travel): Nightmare 1.3 +1.5 ± 14.0,
  1.6 −1.1 ± 10.7; Expert 1.3 −2.3 ± 5.4. `READY_PAD` (aim N rounds early): Nightmare 4 −13.5 ± 10.8,
  8 −5.4 ± 14.3; Expert 6 −1.7 ± 5.1. Same verdict as the older Python tries.
- ✅ Medium on the Rust fleet planner (regret insertion + priority orders, `MULTI_SOLO` 0, `PP_MIN_BOTS` 3) vs
  Python dedicated trucks: **+9.8 ± 4.5** (seeds 501–532) and **+8.7 ± 5.9** (601–632), latency 0.12, game
  ≤ 78 s of 120. Shipped: launcher runs Rust for 2+ bots; Easy stays on bot.py (Rust solo −3.0 ± 2.4).
  Ranked Medium (4 games): 245, 234, 217, 245 — mean 235 (earlier ranked mean ≈ 230), no new best (247).
- ❌ `URGENT_K` (carriers deliver before any new pickup once their truck is near): any docked/near truck
  version Nightmare −210…−236, Expert −121…−130 (a carrier delivered after every single pick); away-only
  version Nightmare K=3 −117 ± 15, K=8 −143 ± 16, Expert K=5 −52 ± 6. Carriers doing other pickups while a
  truck waits is the better trade; idle robots cost more than a few rounds of docked time.
- ❌ Expert weight sweep (32 seeds, latency 0.12, vs 286.7): `ARRIVAL_W` 0.03 −6.1 ± 5.1, 0.3 +2.8 ± 5.4;
  `NEAREST` 10 +0.9 ± 5.4; `ROW_TAX` 0.25 −2.6 ± 4.4, 1.0 −4.2 ± 5.4; `CLOSE_W` 0 +1.8 ± 4.8, 3 +0.2 ± 4.4.
  Defaults sit at a flat optimum.
  Fresh seeds 601–632: `ARRIVAL_W` 0.3 +1.6 ± 6.0 — not shipped.
- Medium time use (Rust, 4 seeds): 75% of bot-rounds are moves, 13% picks, 7% loads (1.8 items per load),
  5% waits. Trucks are docked 64% of the time; in about half of those docked rounds every missing item is
  already in some bot's hands. #1 on Medium scores 348 (~38 orders) vs our 247 (~27).
- ❌ `DEFER` (an extra pickup may not delay the bot's deliveries to other trucks by more than N rounds):
  Medium N=2 −3.9 ± 5.0, N=5 +5.2 ± 5.0, N=10 −0.4 ± 5.0; N=5 on fresh seeds +2.0 ± 4.2. Not shipped.
  (A first version that left any unit costing more than N unassigned scored 0: the first item of every
  order already costs its full arrival time.)
- ❌ Shared lookahead planner for Medium (`GB_SHARED=3`): every bot runs the exact 5-stop points-per-round
  search over all trucks' remaining needs, bots claim what their whole sequence delivers, all 6 bot orders
  tried, best summed rate wins; bots on a docked truck's load cell load first. **−10.6 ± 4.9** (32 seeds);
  order bonus 10 / 20 instead of 5: −18.4 / −21.0 (8 seeds). Rate maximisation grabs the easy top-shelf
  items and leaves the deep ones, which still have to be fetched before the order completes.
- ❌ Medium `ARRIVAL_W` (weight on every unit's arrival, i.e. travel): 0.5 +4.8 ± 4.7, 1.0 +2.7 ± 4.2,
  2.0 +3.5 ± 3.9; fresh seeds 601–632: 0.5 +1.3 ± 4.6, 1.0 −1.8 ± 5.2. Not shipped.
- Medium efficiency (fleet planner, 2 seeds): 73 of 96 trips carry 3 items; route BFS length ≈ 5.35 moves
  per item, real paths 19% longer (traffic and waiting for arriving trucks). Ideal for three random
  demanded items with best cells and order: 18.8 rounds per trip = 6.3 rounds per item; we take ~8.1.
  #1's 348 needs ~5.8 rounds per item, so they must choose items that cluster better than random and
  lose little to traffic. Our routes are near the random-trip optimum; the gap is selection + traffic.
- Medium round classification (2 seeds): 70% shortest-path progress, 12% picks, 7% loads, 4.7% detours,
  4.6% waits, 0.4% waiting at a load cell. Traffic costs ~9% only.
- ❌ Aisle congestion cost (`CONG` = extra distance per other bot in or planning picks in the same 1-wide
  aisle, for choosing the shelf copy; `CONG_OBJ` = same in the insertion cost): CONG 3 −0.6 ± 5.3, 8 +1.5 ± 5.8,
  3 + OBJ 3 +4.2 ± 4.9. Not shipped.
- ✅ **Multi-trip routes (`TRIPS`)**: a bot's route may hold picks for later trips (room = free capacity +
  3 × (TRIPS − 1); capacity is checked along the route), so items no bot can carry now get grouped into
  sensible next trips instead of being grabbed greedily later. Medium TRIPS 2 **+10.5 ± 4.0**, 3 +11.2 ± 5.2
  (seeds 501–532); fresh seeds 601–632: 2 **+7.8 ± 4.9**, 3 +7.5 ± 5.3. Hard 2 −2.3 ± 5.6, Expert 2
  −0.1 ± 5.3. Shipped: TRIPS 2 for ≤ 3 bots (Medium).
  Ranked Medium (2026-11-18, `5525496`): **286** (new best, was 247; 32 orders, 126 items), 231, 233, 239 —
  mean 247 (earlier mean 235). Best total now 196 + 286 + 274 + 313 + 727 = **1796**.
  Six more ranked Medium (user-approved): 233, 234, 246, 260, 246, 226 — no new best; mean of all 10 games 243.
- Hard / Expert diagnosis (2026-11-18): rounds — Hard 72% shortest-path moves, 9% picks, 8.6% waits; Expert
  69% moves, 5.4% picks, 13.8% waits. Trucks docked: Expert 708 of 1200 truck-rounds (in 489 of them every
  needed type is in some bot's hands), mean stay 25 rounds; Hard 520 of 900 (410), mean 17. Expert seed 1:
  the first stay is 41–67 rounds for every truck (bots start bottom-right), and the long later stays (20–46)
  are trucks whose order types are stored at the other end of the store (e.g. truck 3, far right, needing
  eggs/butter/milk from the far-left shelves: one carrier walks the whole top row). Fetching far items takes
  longer than the truck's trip, so pre-picking cannot hide it.
- ❌ Radical tries for Hard/Expert (32 seeds each, latency 0.12):
  | Idea | Hard | Expert |
  |---|---|---|
  | Fewer active bots (`ACTIVE` 4 of 5) | 234 vs 261 (4 seeds) | — |
  | Two-trip routes (`TRIPS` 2) | −2.3 ± 5.6 | −0.1 ± 5.3 |
  | Cap on delaying other deliveries (`DEFER` 3 / 8) | −4.3 ± 4.0 / −0.0 ± 4.9 | −0.6 ± 5.7 / +1.3 ± 5.6 |
  | Every delivery to a docked truck counts (`DOCK_W` 0.3 / 1.0) | +0.2 ± 5.1 / −1.6 ± 6.8 | +2.2 ± 6.0 / −0.7 ± 5.0 |
  | Speculative stocking: idle bots pre-pick far-stored types (`SPEC` 1 / 2) | — | −0.1 ± 6.2 / −2.9 ± 6.8 |
- ❌ Multi-round rollout planner (`GB_ROLL` = candidates, 2026-11-19): each round the LNS plan and K−1
  variants (random destroy + random-order repair) are scored by simulating ROLL_H rounds in an abstract model
  (BFS walks without collisions, pick 1 round, load at docked trucks, a completed truck leaves for a trip drawn
  from observed trips and returns with an order drawn from observed sizes and uniform types; plain regret
  re-planning every ROLL_REPLAN = 5 rounds after the first 5 rounds follow the candidate; terminal 0.5 per
  committed carried item). Common random numbers across candidates.
  | Setting | Hard | Expert |
  |---|---|---|
  | K 4, 3 scenarios, H 40 | **−8.8 ± 4.9** | — |
  | K 8, 3 scenarios, H 40 | −3.0 ± 5.4 | — |
  | K 4, 8 scenarios, margin 1/scenario, H 20 | −1.0 ± 5.0 | +3.1 ± 5.7 |
  | K 4, 8 scenarios, margin 1/scenario, H 40 | −3.2 ± 5.8 | — |
  With few scenarios the max over candidates mostly picks noise; with a margin it rarely switches and is
  neutral. The abstract model is no better a judge than the analytic objective (it ignores traffic and
  knows no more about future orders), so it cannot rank nearby plans. Not shipped.
- ❌ Nightmare from scratch: **order teams** (`GB_TEAMS=10`): each visible order gets its own carriers (≤ 3
  items each, that order only), who then wait by the bay. 4 seeds: 557/608/559/572 vs 701/674/666/697
  (**≈ −110**); seed 501: mean docked stay 35.7 rounds (fleet ≈ 19). Gathering an order with dedicated
  carriers takes longer than the truck's trip; the fleet's nearest-bot split gathers far faster.
- ❌ Nightmare delivery rules (16 seeds, latency 0.17, vs 688.8): `DEFER` 4 +0.2 ± 14.2, 10 −0.2 ± 17.8;
  `DOCK_W` 0.5 −2.8 ± 12.3; `URGENT_DOCKED` (a carrier holding items for a docked truck may pick more for
  that truck but nothing else before delivering) 647 vs 684 on 4 seeds (≈ −37).
- Nightmare round classification (fleet, seed 501): 59% shortest-path moves, 19.8% waits, 9% detours, 3.9%
  picks, 2.3% loads. Layout: every aisle opens onto the top row at a load cell (18 of the 28 top-row cells
  are load cells), so bots standing at bays also block aisle exits and the only top corridor.
- ❌ Bay traffic (16 seeds vs 688.8): `LC_NOEXIT` (carriers waiting for a truck more than N rounds away
  stand only on load cells that are not aisle exits) N=2 −4.6 ± 11.9, N=0 −8.2 ± 11.5; `ROW_TAX` 1.5
  +0.6 ± 13.2, 3 −6.8 ± 19.5.
- Where Nightmare time goes (seed 501, rounds that are neither a pick, a load nor progress): idle empty bots
  waiting at the cross rows 17.4%, aisle detours 5.8%, carriers waiting in aisles 3.1%, top-row detours 2.9%,
  carriers waiting on the top row 2.7%. Bay traffic is small; ~3.5 bots are idle at any time.
- Last carrier of each order (seed 501, 55 docks): stay 22.4 rounds; at docking it is 13.6 steps away,
  already holding 1.7 of the order's items, and does only 0.24 picks and 2.2 waits during the stay — it is
  just far away. Plan vs reality (`GB_DEBUG_ARR` log): 10 rounds before docking the plan already expects
  completion 10.2 rounds after docking; at docking it expects 15.5; actual 22.0. So the planner accepts
  ~10 docked rounds by choice (its carriers serve other trucks first) and execution then slips ~40%.
  Correcting the bias (`TRAVEL`, `READY_PAD`) or forcing delivery (`URGENT_*`, `DEFER`) did not help.
- ❌ Arrival-timed planning (2026-11-19). The regret objective already is "minimise every truck's completion
  time given its known arrival" (route times are max(walk, ready)), so the rewrite reduces to two missing
  pieces: carrier timelines beyond one trip and calibrated walk times. Nightmare (16 seeds vs 688.8):
  `TRIPS` 2 +2.4 ± 10.1; `TRIPS` 2 + `TRAVEL` 1.4 −1.6 ± 13.4; `TRIPS` 3 + `TRAVEL` 1.4 −6.1 ± 15.6
  (games ≤ 127 s of 300, no timeouts). No gain.
- Search for real progress (2026-11-20):
  - Move model checked: A* reservations already allow following a lower-ID bot into the cell it leaves.
  - Start-up: first stays at the bay are long (Expert 41–67 rounds vs ~18 later; Nightmare 46–85 vs ~23),
    because all bots start stacked on the spawn tile and leave it one per round.
  - Idle bots: Nightmare seed 501 bot 0 waited 405 of 500 rounds (bottom row), bots 15/16 sat 70–100+
    rounds. ❌ `NEAREST` 12 / 20 (more candidate bots per unit): 672 / 678 vs 684 (4 seeds); ❌ `IDLE_BONUS`
    5 / 15 (prefer completely idle bots, with NEAREST 20): 638 / 614. Busy carriers' detours really are
    cheaper than far idle bots; the planner is right to skip them.
  - ❌ Compute: Medium with ~4× budget (assign 0.7 s, 64 PP tries) −4.3 ± 5.8 (16 seeds, no latency).
    Not compute-bound.
  - ❌ Medium `LOAD_W` 2 / 5 (cost per separate delivery; trips reach ~1.7 trucks): −0.3 ± 4.7 / +0.1 ± 5.1.
  - Nightmare start (seed 501): 20 bots need 16 rounds to leave the spawn tile; at round 40 only 20 items
    are carried (first orders need ~33) and 8 bots are idle; score 34 at round 60 vs ~83 at the later rate.
    ❌ `PICK_CAP` (max planned picks per bot) 1 / 2 for the first 60 rounds: 667 / 669; 2 all game: 682
    (vs 684.5, 4 seeds). Spreading the first orders over more bots does not speed them up.
  - ❌ Duplicate carriers (`GB_DUP_LATE`, plan step 5 from 2026-10-29): when a docked or nearly docked
    truck's last planned arrival is ≥ N rounds late, an idle empty bot fetches one of the last carrier's
    types in parallel; whichever bot is nearer the bay takes the commitment, the spare stays for later
    orders. 4 seeds: N=6 662.5, N=12 690.8 (vs 684.5); 16 seeds: N=12 −2.4 ± 15.2, N=18 −3.9 ± 13.4.
  - (Retracted: the leaderboard top scores are from the current game — a newcomer reached #4.)
- Live leaderboard (`grocerybot leaderboard --store …`, 2026-11-20): top-12 per store Easy 214–218, Medium
  332–348, Hard 350–357, Expert 379–394, Nightmare 1007–1036 — a tight cluster, so a known approach
  reaches these. Real ranked games match our simulator: trips (incl. leave/arrive) Easy 8–12, Medium/Hard
  9–15, Expert 14–22, Nightmare 17–27; order sizes 3–4 / 3–5 / 3–5 / 4–6 / 4–7.
- **Easy upper bound (offline beam over stops, every truck's visible order and trip known):** fixed-future
  seeds 1–4: 197 / 205 / 206 / 207 vs our bot 162 / 194 / 181 / 182 (+24). The plan replays exactly in the
  engine. A live receding-horizon beam (60 rounds, 300 states, no foreknowledge) re-planned every round:
  180 / 189 / 197 / 197 (+11). Re-planning only after each stop loses this (172…189): one round of not
  knowing a leaving truck's next order locks in a bad stop.
- ✅ **Rust beam planner for Easy** (`GB_BEAM`, now default for one bot; time-synchronous beam over
  stops: pick a type at a shelf-side cell / load at a truck, keep the best 300 states per round by
  points + 0.9 × useful carried items, 60 rounds ahead, a completed truck returns after 11 rounds with an
  unknown order): vs Python planner, seeds 501–532 **+5.7 ± 3.8**; fresh seeds 601–632 **+2.9 ± 2.6**.
  K 1000: +4.3; K 1000, H 100: +3.7; K 150: +4.7; weight 0.5: +4.2; 1.5: +2.7. Worst reply 139 ms, a game
  ~9 s. `play.py` now runs Rust for every store (bot.py only as a fallback).
  Ranked Easy with the beam (2026-11-20): 179, 189, 183, 166, 186 (no timeouts; games 60 s) — mean 181, no
  new best. Official local benchmark (`grocerybot benchmark`, standard-v1 Easy cases): Python 185 / 160 /
  179, Rust beam 192 / 178 / 181.
  Ten more ranked Easy (2026-11-21): 187, 179, 196, 195, 181, 189, 195, 187, 175, 189 — mean 187.3 (earlier
  Python ranked mean ≈ 184.6), best 196 (ties the existing best). All 15 beam games: mean 185.4.
  Ten more (2026-11-21): 187, 177, 185, 192, 185, 186, 180, **201**, 190, 195 — **new Easy best 201** (was
  196). Best total now 201 + 286 + 274 + 313 + 727 = **1801**.
- ✅ **Easy: sampled future orders** (`BEAM_SAMPLES`, now default 3): each sample draws the orders a truck
  gets after completing inside the plan (observed sizes, uniform types); the beam (80 states, 40 rounds)
  then plans for them too, and the first stop most samples choose is executed. Fixed-future tests had
  shown that knowing the next orders is worth ~+10 to the beam. vs single beam (K 300, H 60): seeds
  501–532 **+2.6 ± 2.1** (5 × 50: +2.2; 8 × 40: +2.5); fresh seeds 601–632 **+4.2 ± 1.7**; vs Python
  planner +8.3 / +7.2. With 0.17 s simulated server time: 8 seeds mean 191.0, worst reply 238 ms, game
  83 s of 120. Guard: if the game is on pace for > 95 s, it falls back to the single beam.
  Ranked Easy with sampled futures (2026-11-21): 188, 182, 193, 195, 190, 196, 193, 183, **202**, 180 — mean
  190.2 (single beam 187.6 over 20 games), games 76–85 s; **new Easy best 202**. Best total now
  202 + 286 + 274 + 313 + 727 = **1802**.
- ❌ Easy refinements on top of sampled futures (32 seeds; same-build baselines 188.2 / 190.0 — run-to-run
  noise is ±1.5): score-sum voting over samples −0.9 ± 2.0; guessing a leaving truck's next order ≈ −1;
  sampled trip lengths +1.8 ± 1.9; stable samples (fixed per truck until it completes) −1.7 ± 2.3, + trip
  sampling −1.2 ± 2.3; ~2× compute (4 samples × 120 states, 0.17 s latency) −2.5 ± 2.1 (game ≤ 92 s).
  The 3 × 80 × 40 default stays.
- Easy ceiling check (fixed futures seeds 1–4): current bot 180 / 195 / 182 / 195 (188) vs offline beam with
  every future order and trip known 197 / 205 / 206 / 207 (204). Python online beam told the true future
  orders reached 195 / 196 on seeds 1–2, so even perfect order knowledge leaves the live planner ~5 short;
  most of the gap is information a live bot cannot have. Seed 1 detail: ours 177 moves, 77 picks, 36 loads,
  10 waits (all holding 3 items for an away truck) vs offline 82 picks, 37 loads.
- ❌ `BEAM_CB` (credit c / (1 + remaining items) per truck in the beam ranking): c 1 −0.6 ± 1.3, c 3 −1.6 ± 1.4.
- Leaderboard Easy top-12 is 214–218 = each player's best game. With our ranked sd ≈ 6.5, a best of ~216 after
  a few hundred games corresponds to a mean near 199–200; ours is ~190.
- Medium (2026-11-21): planner ignoring other bots with real collisions (`GB_NORES=1`): 29 vs 251 —
  deadlocks. Non-progress rounds of bots with a goal on Medium are only ~70 of 900 per game (seeds 501/502),
  so most of the +27 "no collisions" gain was bots sharing cells, not avoidable traffic.
- ❌ Medium `GB_DBEAM=3` (each bot owns one truck and runs the Easy beam with sampled futures for it):
  245 / 221 / 220 / 235 (mean 230) vs fleet 248 on seeds 501–504. Losing shared work costs more than the
  stronger per-bot planner gains.
- ❌ Medium guessed future orders (`GB_PHANTOM=1`: slot ntr+t = truck t's next order, one sampled order fixed
  until it completes; guessed units inserted only below `PH_MAX`): 4 seeds PH_MAX 4: 243, 8: 242, 1.5: 260
  (vs 253.5); 32 seeds vs same-build base 247.0: PH_MAX 1.5 +1.5 ± 5.5, 1.0 −0.3 ± 5.0. Not shipped.
- Nightmare without collisions (engine + planner, seed 501): 890 vs 668, orders 83 vs 61, mean truck stay
  11.7 vs 22.3 rounds, still ~1770 idle-empty bot-rounds. The leaderboard's ~1030 implies ~98 orders and a
  ~9-round stay, so traffic is most of the gap. Next idea (code in place, `GB_RETIRE=1 GB_ACTIVE=n`, untested):
  keep bots with index ≥ n parked on the collision-exempt spawn tile so the rest work on a less crowded floor.
- Collisions in the no-collision Nightmare run (seed 501): 2079 shared-cell events in 500 rounds (bay row
  639, cross rows 1042 — mostly idle bots stacked, aisles 398), no swaps, conflicts in 494 rounds. The
  890 is not reachable as such; ~4 conflicts per round must be resolved.
- Non-progress rounds, real vs no-collision (seed 501): "moved away from next stop while carrying" 391 → ~0,
  "moved away, empty" 239 → 58, blocked by moving 322 → 195+123. Carriers' detours around other bots are the
  traffic cost that hits the trucks' critical path.
- Follow-blocking from ID-order moves (bot stays while the bot ahead of it leaves): 92 behind a higher id,
  146 behind a lower id in 10000 bot-rounds — negligible.
- ❌ Nightmare (4 seeds vs 684.5): A* horizon 6 / 10 551 / 602 (the path search needs the long window);
  `CARRY_PRIO` 2 / 5 (carriers planned before empty bots) 685.5 / 696.8.
- ❌ **Joint planner: windowed priority-based search** (`GB_PBS=1`; Ma et al. AAAI 2019, windowed as in RHCR,
  Li et al. AAAI 2021): movers plan alone, the earliest collision within PBS_W rounds (ID-order following
  rules) branches into "a before b" / "b before a", the lower agent and everyone below it re-plan around all
  higher agents (A* with reservations), depth-first; branches where the lower agent still collides are
  pruned; used when its cost beats the prioritized plan. Seed 501 debugging: first version solved 76 / 500
  rounds (node limit), after making goal holds consistent with the window 291 / 500, after pruning
  infeasible branches 492 / 500 (≤ 0.25 s per round). Nightmare 4 seeds vs 684.5: window 8 612.2, 14 665.5,
  18 680.5. Collision-free plans over a short window are myopic; with the full window it matches the
  existing prioritized planning with random restarts. No gain.
- ❌ Parking bots on the collision-exempt spawn tile for the whole game (`GB_RETIRE=1 GB_ACTIVE=n`; verified
  the parked bots never leave it): Nightmare 4 seeds n 16 647.5, 14 641.8, 12 608.2 (vs 684.5). Fewer bots
  on the floor lose more work than the lighter traffic gives back.
- ❌ **Home aisles for picking (user idea, `GB_AISLE_W`)**: bot i's home aisle = i × aisles / bots (7 aisles,
  ~3 bots each); a pick outside it costs AISLE_W in both the shelf-cell choice and the assignment. Nightmare
  4 seeds: W 3 665.8, W 8 646.2, W 30 620.0 (vs 684.5). Each aisle reaches only 3–7 of the 21 types and each
  type sits in ≤ 2 aisles, while an order spans ~5 types: aisle-bound bots idle while others are overloaded,
  and the bay row stays shared anyway.
- ❌ **One-way aisles for a circular flow (user idea, `GB_AISLE_DIR=P`)**: 1-wide aisles alternate down / up,
  2-wide aisles run down on the left lane and up on the right; a wrong-way step costs P extra in both the
  directed distance table (all-pairs Dijkstra; goal distances on the reversed graph) and A*. Nightmare 4 seeds
  vs 684.5: P 3 644.5, P 10 643.5, P 10 flipped 631.2, P 10 + home aisles (AISLE_W 3) 618.0. Shown in the
  replay page's "own aisles, one-way" tab (seed 3: 655 vs 673).
- ❌ **Idle robots keep circulating (user idea, `GB_CIRCULATE=1` with AISLE_DIR)**: idle bots never park; they
  loop through the one-way aisle segments away from the bay row (exit of the current segment, then the
  nearest entry of another segment). Nightmare 4 seeds: AISLE_DIR 10 + CIRCULATE 598.8, + AISLE_W 3 604.0
  (vs 684.5; one-way alone 643.5). Moving idle bots add traffic. The replay tab "one-way aisles" now shows
  this version with direction arrows on the floor (seed 3: 626 vs 673).
- ❌ **Conveyor loop (user idea, `GB_LOOP=1`)**: all bots move forever along one 196-cell one-way loop (up the
  leftmost aisle lane, east on the bay row, down the next lane, east on the bottom row, …, down the last
  lane, west along the very bottom row); a bot loads on a docked truck's load cell when it carries something
  needed, picks a passing item some truck still needs and nobody carries, else steps on. Nightmare seed 3:
  **100 (8 orders)** vs 673. Flow is smooth (bots move 91% of rounds, picks 0.8%), but a lap is 196 rounds,
  so items ride around most of a lap before passing the right truck while it is docked. Replay tab
  "conveyor loop" with arrows along the loop.
- ❌ Conveyor loop with spacing and stock (user idea): bots leave spawn one every 10 rounds (`LOOP_RELEASE`),
  keep ≥ `LOOP_GAP` cells to the bot ahead, and fill free slots with the least-carried passing type up to
  `LOOP_SPEC` copies. Nightmare 4 seeds: gap 6 only 96.8; gap 6 + stock 3 45.5; gap 8 + stock 2 78.5. Stock
  can only leave a bot by being loaded into a truck that wants it, so full bots cannot take the items that
  are needed. Replay tab shows gap 8 + stock 3 (seed 3: 49).
- Two disjoint conveyor loops (user idea, `GB_LOOP_SPLIT=1` with LOOP): lanes split into a left loop
  (x 1, 5, 9, 13; trucks T0–T2) and a right loop (x 14–28; T2–T5), each a serpentine with its own return
  along the bottom row; bots split by loop length; spacing and stock as above. Not benchmarked (user rule);
  one replay on the page (seed 3: 47).
- Conveyor start (user idea, "send them out twice as fast, each its own way"; trucks themselves cannot be
  sped up): bots leave spawn every 5 rounds (`LOOP_RELEASE=5`) and first walk straight to their own start
  cell, spread evenly along their loop (`LOOP_DISPERSE=1`), then join the flow. First recording deadlocked
  (score 4: bots whose start cell was blocked never joined; spacing waits then spread round the loops); fixed
  by letting a bot stuck for > 3 rounds join where it is / move on despite the gap. One replay (seed 3): 69.
  Same without stock items (`LOOP_SPEC` off, user request): one replay (seed 3): 68.
  Picking only for the next truck ahead on the loop (`LOOP_NEXT=1`, user request): one replay (seed 3): 9 —
  only 9 picks all game. The stretch of loop before the next truck (often just the rest of one aisle) rarely
  passes shelves of the types that truck needs, and after passing it the next truck changes.
  Five small loops over lane pairs (`LOOP_GROUP=2`, user request; 1&5: T0, 9&13: T1–T2, 14&18: T2–T3,
  22&23: T4, 27&28: T5; ~40 cells each) with next-truck picking: one replay (seed 3): 6. A loop can only
  fetch the types stored along its own two aisles, so its trucks' orders are mostly unfillable.
  **All conveyor-loop code and its replay tab were removed on 2026-11-22 (user request).** The results above stay as a record.
- **Research: congestion-aware traffic (2026-11-22).** Ideas from Chen, Harabor, Li & Stuckey, *Traffic Flow
  Optimisation for Lifelong MAPF* (AAAI 2024: step costs from planned flow, penalising contraflow) and CARVS
  (waiting points that do not block corridors). `TRAFFIC`: each round the distance table (used by assignment,
  trip estimates and A* heuristics) is rebuilt with step costs from last round's executed paths: +F per planned
  visit of the target cell, +C per planned move the opposite way on that edge (integer costs). Nightmare 4 seeds
  vs 684.5: F 1 C 3 546.3; F 0.5 C 2 618.0 (visit costs round up to a full step, also on the robot's own
  path); F 0 C 1 690.8; F 0 C 3 684.8. Waiting off the bay row until the truck is close (`MARGIN`, staging
  instead of load cells): MARGIN 3 alone 688.8; **MARGIN 3 + contraflow C 1: 724.5**. 16 seeds vs 688.8:
  MARGIN 5 +11.6 ± 14.3, MARGIN 3 +19.8 ± 15.6, **MARGIN 2 +31.4 ± 16.7**. ✅ Shipped for 20+ bots (Nightmare):
  MARGIN 2 + TRAFFIC (F 0, C 1). Other stores unchanged (untested).
  Ranked Nightmare (2026-11-22): 727, 733, 657, 716, 699, 696, 697, **757** — mean 710 (earlier ranked mean ≈ 699),
  **new best 757** (was 727). Games 122–132 s of 300. Best total now 202 + 286 + 274 + 313 + 757 = **1832**.
  Same on other stores (32 seeds): Expert MARGIN 2 + TRAFFIC +0.5 ± 5.4, MARGIN 4 + TRAFFIC +5.0 ± 6.2; Hard
  MARGIN 2 + TRAFFIC −3.3 ± 5.3. Kept Nightmare-only.
  Nightmare tuning vs shipped (16 seeds, 720.2): MARGIN 1 −11.8 ± 14.7, MARGIN 0 −11.1 ± 14.9, TRAFFIC_C 2
  −15.7 ± 19.5 — shipped settings stay. `NOCUT` (no parking/staging on articulation points of the floor,
  CARVS): Nightmare has none (every cell has a detour), so it is a no-op there.
  Staging vs shipped (16 seeds): STAGE_CELLS 6 −6.6 ± 18.9, 24 −12.5 ± 14.3, STAGE_NEAR −10.4 ± 12.0.
  TRAFFIC alone on other stores (32 seeds): Expert +2.9 ± 6.3, Hard −1.4 ± 5.0, Medium −0.4 ± 4.7.
  ❌ `TRAFFIC_AF` (fractional cost per planned visit of a cell, A* only; Han & Yu 2022) vs shipped: 0.2 −21.6 ± 13.9, 0.5 −63.9 ± 15.9.
- **No-collision bounds, Hard and Expert** (`SIM_NOCOLL`, 16 / 8 seeds): Hard all cells +31.0 ± 8.6, bay row only
  +17.3 ± 6.0; Expert bay row only +26.5 ± 12.2. The bay row is the biggest traffic loss there too.
- **Ranked v7 batch (2026-11-22, all shipped settings)**: Nightmare ×15 712 717 710 678 691 724 668 705 734 705
  719 692 678 692 716 (mean 704, best stays 757); Expert ×8 273 290 264 295 290 310 257 288 (mean 283, best stays 313);
  Hard ×8 282 256 253 254 247 262 270 252 (**new best 282**); Medium ×6 248 238 257 234 266 266; Easy ×5 208 196 188
  194 181 (**new best 208**). Total **1846**, rank #128.
- Leaderboard context (2026-11-22): the top-20 players have 1000–2000 games each (we have a few hundred), so
  part of their lead is best-of-many. Per-store top minus a ~3 sd best-of-many margin still leaves a real mean
  gap (Medium ~+50, Hard ~+60, Expert ~+55, Nightmare ~+250).
- Replay stats (shipped bot, one seed each): items per trip Medium 2.97, Hard 2.20, Expert 2.37, Nightmare 2.09;
  moves per pick 5.7 / 9.4 / 14.9 / 18.6; mean docked stay Hard 19.3, Expert 28.4, Nightmare 23.3; empty-handed
  bots on average Hard 2.0 of 5, Expert 4.3 of 10, Nightmare 9.1 of 20.
- ⚠ `tools/sim.py run` defaults to the Python fallback `bot.py`; always pass `--bot <rust binary>` (a copy in
  the scratchpad). Python bot on Nightmare: ~650, 234 s per game.
- ❌ Nightmare (Rust, 4 seeds vs 713.8): `SPEC` 3 (idle bots keep up to 3 stock items, 3 loose copies per type)
  652.5 (−61); `NOROWPICK` (never pick from a bay-row cell when the shelf has an aisle cell) 703.0 (−10.8).
- ❌ `STICKY` M (priority order persistence: last round's chosen order is a candidate and wins unless another
  order is better by more than M; aimed at head-on flip-flops on the bay row), Nightmare 16 seeds vs 720.2:
  M 3 −5.8 ± 15.6, M 8 −7.5 ± 14.0 (4 seeds had shown +19.5).
  Expert (32 seeds vs 286.7) STICKY 3 +2.8 ± 5.6; Hard (vs 263.4) −1.8 ± 4.9.
- ❌ Expert planner knobs (32 seeds vs 286.7): `NEAREST` 10 +1.4 ± 5.4, `PP_TRIES` 40 +3.4 ± 4.7 — within noise.

### Nightmare rethink (2026-11-22 night)
- Layout facts: each of the 21 types lives in ONE shelf cluster (two facing shelf columns), reachable from two
  aisles; mean distance item -> random truck 11.2, -> nearest truck 4.8; six types (u,h,r,s,t,c) sit 10-14
  below the bay row. Every truck has its own aisle directly below its middle load cell.
- Python prototypes without collisions (`tools/proto/`, run with `SIM_NOCOLL=1`, ~1 s per game, 4 seeds):
  - `stock.py` (greedy: held items cover needs, nearest bot with room fetches the rest, optional stock):
    840; stock targets 2 / 4 copies per type: 841 / 841 (no effect); all items of an order are in hands
    8.5 rounds after the order appears, yet the truck still waits 13 rounds after docking (carriers serve
    several trucks in sequence).
  - `tours.py` (**one truck per trip**: each truck's unclaimed items are split into pick tours of <= room
    items, given to the free bot with the best `LATE_W` x lateness + moves per item): LATE_W 10 789,
    1 891, 0.5 906, 0.25 915, **0.1 927-933**, 0 911. Efficiency (moves per item) matters more than
    lateness. Our Rust planner without collisions: ~875. Variants that did not help: chaining a next tour
    onto busy bots 850-905, idle bots stocking spare items 837-922, idle bots stealing unstarted picks
    905-915, parking where the bot stops instead of the cross row 780.
  - Completion timeline (tours, 0.1): 3 orders by round 50, 12 by 100, then ~18.5 per 100 rounds.
- Rust `TOURS=1` (same assignment inside the real bot, movement/staging unchanged). Bugs found on the way:
  planned picks claimed units before items already in hand (fixed: holds first, then free bots' loose
  items, then picks). Without collisions the Rust movement layer misbehaves (two bots stacked on one cell
  never move), so Rust no-collision numbers are not reliable for this mode; tests use real collisions.
  With collisions, 8 seeds: −12.1 ± 21.7 vs shipped (702 vs 714).
  TOUR_LATE_W 0.03 −17.4, 0.3 −25.9, 1.0 −50.4 (8 seeds). Not shipped.
- Where Nightmare time goes with collisions (seed 501, shipped bot): at every docking all needed types are
  already in some bot's hands; the last carrier picks its last item 6.6 rounds before docking, 15.9 BFS
  steps from the truck, and needs 27.2 rounds for that leg (23.7 moves: upper aisles 10.2, bay row 7.1,
  cross row 5.4; 2.1 waits). The last leg runs ~1.7x the BFS distance; that slip is the collision cost.
  Last items are spread over all types (far types only mildly over-represented: yogurt 1.8x, rice 1.8x).
  A bay-row visit lasts 9.2 rounds with a 5.1-cell lateral span (~4.5 rounds over the minimum).
- ❌ Nightmare tries (8 seeds vs 714.1; same-build baseline re-run: 717.9, +3.8): `NOTHIN` (no parking on
  the one-cell cross row y=9) −16.9; `ONE_TRUCK` −22.9; `ROW_TAX` 0 −26.1; `TRAVEL` 1.7 −3.8; light far-type
  stock `SPEC` 1 copies 1 / 2 (SPEC_MIN 10) −13.2 / −8.4, SPEC 2 copies 2 −55.1; `CARRY_PRIO` 5 / 10 −9.0 /
  +5.4; `UNPL_C` (A* cost through not-yet-planned bots' cells, 1.6) 1.0 / 3.0 −8.8 / −7.5; `ROW_W` 2 −6.2;
  `EFF_W` (walking cost in the regret objective) 0.3 −3.8, 1.0 −47.8 (4 seeds).
- ❌ PIBT again, in Rust (`GB_PIBT=1`, priority = age + 30 x urgency, ID-order following, higher-index
  blockers pushed while the pusher waits): Nightmare 15-25. The bay row freezes by round ~80: push chains
  need decreasing bot ids, so most pushes fail. Confirms the 2026-10-29 result.
- Nightmare leaderboard (2026-11-23): ~40 players >= 937, top 1059; #2 has only 236 games overall, so ~1000
  is reachable with a reproducible method, not luck. 1059 implies ~100 orders, i.e. a mean truck stay of ~5
  rounds (ours ~21 with collisions, ~10 in the no-collision prototype).
- **Fleet-size scaling** (prototype `tours2.py`, no collisions, `SIM_BOTS` override, 4 seeds): 12 bots 681,
  16 820, 20 921, 30 1038, 40 1048. Bot time is the binding resource at 20 bots: the top teams get ~30 bots'
  worth of work out of 20.
- Information is not the limit: with the next order of every truck shown a full trip early (`SIM_PEEK`,
  offline only) the prototype gains only +8 (915 -> 923); the extra work just ties up more carriers.
- Prototype variants without collisions, all ~920: makespan-aware lateness (only the order's latest task
  counts) 918-922 (LATE_W 1 886, 3 827); two-order tours for nearby trucks (`tours3.py`) 924 / 910 vs 927;
  idle parking spread over the store (k-center) 857, bottom rows 873 vs cross row 916.
- **Fully one-way streets** (`oneway.py`, greedy collision-aware mover, real collisions): hand-made plan 572
  with collisions vs 560 without, i.e. **no collision loss at all**, but the detours cost a lot: mean
  truck->item->truck round trip 45.1 (hand plan) / 40.1 (hill-climbed plan, `design.py`) vs 30.3 two-way;
  one-way bay row only: 35.5. The same greedy mover on two-way streets gridlocks (260).
- Excess moves vs BFS per leg (seed 501): shipped bot empty legs +3.5, carrying legs +2.5; with bay-row
  collisions off +3.3 / +1.0; prototype without collisions +1.5 / +0.2. Moves per pick 17.3 / 15.9 / 12.7.
  ~25% of the shipped bot's moves are traffic detours.
- ❌ More Rust tries (8 seeds vs 714.1): `READY_PAD` 5 / 10 −10.2 / −12.9; bigger compute (HORIZON 24,
  EXPANSIONS 10000, PP_TRIES 80, PP_BUDGET 0.5; 154 s per game) +3.2; `TRAFFIC_H` 18 −3.5; `TRAFFIC_F` 0.5
  −82.2; `TOURS` + light stock −79.
- More no-collision prototype tries (8 seeds, ~915-925 baseline): assigning the globally best (bot, tour)
  over all orders 912 / 908 / 889 (LATE_W 0.1 / 0.3 / 1); opportunistic stock (fill spare room on a tour
  with items on the way, SDET extra moves) 898-908, SMAX 2 876. ❌ Rust `CENTRAL_PARK` 0 −38.6.
- **One-way bay row** (`ROW_DIR` = −1 westbound / +1 eastbound; a step against it costs `ROW_DIR_PEN` = 40
  in both the distance table and A*; costs ~17% more round-trip distance): 8 seeds vs 714.1: westbound −1.8,
  eastbound −14.9, westbound with PEN 6 −0.8. Westbound + `ROW_TAX` 0 +8.4 (8 seeds), **16 seeds +16.6 ± 15.2**
  (720.2 -> 736.9); + TRAFFIC 0 −31.2; + MARGIN 4 −2.4; + TOURS −24.4. Bay row westbound + cross row
  eastbound loop (`CROSS_DIR` 1; only +0.3 round-trip distance on paper): −84.4, with ROW_TAX 0 −87.8.
  Fresh seeds 601-616 (same-build baseline 706.7): **+16.8 ± 11.1** (723.4). ✅ **Shipped for 20+ bots**:
  `ROW_DIR` −1, `ROW_TAX` 0 (other stores unchanged). Extra one-way upper aisles would add 2.7 more
  round-trip distance on paper (38.1 vs 35.5); not tried.
- Retuning around the one-way row (16 seeds vs 736.9): MARGIN 1 −15.7, MARGIN 3 −11.4, TRAFFIC_C 0.5 −12.5,
  TRAFFIC_C 1.5 −22.1, ROW_DIR_PEN 10 −9.1, STAGE_CELLS 20 −11.8. Shipped settings stay.
- ❌ One-way bay row on other stores (32 seeds, ROW_TAX 0): Expert westbound −11.8 ± 4.6, eastbound −6.5 ± 5.1;
  Hard westbound −38.9 ± 5.5, eastbound −33.6 ± 5.7. Nightmare only.
- ❌ Partial one-way bay row (16 seeds vs 736.9): x 7-24 −8.6, x < 16 −13.6, x >= 11 −11.9. Loop with the cross
  row eastbound and no parking on it (`CROSS_DIR` 1, `NOTHIN` 1) −106.4; `NOTHIN` alone −15.6.
- ❌ Sequential beam for Medium (`GB_SHARED=3 GB_SBEAM=1`, each bot in id order plans a 40-round beam against
  what earlier bots left, claims its current trip; carried items reserved first): 4 seeds 143 → 160 → 182
  as claim bugs were fixed, vs 248 for the fleet planner. Per-bot planning cannot match the joint
  regret/LNS plan on Medium. Not shipped.
- **Medium offline bound** (event-driven beam: the earliest-free bot picks its next stop; collisions
  ignored; every truck's visible order and trip known; `scratchpad/ub/multi_ub.py`): fixed-future seeds
  1–4, K 3000: 257 / 250 / 273 / 268 (mean 262) vs our bot 230 / 210 / 243 / 243 (mean 231.5) — +30.
  K 300 gives only 238 on seed 1 and a small time penalty (0.2 per committed round) lifts K 1000 to 265,
  so the bound is not tight; the leaderboard's ~340 is far above it.
- ❌ Online joint beam for Medium (`GB_JBEAM=3`, same event-driven search 40 rounds ahead each round, K 300,
  first stop per bot executed, movement by the usual planner): 4 seeds ~200 (after fixing lost same-round
  states, a per-round work cap, and waiting bots staying put) vs 248 for the fleet planner. Collisions,
  plan flip-flopping and the crude ranking make it much worse online. Not shipped.
- Offline Medium plan vs ours (seed 1, same fixed future): offline 265 — 122 picks (27 at bay cells), 64
  loads, 1.88 items/load, 1.84 trucks per trip, 19 trips (bots almost never empty their hands); ours 254 —
  117 picks (24), 68 loads, 1.68, 1.56, 41 trips. No big structural difference.
- **Traffic is the big lever on the big stores.** Collisions off in both the engine (`SIM_NOCOLL=1` in
  tools/sim.py) and our planner (`GB_NORES=1`): Medium **+27.4 ± 5.2** (16 seeds), Expert **+32.1 ± 13.0**
  (8), Nightmare **+153** (4, noisy). Engine-only (planner still avoids others): Medium −0.7, Nightmare
  −23 — the loss is the cost of avoiding each other. **Bay row only** (`SIM_NOCOLL_ROW=1 GB_NORES_ROW=1`):
  Nightmare **+190.8 ± 19.6** (684 → 875), Medium +5.9 ± 15.3. On Nightmare ~4.7 bots stand on the
  bay row at any time; 78% of their bay-row rounds are moves along it (18 of its 28 cells are load cells,
  so a loading or waiting bot blocks through traffic).
- What blocks bots that make no progress (Nightmare seed 501, 3184 bot-rounds): empty idle bots waiting
  with a free path 44% (not traffic), moves away from the next stop 26%, blocked by a moving bot 13%,
  blocked by a stationary bot 9%, waiting at the bay for the truck 5%.
- ❌ Simple bay-row rules (Nightmare, 4 seeds, vs 684.5): `ACTIVE` 16 / 13: 682 / 619; one-way eastbound
  bay row `ONEWAY` 4 / 20: 671 / 648; one truck per trip `ONE_TRUCK`: 682 (NEAREST 20: 664); +`ROW_TAX` 3 / 8:
  640 / 614. The assignment's distance model does not know these rules, and detours via the cross row are
  long. The gain needs better conflict resolution on the bay row, not route bans.
- ❌ `ROW_W` (bay-row steps cost W in the distance table used by assignment and A* heuristics, with
  ROW_TAX W−1): W 2: 690.2, W 3: 671.2 vs 684.5 (Nightmare, 4 seeds).
- Bay-row anatomy (Nightmare seed 501): 264 visits to the row, 2362 bot-rounds there vs 1388 for the
  direct walk (+974; 265 waits). Visits mostly hop one or two bays (|dx| 4: 76, 8–9: 33). Example jam,
  rounds 206–218: bot 3 at x=15 heading east and bot 4 at x=16 heading west stand nose to nose for ~8
  rounds; bot 4 oscillates right/left/wait.
- ❌ Planner-side fixes (Nightmare, 4 seeds, vs 684.5): A* horizon 28 + 12000 expansions 694.8 (±36);
  16000 expansions 684.0; no stuck jitter (`JITTER` 0) 668.5, + no PP tries 632.8; head-on rule
  (`HEADON=1`: the more urgent bot goes first, the other dodges to the nearest off-row cell on its side
  for 4 / 2 rounds) 647.8 / 665.2. A 1-wide bay row with two-way traffic costs what it costs unless
  traffic itself is cut, and the simple ways to cut it lose more in travel.
- ❌ Trip redesign (one truck per trip + bay-row steps costly in both the distance table and A*):
  `ONE_TRUCK=1 ROW_W=2 ROW_TAX=1` 639.2, `ROW_W=4 ROW_TAX=3` 639.5 (vs 684.5, 4 seeds). Seed 501 detail: row
  bot-rounds 2173 vs 2362, loads 232 vs 230, mean stay 20.7 vs 22.3, score 655 vs 668. Bay-row walking is
  not mainly from multi-truck trips: bots come up the aisle of the shelf they picked from and walk along
  the row to their truck's cells, which the layout forces (aisle exits are load cells of other trucks).
- Easy (user observation: truck 2 left docked while the bot waits for truck 1): confirmed — 16 seeds, truck 2
  docked 275 of 300 rounds, truck 1 115; all ~17 waits per game happen while a docked truck still needs
  items. ❌ `GB_DOCK_C` (cost per round a truck stands docked unfinished, in the points-per-round search):
  0.2 −0.5 ± 1.4, 0.4 +0.1 ± 2.6, 0.8 −3.2 ± 3.2 (32 seeds); waits unchanged (17.4 → 17.1). Truck 1 sits
  above the two-product middle aisle, so its items are cheapest; a truck-2 trip costs more travel than the
  waits it saves. The bot, not the trucks, is the bottleneck.
- ❌ `LOAD_W` (extra cost per separate delivery, to gather an order on fewer carriers): Nightmare 2 → −0.9 ± 15.1,
  5 → −4.6 ± 11.8, 10 → −5.1 ± 12.6 (16 seeds); Expert 5 → −1.7 ± 5.6 (32). No gain.

### Nightmare home trucks and aisle zones (2026-11-16, user idea) — ❌ not shipped

Rust options (off by default): `GB_TRUCK_W` = penalty (rounds) for giving a robot an item for a truck other
than its home truck (robot i → truck i mod 6; soft, so a much closer robot can still take it), counted in the
regret insertion and the LNS objective; `GB_ZONE_PARK=1` = idle robots wait at the ends of their own aisle
segment (14 segments: 7 aisle columns split by the cross row; robot i → segment i mod 14, so every aisle has
one). 16 Nightmare seeds vs current Rust (689.1):

| Variant | Result |
|---|---|
| Home trucks, penalty 3 | −20.8 ± 13.3 |
| Home trucks, penalty 8 | −49.0 ± 14.2 |
| Aisle zones | −7.4 ± 15.6 (no clear effect) |
| Both (penalty 3) | −37.1 ± 17.6 |

Same lesson as Medium (sharing vs dedication) in reverse: with 20 robots, letting the nearest robot take any
item beats fixed truck teams. Shown as the "Nightmare zones" tab in the replay viewer.

### Rust port (2026-11-11)

`rust/src/main.rs` ports the live paths of bot.py (lookahead planner for 1–3 bots; regret insertion + LNS,
space-time A*, randomized priority orders for 4+). `grocerybot.toml` now runs `rust/target/release/grocerybot`
(build with `cargo build --release` in `rust/`). Simulator seed 3, Rust vs Python: Easy 171/170, Medium 245/245,
Hard 246/224, Expert 283/269, Nightmare 683/657. 32-seed comparison (seeds 501–532, Rust − Python): Easy **−3.0 ± 2.4** (worse; tie-break
differences in the lookahead planner), Medium +1.4 ± 6.5, Hard +3.7 ± 5.8, Expert −1.1 ± 6.6, Nightmare −7.9 ± 8.2.
❌ At the same budgets the port is no better, so `grocerybot.toml` is back on `bot.py`. Rust only pays off if its
speed buys more search: Rust with 4× the priority-order tries (16 base, ×2.5 = 40 on Nightmare) vs
Python on Nightmare: ✅ **+12.2 ± 11.2** (32 seeds, 678.2 → 690.4; vs Rust at 10 tries +20.1 ± 10.4); a game
takes ~160 s in the simulator. Added `play.py` launcher: Rust for 20+ bots, `bot.py` otherwise.
✅ Launcher on 16 Nightmare seeds: +15.3 ± 10.8 vs Python (690.3), no timeouts; `grocerybot.toml` now runs `play.py`.
Ranked Nightmare with the launcher (2026-11-12): 676, 662, 643, 676, 662 — mean **663.8**, no new best (688);
games took 212–229 s of 300. Above earlier Python ranked Nightmare (608–635 with older versions) but ~25 below
the simulator mean (690); ranked games are slower per round (server round trips), so the time guard may be
cutting the extra budget. Next: log which rounds run at reduced budget in ranked games.

Ranked, one game each (Rust): Easy 168 · Medium 219 · Hard 255 · Expert 264 · Nightmare 666 (222 s of the
300 s limit, no timeouts). No new bests (196 / 247 / 266 / 280 / 688). Single games are within the usual spread
(Easy sd ≈ 4 around 185, Medium ±15, Nightmare ±23), so nothing is concluded yet.

### Nightmare idle parking and compute budget (2026-11-11)

Replay viewer (artifact) showed idle robots lined up on the right edge. Measured on the seed-3 replay:
robots wait 27% of rounds; ~60% of waits are empty-handed robots on the outer columns (x=28 rows 3/4
alone ~660 robot-rounds). Four outer-column cells were in `central_park`.

| Test (simulator) | Result |
|---|---|
| ✅ Central parking excludes the two outermost columns — Nightmare | **+11.7 ± 9.9** (32 seeds, 645.2 → 656.9) |
| ✅ Same — Expert | +7.5 ± 10.5 (16 seeds) |
| Nightmare planning budget ×2.5 (PP tries 10, PP 0.875 s, assign 0.375 s) | **+20.1 ± 11.9** (16 seeds); game ≈ 190 s of 300 |
| Nightmare budget ×4 | +21.4 ± 15.3; game ≈ 315 s → over the 5-min limit |
| Nightmare budget ×8 (sim with relaxed timeouts, stands in for a C++/Rust port) | +27.1 ± 19.3 |

**Rust/C++ rewrite: not worth it now.** Most of the compute gain arrives by ×2.5, which Python already
fits; ×8 adds only ~+7 more on Nightmare, and Easy/Medium are not compute-bound (depth tests: no gain).
Shipped: edge-free parking + `BIG_BUDGET` 2.5 on Nightmare with a game-clock guard (falls back to base
budgets if projected time exceeds 80% of the limit). ✅ Combined version verified: **+33.0 ± 9.3** on 32
Nightmare seeds (645.2 → 678.2), no timeouts, worst reply 0.71 s. Next: ranked Nightmare A/B when wanted.

### Medium plan (next steps, from 2026-10-30)

Current: dedicated trucks (bot i serves truck i with the lookahead planner). Simulator ≈ 228–237,
ranked mean ≈ 230, best 247. Medium is robot-throughput-bound (idle ~2%), so gains come from
less wasted robot time. Each step is measured on 32 simulator seeds, then a ranked A/B
(alternating games, ≥ 10 per arm).

1. ✅ DONE — 8 seeds (mean 232.8): bots move 77% of rounds, pick 12%, load 5%, wait 6%;
   **0% failed moves** (no traffic problem); items per load 1:84, 2:82, 3:193. So trip length is the
   lever, not waiting or congestion → step 3 first; steps 2 and 4 deprioritised.
   Original: **Diagnose the dedicated version** (extend `tools/diag.py`): per bot, rounds idle or waiting
   for its own away truck, single-item loads, and collisions with the other two bots.
   Decides which of the steps below matters most.
2. ❌ TRIED, WORSE — a bot with nothing to do for its own truck plans on the other trucks' unclaimed
   items (depth 3: −18.8 ± 24.9; depth 4: −15.8 ± 24.7; 16 seeds). One seed collapsed to 26 and most
   others were −3…−24; it did reach 268 (higher than the baseline max). Not shipped. Original: **Self-balancing help between bots** — bucket-brigade / work-sharing idea (Bartholdi &
   Eisenstein, *A production line that balances itself*, Operations Research 44(1), 1996):
   a bot whose own truck is away and whose pre-picks are done takes the nearest open item of
   another truck, then returns to its own. Expected +5…+15 if idle-waiting is common.
3. ❌ TRIED, NO GAIN — empty-handed bots swap trucks when the estimated trip shrinks by > margin:
   margin 3 → +2.7 ± 5.4, margin 8 → −0.1 ± 3.4 (32 seeds vs dedicated). Not shipped.
   Original: **Re-pair bots and trucks each cycle** by distance (bot nearest a truck's bay and its items
   takes it) instead of the fixed bot-id → truck mapping. Expected 0…+10.
4. ⬜ **Coordinate shelf choice.** The three planners ignore each other; add a small cost for
   shelf cells and aisle cells that another bot plans to use in the next few rounds, so bots
   stop queuing in the same 1-wide aisle. Expected +5…+10.
5. ❌ TRIED, NO EFFECT — `GB_PP_MIN_BOTS=1`: identical scores on all 32 seeds (+0.0); with 0% failed
   moves the randomized priority restarts never trigger. Original: **Router**: try the randomized priority orders that helped Nightmare (+20), now that
   Medium paths are planned per bot. Expected 0…+5.
6. ❌ TRIED, WORSE — v1 (planner sees own + nearest other truck, depth 5, claims whole planned
   sequence): **60.9 vs 235.6** on 31 seeds — search time blows the 2 s limit (worst 4.9 s,
   timeouts) and sequence claims starve the other bots. v2 (depth 4, no extra claims): **−71.9 ± 7.4**
   on 16 seeds, no timeouts — bots chase each other's items; dedication matters. Dropped.
   Original: **Two-truck tours when cheap**: let a bot add one item for a neighbouring truck to a tour
   if it lies on its route (keeps dedication otherwise). Expected 0…+8.
7. ❌ TRIED, NO GAIN — 4 cells/type: −5.2 ± 3.0 (worst reply 0.9 s); depth 6 with 2 cells/type:
   −12.1 ± 22.5 (one seed collapsed to 60; without it −1.3). Kept depth 5 / 3 cells. Original: **Planner depth/time**: depth 5 costs up to ~0.36 s per round with three bots; a faster
   search would allow depth 6 or wider shelf choices. Expected 0…+5.

**Medium plan status (2026-10-30): all steps except 4 tried in the simulator; none beat dedicated
trucks, so nothing was shipped and no ranked games were used.** Lesson: every form of sharing work between
bots (two-truck tours, re-pairing, help) lost; dedicated trucks + depth-5 planner is a local optimum.
Next ideas if Medium is revisited: (a) step 4 shelf coordination, low expected gain (0% failed moves);
(b) a joint plan for all three bots over the next ~10 rounds instead of sequential per-bot planning;
(c) investigate why deeper/helping variants occasionally collapse (seeds 16 and 8) — possible
planner/livelock bug that may also cost points in the shipped bot.

Ranked check: Medium ranked spread is ~±15 per game, so a 10-point difference needs about
10–15 games per arm to show; use alternating A/B as on 2026-10-30.

## Next plans (updated 2026-10-29)

Status marks: ✅ done/tried · ⏳ in progress · ⬜ not done.

Ordered by expected gain per hour, based on the measurements above.

1. ⬜ NOT PLANNED (user: do not build) **Multiagent rollout for Medium/Hard** (robot-throughput-bound stores). Bertsekas,
   *Multiagent Rollout Algorithms and Reinforcement Learning* (2020; constrained version
   arXiv:2002.07407) and Garces, Bhattacharya, Bertsekas, Gil, arXiv:2211.14983 / 2311.01534
   (rollout for vehicles serving stochastic requests). Plan: a fast abstract model inside the
   bot (shortest-path travel times, no collisions, documented order/trip distributions), a cheap
   base policy (regret insertion without LNS), then one-robot-at-a-time rollout over the top-K
   candidate next jobs with a 30–40 round horizon and a few sampled futures. The rollout
   guarantee (no worse than the base policy) makes it safe to try. Needs per-round time checks.
2. ✅ TRIED, REJECTED — LNS operators tested: destroy-5 and destroy-worst both worse (see table). Keep 3-random.
3. ⬜ NOT DONE **Joint batching + routing with congestion**: iterated local search from the order-picking
   literature (integrated batching, routing and picker scheduling, EJOR 2019,
   DOI 10.1016/j.ejor.2019.03.012; Torrealba-González et al., joint batching and routing with
   congestion, HAL hal-03595306). Idea: penalise routes that share 1-wide aisles at the same time.
4. ✅ TRIED, REJECTED (load-cell booking: Nightmare −40) **Bay approach on Nightmare**: carriers reach the bay row late (to-truck legs 1.4–1.5× shortest path).
   Try reserving load cells per carrier (time-slot booking) and letting the robot that completes
   an order go first.
5. ✅ TRIED, NO GAIN (depth 6 = −0.2 ± 3.4) **Easy planner**: depth 6 with pruning, speculative picks when the next order is not yet shown.
6. ✅ PARTLY DONE (ROW_TAX, STAGE_MARGIN, HORIZON, ASSIGN_BUDGET: current values are best of those tried) **Per-store tuning** of HORIZON, ROW_TAX, STAGE_MARGIN, ARRIVAL_W, NEAREST on 30+ simulator
   seeds (the rules and layouts are fixed, so per-store settings are legitimate).
7. ✅ ONGOING **Ranked games**: the leaderboard keeps each store's best, so after any confirmed improvement play
   that store several times (Nightmare varies by about ±30 per game).

## What worked

| Change | Effect |
|---|---|
| Rate-based greedy jobs (points per round), multi-truck trips, pre-picking for away trucks | Medium +49, Hard +66, Expert +95 vs starter on first try |
| Wait cost slightly higher early than late in space-time A* | Fixed "everyone waits forever" freezes; Nightmare 102 → 384 (3-game standard-v1) |
| Reversal penalty + stuck = revisiting recent cells | Fixed back-and-forth livelocks; Expert one game 18 → 171+ |
| Priority restarts (bot that can't get out of the way plans first) | Needed for 1-wide dead-end standoffs |
| Staging cells off the bay row for trucks still away; docked trucks first in stop order | Nightmare +23 |
| Starvation priority (rounds working without a pickup/load) | Expert +11, Nightmare +21 |
| Sticky carried-item commitments | Sum 1210 → 1249 (Nightmare +33) |
| Parking excludes shelf-access cells; +0.5 cost on bay-row cells passed through | Sum 1249 → 1309 |
| Closing-aware jobs (`338a8e0`): charge delay in reaching a truck whose remaining items are all claimed (Expert/Nightmare), fuller bundles on Easy (`FILL` 0.75) | Simulator 50 seeds: +22.2 sum (Easy +4.3, Expert +4.8, Nightmare +13.1); held-out seeds 51–100: +21.8 |
| Randomized priority orders in the router (Nightmare) | +23.8 ± 11.1 and +20.3 ± 11.5 on two 32-seed sets |
| Central parking for idle bots (Expert/Nightmare) | Expert +28.8 ± 8.2, Nightmare +19.6 ± 23.2 |
| Stop-insertion routes (load before next pick) | Nightmare ≈ +16 (24 seeds), others flat |
| Easy lookahead planner (SoloPlanner) | Easy +30.5 ± 5.9 (12 seeds) |
| Regret-insertion assignment + LNS (arXiv:2110.14891), truck completion-time objective | Held-out: Medium +18, Hard +34, Expert +33, Nightmare +81 |
| Leave staging when `ready - distance ≤ 14` (was 4) | Sum 1309 → 1331.5; 25 and 99 gave 1327.8 |

## What did not work

| Change | Result | Why we think so |
|---|---|---|
| Plain ID-order planning that lets bots plan through others | Nightmare 102–161 with long deadlocks | Corridor standoffs on row 1 |
| Any-order planning + stuck priority, without wait tie-break | Hard 32, Nightmare 42 | Bots kept postponing "make way" moves |
| Smaller jobs so more bots work in parallel (fair share of open items) | Sum 1249 → 1132 (Nightmare −78) | More bots moving = more congestion |
| Capping active bots (6 / 10 / 14) | Nightmare 398 / 456 / 489 vs 487 uncapped | No gain; congestion isn't fixed by idling bots |
| Free bots take a busy bot's later planned pickups (steal) | Simulator: Hard −21, Expert −11, Nightmare −56 | Again: more parallel trips = more congestion |
| Charging total arrival time at closing trucks (not just delay) | Easy −12.5, Medium −21, Hard −25 | Made jobs that finish orders look slow |
| `FILL` 0.75 / 0.9 on all stores | Easy +6.4 but Hard −12.5, Nightmare −41 | Kept for Easy only |
| Longer A* horizon (26), more staging cells, more expansions | No change or slightly worse | Not the bottleneck |
| PIBT one-step mover (arXiv:1901.11282) | Nightmare 24, Expert 76 (4 seeds) | Can't plan around opposing traffic on 1-wide bay row |
| Guidance-graph lanes (arXiv:2402.01446) | −17…+3 per store, mostly noise | Traffic isn't the bottleneck here |
| Anticipatory stocking by idle bots | Hard −7…−9, Nightmare −5…−26 | Uses capacity, crowds bays |
| LNS destroy group 5 / destroy-worst 50% (Chen et al.) | Expert −11.9 ± 6.7 / −10.5 ± 11.3, Nightmare +2 / −13 | Fewer LNS iterations fit in the 0.15 s budget |
| Multi-bot sequential lookahead (Medium) | ≈ 0 vs regret assigner | — |
| Busy-time weight in assigner objective | Medium +10 ± 15, Hard −14 ± 9 | — |
| Bay-row tax 1.0 on Expert/Nightmare (seeds 501–508) | Expert −17.4 ± 14.1, Nightmare −28.2 ± 23.9 | 0.5 stays |
| Staging margin 20 (was 14) | Expert −8.6, Nightmare −14.6 (noise) | — |
| Bay-row tax 0.25 / 1.0 on Medium/Hard | −0.1…−3.2 (noise) | — |
| A* horizon 12 (was 18) | Medium −12.5 ± 14.0, Hard +4.1 ± 9.8 | — |
| Easy planner depth 6 (2 cells/type) | −0.2 ± 3.4, worst reply 630 ms | Depth 5 is enough |
| Load-cell booking (distinct cell per carrier, extras wait in staging) | Expert −13.5 ± 11.6, Nightmare −39.9 ± 17.5 | Fixed cells remove flexibility at the bay |
| Assign only units of trucks back within 6 / 12 rounds (Medium/Hard) | Hard −24.2 ± 10.2 / +0.9 ± 8.7 | Pre-picking for away trucks matters |
| ARRIVAL_W 0.03 / 0.3 in assigner objective (was 0.1) | Medium +3 / +2, Hard −8.5 / +1.2 (noise) | — |
| Keep only the next planned pickup between rounds (weaker hysteresis) | Medium −10.0 ± 11.4, Expert −10.2 ± 8.0 | Stable plans matter |
| Assigner considers 4 / 10 nearest bots per unit (was 6) | Nightmare −19.2 ± 17.1 / −5.0 ± 16.9 | 6 stays |
| A* horizon 24 on Medium/Hard (was 18) | +4.0 ± 12.4 / +0.6 ± 18.5 (noise) | — |
| Bay-row tax 1.0 | Sum 1299 (Nightmare 528, but one Hard game 151) | 0.5 is safer across stores |
| Bots waiting on load cells of away trucks | Blocked the top corridor | Replaced by staging cells |

## Observations

- Each store layout is fixed; only orders and truck timing vary. Aisles between shelf pairs are 1 cell wide; row 1 holds every bay's load cells and is also the main corridor.
- Trucks are docked ~70% of the time waiting for items. On Nightmare a docked truck still takes a median 25–35 rounds to finish even when ~80% of its items are already carried at docking — delivery congestion is the bottleneck.
- On Nightmare ~45% of bot-rounds were idle while trucks waited (before parking fixes).

## Ideas not yet tried

- ✅ DONE Easy: exhaustive route search for the single bot → `SoloPlanner` (+30.5).
- ✅ DONE Insertion-based assignment that minimises each truck's completion time → `RegretAssigner`.
- ⏳ IN PROGRESS Per-store tuning of `ROW_TAX` / `STAGE_MARGIN` / `HORIZON` with more seeds.

## Tooling

Analysis scripts are in `tools/`: a recorder wrapper that logs every
`game_state`, plus freeze, docking-time and timing analysers. `bench2.sh` ran `standard-v1` and
`evaluation-v1` in parallel via `grocerybot --json benchmark` and averaged `data.cases[].score` per store.

## Long-term plan

Current best (online): Easy 145 · Medium 201 · Hard 203 · Expert 228 · Nightmare 518 = **1295**.
The leaderboard sums raw best scores, so a point is worth the same on every store. Most upside is
on Nightmare/Expert (trucks docked ~70% of the time) and on Easy (no gain over starter yet).

Rough ceilings if every truck were filled the moment it docked
(rounds ÷ cycle time × trucks × (avg items + 5)): Easy ~250, Medium ~330, Hard ~520,
Expert ~600, Nightmare ~1300. The ceilings ignore how far robots have to walk, but they show
the bigger stores have the most room.

### Phase 1 — Measure better (before more tuning)

1. ✅ DONE **Local simulator** in `tools/sim.py` that implements the published rules (PROTOCOL.md):
   ID-order moves, spawn exemption, pickup adjacency, load rules, truck cycle with the documented
   away-time ranges. Validate it by replaying recorded games (`~/.local/share/grocerybot/runs/`)
   and checking positions and scores match round for round. Use it only for evaluation —
   the bot itself must still use only the public state.
2. ✅ DONE **Many seeds**: with the simulator, run 50+ order/truck seeds per store so ±5-point
   changes are detectable. The CLI suites give only 7 seeds per store; keep them as the
   final check before an online game.
3. ✅ DONE (paired `tools/compare.py` instead) **Regression gate**: `bench2.sh` must not drop any store by more than its noise band.
   Record every experiment in this file (worked / did not work).

### Phase 2 — Delivery speed on big stores (largest expected gain)

1. ⬜ NOT DONE **Load-cell scheduling**: book each truck's 3 load cells in time slots, so robots arrive in
   order instead of crowding row 1. Order the queue so the robot that completes the order goes
   last, and every robot leaves the cell right after loading.
2. ✅ DONE (`RegretAssigner`, Medium +18 … Nightmare +81) **Completion-time assignment**: replace the per-robot points-per-round greedy with
   insertion that minimises each truck's finish time. A unit goes to the robot that delivers it
   earliest, counting the delay it adds to that robot's other units. Prefer finishing nearly
   complete trucks.
3. ✅ TRIED, REJECTED (PIBT much worse; see Phase 2 notes) **Better collision resolution**: try PIBT (priority inheritance with backtracking) or
   LaCAM-style one-step planning instead of windowed A* with restarts. These are built for many
   agents in narrow corridors. Keep the ID-order move rule exact.
4. ✅ TRIED (guidance-graph lanes: no gain; bay-row tax 0.5 kept) **Traffic rules**: one-way aisles/lanes per store (fixed layouts make this cheap to
   hand-tune), plus the bay-row tax per store.
5. ✅ PARTLY DONE (staging cells + 14-round margin; central parking on Expert/Nightmare) **Smarter waiting**: robots waiting for a truck that is still away take the nearest free cell
   that blocks nobody, which could be in an aisle, and avoid the bay row until their slot.

### Phase 3 — Small stores

1. ✅ DONE (Easy ≈ 182 in simulator) **Easy (1 robot)**: exact or beam search over sequences of stops (pick type X / load truck T)
   across both trucks' known orders, including orders visible while a truck is away. Target
   ~180+.
2. ✅ TRIED, NO GAIN (multi-bot sequential lookahead ≈ regret assigner) **Medium (3 robots)**: the same search per robot inside the Phase 2 assignment, plus
   avoiding conflicts on the shared row.
3. ✅ TRIED, REJECTED (anticipatory stocking hurt Hard/Nightmare) **Speculative picks**: an idle robot with an empty inventory picks common item types for
   orders not yet announced. Test carefully: items can't be dropped.

### Phase 4 — Tuning and robustness

1. ⏳ IN PROGRESS Per-store parameters (`HORIZON`, `ROW_TAX`, `STAGE_MARGIN`, staging set size, job size)
   tuned on simulator seeds, then confirmed on the CLI suites.
2. ✅ DONE (worst ~0.33 s Easy, ~0.25 s Nightmare; 0 timeouts) Keep each round under ~0.2 s for network margin (now ~7 ms on Nightmare), so heavier
   search is affordable.
3. ⬜ NOT DONE (exceptions fall back to wait) Fuzz the bot against odd states (missing order, `null` orders, truck `leaving`) so it never
   crashes or times out.

### Phase 5 — Using online games

- Ranked games use private scenarios. The leaderboard keeps the best game, so after a real
  improvement, play each affected store a few times (scores vary ±30 by seed on Nightmare).
  Stay well within 50/day and only replay after a measured improvement.
- ✅ ONGOING Log every online game in the table above with the commit it ran.

### Network domains that would help

| Domain | Why |
|---|---|
| `grocerybot.no` | Already allowed: CLI, games, rules |
| `github.com`, `api.github.com` | Already working: push this repo |
| `pypi.org`, `files.pythonhosted.org` | Default-allowed: e.g. `numpy` for faster distance tables if needed (would also need installing wherever the bot runs) |
| `arxiv.org` | Papers on multi-agent path finding (PIBT, LaCAM, windowed hierarchical cooperative A* (WHCA*), MAPF with pickup and delivery) |
| `movingai.com` | MAPF benchmark maps and references |
| `raw.githubusercontent.com` | Read reference implementations of PIBT/LaCAM (ideas only; no code copied without a compatible license) |

### Ranked v8 batch (one-way westbound bay row, 2026-11-23 04:39–06:19 UTC, 50 games)
- Nightmare: 38 games, mean 728.3, best **788** (76 orders; old best 757). The old version's ranked mean was ~705, so about +23, in line with the +16.7 simulator gain.
- Expert: 7 games, mean 281.9, best 298 (no new best; Expert keeps the two-way row).
- Easy: 5 games, mean 185.8, best 191 (no new best).
- Total best 1877 (was 1846), rank #119 (was #128).
- Nightmare is still far from the top (~1000). The plateau of tours without collisions (~920) and the fleet-size tests suggest congestion near trucks is the cap. Next idea: stays of ~5 rounds at trucks instead of ~21 (stage items near trucks before the order is revealed).

### Just-in-time release (2026-11-23)
- Replay analysis (`tools/proto/crit.py`, shipped bot, seed 3): the last item of an order is picked 4.5 rounds
  after the order appears but loaded 32.8 rounds after the pick (truck docks ~21 rounds after reveal). Bots
  commit to an order the moment it appears and then hold capacity while waiting for the truck.
- Prototype `tours_jit.py` (no collisions): a tour is only assigned once its bot would arrive at most `P_JIT`
  rounds before the truck docks. 12 seeds: off 921.9, JIT 2 964.8, 4 964.4, 6 976.8, 4 + LATE_W 0.3 977.9.
  **First break of the ~920 plateau (+45 to +56).**
- Rust port: `GB_JIT` (release slack, off = -1) and `GB_JIT_F` (scale on the fastest bot's fetch estimate).
- ❌ Rust `JIT` in the regret planner (16 seeds vs 736.9): JIT 4 −9.1 ± 19.2, JIT 8 + JIT_F 1.3 −11.6 ± 13.4,
  JIT 0 −18.8 ± 10.2. The multi-truck regret routes lose more from hidden units than they gain.
- Testing `TOURS=1 JIT=4 JIT_REG=0` (JIT gate inside the one-truck-per-trip assigner, as in the prototype).
- ❌ Rust `TOURS=1` + JIT gate (8 seeds vs 729.0): JIT 4 −14.4 ± 8.2; JIT 4 + LATE_W 0.3 −0.4 ± 18.8 (TOURS
  LATE_W 0.3 alone was −25.9, so JIT is worth ~+25 inside TOURS); JIT 8 −29.0; JIT_F 1.3 −6.6; LATE_W 0.6 −18.4.
- The prototype itself with real collisions deadlocks (~20 points), so its planner gain cannot be measured
  with collisions except through the Rust movement layer, where it does not survive. Collisions remain the
  binding gap (Rust ~880 without collisions vs ~730 with).

### Where collisions cost points (2026-11-23)
- `SIM_NOCOLL_ZONE` (simulator) + `GB_NORES_ZONE` (planner) turn collisions off in one zone (offline only).
  Nightmare 8 seeds vs 729.0: bay row only **+57.0 ± 12.7**; aisles +13.9 ± 18.2; cross + bottom rows −34.2
  (stacked bots misbehave); everywhere +53.0 ± 41.7. Nearly all of the collision cost is on the bay row.
  (Zone off in the simulator only, planner unchanged: ~0, as expected.)
- Bay-row use (shipped bot replay, seed 3): 4.2 bots on the row on average (max 9), 243 visits of 8.6 rounds
  with 1.02 loads each; row time: moving 74%, loading 12%, waiting 14%.
- Bay row free vs real (Rust, seed 503, one replay each): 798 vs 697. With the row free, bots use it MORE
  (5.8 vs 4.4 bots on it, visits 11.7 vs 8.5 rounds): they stage on it next to their truck and use it as the
  lateral highway; dock -> done drops 18.6 -> 14.2. Each real row visit delivers only ~1.3 items.
- ❌ Full tours only (`TOUR_FULL`, prototype `P_FULL`): prototype without collisions 897.2 vs 981.5 (12 seeds).
- ❌ Rust TOURS + TOUR_FULL + JIT (8 seeds vs 729.0): LATE_W 0.3 JIT 4 −73.2; LATE_W 0.1 JIT 8 −54.5.
- ❌ `HOLD_W` (cost per round a picked item rides before loading), 8 seeds vs 729.0: 0.03 −16.8, 0.1 −10.6,
  0.3 −12.8 (all within noise).
- Null test: same-build and shipped binary on 501-508 vs the stored baseline: −2.9 ± 26.6 / −6.5 ± 28.4.
  8-seed noise is ~±27; use 16+ seeds for decisions.
- ❌ Bay-row lateral weight `ROW_W` (16 seeds vs 736.9): 3 −53.6 ± 11.4, 5 −69.2 ± 14.1. The row is the
  essential lateral shortcut. `EMPTY_ROW` (A* cost for empty bots riding along the row) 3 −14.5, 10 −17.9.
  `EFF_W` 0.1 −13.0, 0.3 −26.6.
- Bot time (seed 503): move loaded 48%, move empty 26%, still empty 15%, still loaded 5%, picks 4%, loads 2.5%.
  ~22.6 moves per delivered item, the same as fetching every item alone from its truck and back (2 x 11.2):
  multi-item trips gain nothing because the picks sit in far-apart clusters.
- ❌ `TOURS=1` + JIT, 16 seeds vs 736.9: JIT 4 −23.3 ± 15.4, JIT 2 −19.6 ± 20.5.
- Moves per delivered item (seed 503): prototype without collisions 13.5 (JIT 14.1); Rust without collisions
  15.7; Rust with collisions 22.6. Collisions add ~7 moves per item.
- Leg analysis (`tools/proto/legs.py`, seed 503): loaded -> load legs take 15.2 moves for a 10.6 BFS distance
  (excess 4.6; with the bay row free 1.6); empty -> pick excess 3.6 in both. Delivery legs going east cost
  6.4 extra (westbound row), west 4.2, same column 2.6. Large excesses are dodges: carriers back 4-5 cells
  down an aisle and come back up while waiting for their truck or making room on the row.
- ID-order following on the row: ~40 lost bot-rounds per game. Start-up is close to the ideal (~25 points).
- ❌ `MARGIN` 0 (16 seeds) −12.3 ± 14.3; + ROW_DIR_PEN 6 −10.1 ± 13.3.
- Prototype `batch.py` (no collisions; trips of nearby picks for any trucks, swept along the row): 966 vs
  977.5 for tours_jit (4 seeds); LATE_W 0.1 950, 1 855, JIT 8 968, JIT off 982, one truck per trip 960, K 10 966,
  MARGIN 0 968. All planners without collisions plateau at ~975-980 (~93 orders) - close to the top players'
  ~100 orders WITH collisions. The gap is how collisions hit the plan: the tours planner loses 27% under the
  Rust movement layer (978 -> 714), the regret planner ~16% (~880 -> 737).
- Testing `Q_W` / `QR_W`: route cost for deliveries planned at the same truck (and the row) at about the
  same time as other bots' last-round plans (spread arrivals to cut bay-row queues).
- ❌ `Q_W` (16 seeds vs 736.9): 0.1 −16.9 ± 15.5, 0.3 −7.9 ± 14.0, 0.1 + QR_W 0.05 −12.1 ± 16.4.
- ⚠ Fresh baseline (shipped settings, same binary family, seeds 501-516) **718.5**, vs the stored 736.9
  (−18.4 ± 14.4): the stored baseline was lucky or the machine is slower now. Re-compared against 718.5:
  EFF_W 0.1 +5.4, 0.3 −8.2; EMPTY_ROW 3 +3.9, 10 +0.5; MARGIN 0 +6.1 (+ ROW_DIR_PEN 6 +8.2); Q_W 0.1 +1.5,
  0.3 +10.5, 0.1 + QR_W 0.05 +6.3; ROW_W 3 −35.2, 5 −50.8; TOURS+JIT 2 −1.2, 4 −4.9; regret JIT 0 −0.4,
  4 +9.2, 8 + JIT_F 1.3 +6.8 (all ±12-15). Nothing big; all near-zero except ROW_W.
- **Rust without collisions (fixed `NORES` test mode, 8 seeds):** shipped 892.4; two-way row 918.4; two-way
  row + no TRAFFIC **992.8** (above the Python prototypes). TOURS + JIT: 870.9 / 882.2 (two-way) / 949.6
  (no TRAFFIC). The regret planner is strong; the loss is in movement: 993 without collisions vs 718.5 with.
  (TRAFFIC costs are inflated without collisions since stacked bots' paths overlap, so 993 -> 892 is not the
  real cost of the traffic rules.)
- Immediate move reversals (A -> B -> A): 6.0% of moves with collisions (row 140, upper aisles 159), 4.8%
  without (TOURS) - partly target switching, not only dodging. Testing `BACK_PEN` (cost of undoing last
  round's move, 1.5) 4 / 8.
- `BACK_PEN` (16 seeds vs fresh 718.5): 4 +14.8 ± 14.1, 8 +9.0 ± 9.5.
- Upper block (bay row + upper aisles) holds 12.4 of 20 bots on average (p90 15). Added `UPPER_CAP`
  (admission control from the cross row; carriers first).
- ❌ Combination BACK_PEN 4 + Q_W 0.3 + JIT 4 + MARGIN 0, 32 seeds vs 719.0: −4.0 ± 10.7 (the single
  "positives" were noise).
- ❌ `UPPER_CAP` (16 seeds vs 718.5): 11 −176.8, 14 −55.9. Bots held on the cross row block it.
- Testing `ROW_SPLIT` (bay row halves in opposite directions: inward to / outward from x = 14 or 16).
- ❌ `ROW_SPLIT` (16 seeds vs 718.5): inward to x=14 −27.0 ± 13.7, outward from x=14 −7.6 ± 18.9, inward to
  x=16 −45.2 ± 13.3. The single westbound row stays.
- Throughput math: 1059 needs ~100 orders, i.e. ~1.14 items/round within each order's ~29-round window;
  without collisions our bots still idle 18-25%, so per-order latency (far item types), not raw bot time,
  is the limit. Re-testing stock (`SPEC`) without collisions to see its real upside.
- ❌ Stock without collisions (8 seeds vs 992.8): SPEC 1 copies 1 −21.4, copies 2 −17.2, SPEC 2 copies 2 −13.0.
- **Day summary (2026-11-23):** no change beat the shipped bot by more than noise. Key facts for the next
  attempt: (1) our regret planner without collisions and traffic rules scores 993 on 8 seeds, so planning is
  not the gap; (2) collisions cost ~275 points, mostly as detours and dodges of carriers on the way to the
  trucks (delivery legs +4.6 moves over BFS; +1.6 with the bay row free); (3) local rules (row tax, empty-row
  penalty, split rows, admission caps, margins, queue costs) all fail; the next real step is probably a
  different multi-agent path solver for the bay area (e.g. explicit row scheduling / reservations of the
  one-lane row as a timed resource), not more tuning.

### Row-slot booking (2026-11-23 evening, user request)
- Before building: legs to an already docked truck with the final cargo lose only 1.9 rounds over BFS
  (1.1 with the row free). The order's last item is already held at docking in 59 of 60 orders, but its
  carrier is 12.4 steps away and needs 17.2 rounds (row free: 9.8 / 13.2). The planner itself accepts
  ~10 rounds after docking; collisions slow every leg 25-40% on top. So a perfect row scheduler is worth
  at most the row-free gain (+57).
- `ROWBOOK` 1: last round's chosen paths book their future bay-row cells for the same bot (first come first
  served; other bots plan around them whatever their priority); 2: book all future cells. A bot that did not
  follow its plan loses its bookings. 2 seeds: 715.5 / 703.0 vs 713.5.
- ❌ `ROWBOOK` (16 seeds vs 718.5): 1 −6.2 ± 16.1, 2 −8.5 ± 12.5. As the pre-build analysis suggested, the row
  is not where the last carrier loses its time.

### Standing rule (user, 2026-11-23)
- **Always ask the user for permission before playing any ranked game.** This replaces the earlier
  "play as many ranked games as you want". No scheduled or automatic ranked batches.
- ❌ `AISLE_PAT=1` (upper-block circulation matched to the westbound row: aisle x=1 and left lanes of 2-wide
  aisles down, other lanes up; entering an aisle the wrong way also penalised), 4 seeds vs 705.0:
  AISLE_DIR 10 661.0, 3 691.5.
- Seed 503, same build: no collisions + no rules 969 vs real 697. Leg excess over BFS: empty -> pick 1.4 vs
  3.6, loaded -> load 0.9 vs 4.6; at docking the last carrier is 6.5 vs 12.4 steps away; dock -> done 8.1 vs
  18.6. Rules off with collisions (672): excess 3.7 / 5.3. Collisions slow everything uniformly; no single
  hotspot.
- `ACTIVE` (bots >= n get no tasks), 16 seeds vs 718.5: 18 +1.1 ± 14.4, 16 −17.6 ± 10.7. The last two bots add
  nothing: with collisions the floor (row + aisles) is at capacity, so the lever is fewer moves / row visits
  per item, not more bot time. Testing `LOAD_W` (objective cost per separate delivery) 3 / 8 on Nightmare.
- `LOAD_W` on Nightmare (16 seeds vs 718.5): 3 +10.9 ± 11.5, 8 −0.9 ± 13.0 (noise).
- Zone test mode: planned cells in a no-collision zone no longer block as "unplanned"; re-running zones.
- **Zones re-run with the fixed test mode (8 seeds vs 716.4):** bay row free **+118.5 ± 25.6**; aisles
  +36.5 ± 14.1; cross + bottom rows +54.2 ± 26.9; row + aisles +133.5 ± 17.4. The earlier +57 for the row
  was understated (planned cells in the free zone still blocked as "unplanned"). The bay row is the main
  bottleneck after all.
- Row split (fixed test mode, 8 seeds vs 716.4): load cells free **+91.9 ± 15.8**, other row cells free
  +31.4 ± 8.1. Load-cell occupancy (seed 503): passing 69%, loading 15%, waiting for an undocked truck 11%,
  waiting at a docked truck 6%; all three cells of a truck occupied in only 7 truck-rounds.
- Suspected planning artifact: a carrier standing on its load cell reserves it for the whole horizon
  (hold = horizon + 2), so other bots plan detours although it loads and leaves when the truck docks.
  `LC_HOLD` = n: hold only until the truck docks + n rounds. Testing 1 / 3.
- `LC_HOLD` (16 seeds vs 718.5): 1 +9.8 ± 14.1, 3 +7.2 ± 12.1 (noise).
- Load cells free (seed 503, 822 vs 697): the gain is passing through bots STANDING on load cells (124
  passing-through events per game); delivery-leg excess 4.6 -> 1.9, dock -> done 18.6 -> 13.0. Standing on
  load cells: loading 246 (unavoidable), waiting for an undocked truck 176, waiting at a docked truck 93.
  Testing late arrival (`MARGIN` -1 / -2 with LC_HOLD 1) so carriers never wait on the row.
- ❌ Late arrival: MARGIN −1 + LC_HOLD 1 −2.8 ± 13.0; MARGIN −2 breaks (203: carriers stay staged).
- Big-detour deliveries (seed 503) are carriers going EAST along the westbound row, dodging down aisles to
  let the westbound stream pass (26 rounds for 11 steps). 165 of 1341 row moves go east despite the +40
  wrong-way cost. Suspected cause: in A*, a step into a cell held by a not-yet-planned bot gets cost UNPL_C
  (1.6) INSTEAD of its step cost, dropping the row-direction and traffic costs. `UNPL_FIX=1` keeps the step
  cost and adds UNPL_C − 1. Testing; also ROW_DIR_PEN 200.
- `UNPL_FIX` +4.9 ± 13.3, `ROW_DIR_PEN` 200 +9.4 ± 11.9 (16 seeds): eastward row moves barely change
  (221 -> 213 / 196 on seed 503), so the A* step cost was not the cause.
- **Found the cause (`GB_EAST_DEBUG=1`): A* horizon cut.** The step costs are right (east 41, west 1-4), but
  the proper detour (down an aisle, along the cross row, up again, ~24 steps) is longer than the A*
  horizon, so A* never completes it; it then returns the in-horizon path that reaches the goal - 7
  wrong-way row steps costing ~287 - instead of the cheaper partial path. `HZ_FIX` = m: when the goal is
  first reached at cost g but a path that ran out of horizon has estimated total f < g - m, take that
  partial path. Seed 503: eastward row moves ~220 -> 11; score 725 (m 1) / 759 (m 10). Testing 16 seeds.
- ✅ **`HZ_FIX` (16 seeds vs 718.5): 1 +19.1 ± 11.6, 10 +18.8 ± 12.5** - first clear gain today. Confirming on
  seeds 517-532; re-testing the one-way aisle circulation with the fix (one-way designs create detours
  longer than the horizon, so the horizon bug may be why they all failed).
- ✅ HZ_FIX 1 confirmed: seeds 517-532 +24.1 ± 13.8; **32 seeds +21.6 ± 8.9 (719.0 -> 740.6)**.
- ❌ With HZ_FIX, AISLE_PAT circulation is still bad (vs 737.6): AISLE_DIR 10 −67.7, 3 −47.8.
- HZ_FIX on other stores (16 seeds): Expert +0.1 ± 6.8, Hard −2.5 ± 8.4 (no one-way row, few long detours).
- ✅ **Shipped (v9): `HZ_FIX` 1 is the default for 20+ bots (Nightmare)**, off elsewhere. Check, seeds
  501-504: 784 736 733 742 (base 691 736 713 680).
- With HZ_FIX shipped (16 seeds vs 737.6): HORIZON 24 +4.4 ± 13.7, ROW_DIR_PEN 10 +5.8 ± 17.2, 20 +13.3 ± 14.3
  (noise; defaults stay).

### Ranked v9 (HZ_FIX), 2026-11-24 12:42-13:03 UTC, 10 Nightmare games (user approved)
- 734 743 706 717 750 746 737 718 711 724: mean **728.6**, best 750 (v8 ranked mean 728.3 over 38 games).
  No ranked gain visible despite +21.6 ± 8.9 in the simulator (2-sigma gap). Total stays 1877, rank #122.
- Simulator fidelity re-checked: `tools/sim.py validate` on the 3 latest ranked runs: 0 mismatches in 499 rounds
  each; ranked Nightmare trips 15-25 rounds and orders 4-7 items, uniform, as in the simulator.
- Post-fix zones (8 seeds vs 738.4): row free +53.8 (was +118.5 before HZ_FIX), load cells +46.0, aisles +26.4,
  cross + bottom +31.5.
- Flip-flops (`GOAL_LOG`, seed 503): 159 A-B-A goal flips per game, mostly idle parking (79); assigned bots
  ~50. `SWITCH_W` (cost for a pick not on the bot's route last round) 1 / 3: reversals 393 -> 440 / 381, no
  effect. A* outcomes: goal found 90%, horizon reached 10%, expansion limit never.
- Re-testing earlier ideas with HZ_FIX on (they may have been spoiled by the horizon bug).
- Re-tests with HZ_FIX (16 seeds vs 737.6): ROW_SPLIT outward −35.9 ± 12.1; EMPTY_ROW 3 +7.1 ± 9.4; MARGIN 0
  −5.9; Q_W 0.3 −0.6; **LC_HOLD 1 +18.0 ± 15.1**; BACK_PEN 4 +4.4; JIT 4 −6.9. Confirming LC_HOLD on 517-532.
- ❌ LC_HOLD 1 on 517-532: −9.6 ± 9.7 vs HZ_FIX; 32 seeds +4.2 ± 10.1 (not confirmed).
- ❌ `PLAN_PURE` (assignment uses the traffic-free table): −56.1 ± 9.7. The TRAFFIC costs in the assignment's
  distances matter a lot, so testing `PLAN_TK` (traffic scaled by k in the assignment table only) 2 / 3.
- ❌ PLAN_TK (16 seeds vs 737.6): 2 +2.9 ± 12.1, 3 −10.6 ± 14.0.
- ❌ One-way row + HZ_FIX on Expert −22.1 ± 7.4, Hard −34.8 ± 8.3 (16 seeds): stays Nightmare-only.
- Leaderboard tops (2026-11-24): Easy 218, Medium 348, Hard 357, Expert 394, Nightmare 1059 (sum ~2376; ours
  1877: gaps 10 / 62 / 75 / 81 / 271).
- Still bots on load cells (v9, seed 503): waiting for an away/arriving truck with matching cargo 130
  bot-rounds per game (blocks the row); everything else small. `LC_PRE` = R: while the truck is more than R
  rounds out, carriers near it wait on the aisle cell below one of its load cells. Testing 1 / 2.
- ❌ `LC_PRE` (16 seeds vs 737.6): 1 −4.9 ± 10.1, 2 −3.1 ± 13.5.

### Medium again (2026-11-24)
- Simulator now (8 seeds 501-508): Python bot (play.py) 250.1; Rust bot 251.0. Leaderboard top 348.
- Rust Medium game (seed 503, 255): bots busy 99% of the time (idle 0.9%); 5.9 moves per item, 1.7 items per
  load, dock -> done 19.2 rounds. Throughput-bound: 7.8 bot-rounds per item; ~348 needs ~5.9.
- Only 8 item types: a random 4-item order contains a given type with p ~ 0.41, so stock is valuable.
  Old SPEC only used idle bots (none on Medium). New `OPP_SPEC` = c: a moving bot with spare room standing
  next to a shelf picks one item there if fewer than c of that type are held fleet-wide. Testing 1 / 2 / 3.
- ❌ OPP_SPEC on Medium (16 seeds vs Rust 253.6): 1 −15.9 ± 7.7, 2 −29.1, 3 −37.6.
- ❌ EFF_W on Medium: 0.3 −3.8, 1 −4.9, 3 −9.2.
- Medium without collisions (Rust): 278.6 (+25.0 ± 4.3). The leaderboard's 348 is far above even this, so on
  Medium the planner, not traffic, is the gap.
- Medium layout: each aisle reaches up to 6 of the 8 types and the three trucks sit side by side, so a
  3-item trip down one aisle costs ~6 rounds per item (the top players' pace).
- ❌ Prototypes on Medium without collisions: stock.py 214.9-218.6, tours_jit 231.4, new stock-first
  `stockbot.py` 155.7-157.6 (stock target has no effect). Not pursued.
- Traffic re-tune with HZ_FIX (16 seeds vs 737.6): TRAFFIC_C 1.5 −8.1, 0.7 +5.8, TRAFFIC_H 15 +2.8 (noise).
- Expert with Nightmare settings (16 seeds vs 286.6): TRAFFIC 1 −1.0, MARGIN 2 +2.2, both +4.6 (noise).
- Medium throughput bound: bots are saturated; at ~6 bot-rounds per item (full 3-item trips down one aisle)
  the cap is ~165 items ~ 370 points, so the leaderboard's 348 runs near full efficiency. We spend 7.8 per
  item (1.7 items per load) because the objective minimises truck completion times, not bot time per item.
  Testing TOURS / TOUR_FULL on Medium.
- ❌ Medium TOURS (16 seeds vs 253.6): −48.8; + TOUR_FULL −48.9; + LATE_W 0.03 −46.2.
- ❌ 32 seeds with HZ_FIX: EMPTY_ROW 3 +1.9 ± 7.7, BACK_PEN 4 +1.4 ± 8.1.
- `ENDGAME`: trucks that cannot dock before the last round get no new or kept picks (the fleet planner had no
  end-of-game awareness). Testing Nightmare (32 seeds) and Expert (16).
- ❌ ENDGAME: Nightmare 32 seeds +1.5 ± 8.5, Expert 16 seeds +1.2 ± 6.6.
- ❌ TRAFFIC_F (16 seeds vs 737.6): 0.1 +2.1, 0.25 −36.1.
- Carriers moving away from a DOCKED truck they deliver to: ~57 rounds per game (small after HZ_FIX).
- **Last carrier at docking (v9, seed 503): on the cross row 23 / upper aisles 21 / bay row 13 of 63; without
  collisions 1 / 17 / 68 of 86.** It picks the last item ~5 rounds after the reveal, then waits ~16 rounds at
  a staging cell, and leaves when ready - distance <= MARGIN (2) - but real travel is ~1.5x the distance, so
  it is late every time. `STAGE_F`: leave when ready <= STAGE_F x distance + MARGIN. Testing 1.5 / 2.
- ❌ STAGE_F (16 seeds vs 737.6): 1.5 −3.4, 2 −2.1.
- Last carrier intent before docking (GOAL_LOG, seed 503): at dock−10 54 of 65 are already in "approach"
  (rank 2: go to the truck's load cells and hold there until docking), not staging - yet ~12 steps away at
  docking. Hypothesis: the goal requires holding the load cell for r − d + 2 rounds; on the busy row someone's
  reservation crosses it in that window, so A* finds no goal and the carrier drifts. `APPROACH_HOLD` caps that
  window. Testing 2 / 5.
- ❌ APPROACH_HOLD (16 seeds vs 737.6): 2 +4.2 ± 11.1, 5 −3.6 ± 14.9.
- Traces of last carriers 10+ steps away at docking: they move steadily (no stalls) but are far - their
  item's cluster or their previous stop is far from the truck, or the westbound row forces a detour via the
  cross row. A planning/capacity trade-off (the plan itself accepts ~10 rounds late), not a movement bug.
- ❌ HORIZON 30 + EXPANSIONS 10000 +0.8 ± 13.6; ASSIGN_BUDGET 0.1 −1.4, 0.2 +0.8 (16 seeds vs 737.6).

### Session summary (2026-11-24, 8-hour block after the 10 ranked games)
- Shipped: `HZ_FIX` (A* horizon cut) for Nightmare, +21.6 ± 8.9 on 32 simulator seeds; neutral on Expert/Hard.
  Ranked check (10 games, user approved): mean 728.6 vs 728.3 before - the simulator gain did not show in this
  small sample.
- Simulator verified against ranked recordings (exact replay; same trip-time and order-size distributions).
- Tried without gain (all 16-32 seeds): LC_HOLD, LC_PRE, UNPL_FIX, ROW_DIR_PEN, PLAN_PURE (−56), PLAN_TK,
  TRAFFIC_C/H/F, STAGE_F, APPROACH_HOLD, SWITCH_W, ENDGAME, EMPTY_ROW, BACK_PEN, HORIZON, ASSIGN_BUDGET;
  one-way row on Expert/Hard; Medium: OPP_SPEC, EFF_W, TOURS/TOUR_FULL, stock prototypes.
- Where the remaining Nightmare loss is (post-fix): bay row free +54 (load cells +46), aisles +26, cross/bottom
  +31; the last carrier is ~12.6 steps away at docking because the plan accepts lateness when items are far.
- Medium: the gap to the leaderboard (~250 vs 348) is planning, not traffic (no-collision 279); the top runs
  near the ~6 bot-rounds-per-item throughput bound with full trips.
- ❌ Medium (Rust, 16 seeds vs 253.6): TRIPS 1 −19.2, 3 −5.8; ARRIVAL_W 0.5 −1.6, 0.02 −1.7. Defaults (TRIPS 2) stay.

### 2026-11-24 evening
- No collisions (16 seeds): Hard 297.3 (+34.1 vs 263.2), Expert 323.2 (+36.6 vs 286.6) - both well below the
  leaderboard tops (357 / 394): the planner is the larger gap there too.
- Seed 503: Hard 266 (idle-empty 10.9%, 9.1 moves/item, 1.78 items/load, dock -> done 16.5); Expert 292
  (idle 12.9%, 15.4 moves/item, 1.60 items/load, dock -> done 18.2). Leg excess over BFS is small on both
  (Expert 1.3-1.6, Hard 0.4-1.0): paths are fine, the plans are short trips to far items.
- Nightmare v9 legs (seed 503): empty -> pick excess 4.3 (nocoll 1.4), loaded -> load 3.6 (0.9).
- Testing LOAD_W 3 / 8 and EFF_W 0.3 on Expert.
- ❌ Expert (16 seeds vs 286.6): LOAD_W 3 +0.6, 8 −4.1; EFF_W 0.3 −5.6. Testing TRIPS 2 on Hard and Expert.
- TRIPS 2 (16 seeds): Hard −4.6 ± 6.9, Expert +5.3 ± 8.1 (noise). Testing TRAVEL 1.3 (planner assumes 30% slower travel) on Expert and Nightmare.
- ❌ TRAVEL 1.3 (16 seeds): Expert +1.1 ± 7.7, Nightmare +0.9 ± 12.7.
- ❌ Nightmare with HZ_FIX (16 seeds vs 737.6): TRIPS 2 +0.3 ± 13.3, NEAREST 10 +2.9 ± 13.1.
- Status: since HZ_FIX, ~35 settings / options re-tested on Nightmare, Expert, Hard and Medium; none beyond
  noise. The tuned regret planner + prioritized A* sits in a local optimum; the remaining gaps to the
  leaderboard (Medium/Hard/Expert ~60-80 points even without collisions) need a different planning method,
  not parameter changes.

### Night of 2026-11-25 (Nightmare, user: large rebuilds allowed, done by 12:00 Oslo)
- ❌ ROW_W with HZ_FIX (16 seeds vs 737.6): 2 −7.4, 3 −62.6. The row really is the needed lateral shortcut.
- Diagnostic `SIM_NOCOLL_URGENT` + `GB_NORES_URGENT` (bots holding an item a docked truck needs ignore
  collisions): **+55.8 ± 21.1** (8 seeds). Perfect priority for urgent carriers is worth at most ~56 of the
  ~250 collision loss; the rest is everyone moving slower.
- Planner ignoring others under real collisions (`GB_NORES=1`): 40.8 (deadlock), as expected.
- Reversals (v9): 364 per game, spread over zones.
- Key comparison: our planner without collisions uses ~19 bot-rounds per item, the leaderboard top ~18 WITH
  collisions - the top keeps free-flow efficiency in traffic.
- Many types also touch a corridor (y=2 shelves the bay row, y=8/10 the cross row, y=14 the bottom lane).
  `CORRIDOR_PICK` 1: pick from a non-1-wide-aisle cell when the shelf has one; 2: also not from the bay row.
- ❌ CORRIDOR_PICK (16 seeds vs 737.6): 1 +0.2 ± 8.7, 2 +8.0 ± 15.1. Added RANK_W0 (movement-plan weight of rank-0 bots, 4).
- ❌ RETIRE 1 ACTIVE 18 −6.6; RANK_W0 12 +8.4, 30 +4.7 (16 seeds vs 737.6, noise).
- ❌ Structural re-tests with HZ_FIX (16 seeds vs 737.6): AISLE_DIR 10 −75.4, 3 −56.8; CROSS_DIR 1 −181.0,
  −1 −105.4; AISLE_W 3 −10.4; ONE_TRUCK −26.4; SPEC 1 −35.8; TRAFFIC_AF 0.5 −67.9. The shipped traffic setup
  is a robust local optimum.
- Throughput view: orders ~ sum over trucks of 500 / (away ~22 + stay). Our planner without collisions has
  stays of 8.1 (~94 orders); the top's ~100 orders imply ~8 WITH collisions; ours are 16.9. The last item is
  picked ~16 rounds before docking, yet arrives late: the plan trades lateness linearly against other work.
  `LATE_SQ` adds k x lateness^2 per truck. Testing 0.05 / 0.2 and ARRIVAL_W 0.02.
- ❌ LATE_SQ (16 seeds vs 737.6): 0.05 +4.6, 0.2 +8.7, 0.5 −2.4, 1 +1.2, 0.5 + TRAVEL 1.3 −1.7; ARRIVAL_W 0.02 −6.0.
- ❌ Staging (16 seeds vs 737.6): STAGE_NEAR 1 +2.4, + STAGE_F 1.5 +4.3, + STAGE_CELLS 20 +1.7. (Default staging =
  the 12 parking cells nearest each truck, on/below the cross row.)
- Started `tools/search.py`: successive-halving random search over 13 options (36 configs on 8 seeds, top 6 on
  +16 seeds, top 2 on +8 more), paired against the HZ_FIX baseline per seed.
- Urgent carriers standing still >= 4 rounds: 5 runs / 40 bot-rounds per game (small). Dead weight (held items
  no visible order needs): 0.0 of 19.7 held. No further obvious movement bug.
- **The last item loaded is the order's farthest type in 29 of 63 orders and the second farthest in 21**
  (v9, seed 503). The farthest type sits 19.1 steps from its truck on average; picked ~4 rounds after the
  reveal it needs ~19 rounds free-flow (~28 with traffic) -> dock + ~10. Stays are dominated by cross-store
  carries of far types (edge trucks: ~93% of orders contain a type >= 18 steps away).
- ❌ Parameter search (`tools/search.py`, log `results/search_2026-11-25.log`): 27 of 36 random configs on
  seeds 501-508 before the 2-hour job limit; best +10.9 (within the selection noise of 27 x ±20). Top two on
  seeds 509-524: −5.4 ± 10.6 and +0.8 ± 10.7. No combination of the existing options helps.
- Idle bots park mostly on the cross row (rank-4 goals: row 9 2377, row 15 656, row 16 105 per game) - the
  eastbound long-haul corridor and pick-access row. Re-testing NOTHIN with HZ_FIX.
- ❌ NOTHIN with HZ_FIX (16 seeds vs 737.6): −6.8 ± 13.7; + STAGE_NEAR −11.2 ± 9.9.
- Per-truck stays (seed 503): real 18.4 / 16.3 / 14.6 / 15.7 / 15.6 / 21.6; without collisions (two-way row)
  8.7 / 5.8 / 3.9 / 4.0 / 14.2 / 16.6 (orders 14 / 16 / 17 / 16 / 12 / 11): the east trucks are expensive.
  Testing `GB_TW` per-truck completion weights.
- Idle bots stand mostly in the west (idle-still bot-rounds by x band 0-4: 174, 5-9: 486, 10-14: 79, 15-19: 22,
  20-24: 227, 25+: 2): the westbound row drifts empty bots west, the east trucks lack nearby help.
  `PARK_SPREAD` = B: idle bots in an over-full band move to the nearest under-full band's central cells.
- GB_TW (16 seeds vs 737.6): 1,1,1,1,0.6,0.6 +8.3 ± 13.6; 0.8,1,1.2,1.2,0.7,0.5 +8.2 ± 9.7; 1,1,1,1,1.5,1.5
  +5.9 ± 10.5 (both directions positive -> noise / low baseline sample).
- `PARK_SPREAD` (16 seeds vs 737.6): 3 +10.9 ± 12.1, 5 +11.0 ± 10.4. Confirming 5 on 517-532.
- Fresh 32-seed baseline (v9): 742.0 (old 740.6, +1.4 ± 7.8). PARK_SPREAD 5 vs it: +5.2 ± 9.7 (not shipped).
- Mean type distance per truck: 12.8 / 10.5 / 9.2 / 9.4 / 10.8 / 14.4 (max 24 / 20 / 17 / 22 / 26 / 31;
  types >= 18 steps: 7 / 3 / 0 / 2 / 4 / 9). Edge trucks, especially truck 5, pay for cross-store carries.
- `GB_STOCKERS="b:t,..."`: bot b (no planner tasks) holds the 3 types stored farthest from truck t, waits at t's
  staging cells, and its items may only be committed to t. First version let stockers serve any truck:
  11-13 loads, ~430 moves each, seed 503: 717. Restricted: 3-6 loads per game, 742. Testing 16 seeds.
- ❌ GB_STOCKERS (16 seeds vs fresh base): 19:5,18:0 −6.7 ± 18.0; 19:5 −2.4 ± 12.3. Testing ROW_DIR +1 (eastbound) with HZ_FIX.
- ❌ ROW_DIR +1 (eastbound) with HZ_FIX: −17.4 ± 14.1 (16 seeds). Settling PARK_SPREAD 5 on seeds 533-564.
- ❌ PARK_SPREAD 5 on seeds 533-564: +1.7 ± 10.6; **64 seeds +3.5 ± 7.2** - not shipped.

### Night summary (2026-11-25)
- No change beat the shipped v9 (HZ_FIX) beyond noise. Shipped bot unchanged.
- Measured this night: perfect priority for urgent carriers is worth at most ~56 of the ~250 collision loss;
  the last item of an order is usually its farthest type (19 steps on average); the east trucks (esp. truck 5)
  are inherently expensive (mean type distance 14.4 vs 9.2 for truck 2) and have the longest stays even
  without collisions; idle bots drift west.
- Tried without gain (16-64 seeds each): ROW_W, RANK_W0, RETIRE, CORRIDOR_PICK, AISLE_DIR, CROSS_DIR, AISLE_W,
  ONE_TRUCK, SPEC, TRAFFIC_AF, LATE_SQ, ARRIVAL_W, STAGE_NEAR/STAGE_F/STAGE_CELLS, NOTHIN, GB_TW, PARK_SPREAD,
  GB_STOCKERS (edge-truck stock bots), ROW_DIR +1, and a 27-config random search over 13 options.

### Ranked v9 batch 2 (2026-11-25, 20 Nightmare games, user approved)
- 739 760 725 766 761 720 702 756 748 732 730 747 **790** 766 738 755 764 736 740 702: mean **743.9** (sd 22.1).
- All 30 v9 games: mean 738.8 vs v8 728.3 (38 games): about +10, consistent with the simulator's +21.6 ± 8.9
  within noise. New Nightmare best **790** (was 788): total **1879**, rank #121.

### User idea: robots should not stand still at the start (2026-11-25)
- Start (seed 3, v9): the spawn tile empties only after round 19; most rounds release 1 bot, some 0.
- Causes found: (1) tasked spawn bots keep planning "wait 1 round, then go" because another bot takes the
  preferred exit first and the second exit looks 1 step longer; (2) most standing bots at the start have no
  task: the first orders need ~33 items, enough for ~11 bots.
- `SPAWN_FIRST` (plan spawn-area bots first in ID order): no change (pairs leave every other round).
- `SPAWN_RELEASE` (after planning: when an exit's occupant moves away, the next waiting tasked spawn bot with a
  higher ID follows it in; an empty unclaimed exit takes such a bot): spawn empty after round 16 vs 19; still
  bot-rounds in rounds 0-39 268 vs 255; score at round 60 32 vs 31; game 705 vs 741 (one game). Shown in the
  replay page's "Test: spawn release" tab (replaces "spawn parking"). Not used; no simulator batch (user rule).
